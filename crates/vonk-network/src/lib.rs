#![doc = include_str!("../README.md")]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use vonk_math::Point2;

/// A stable junction handle scoped to one network history.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct JunctionId(u64);

/// A stable segment handle scoped to one network history.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SegmentId(u64);

/// A rejected edit leaves all handles and connectivity unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NetworkError {
    /// A coordinate is infinite or NaN.
    NonFinitePosition,
    /// A required junction is absent.
    MissingJunction,
    /// The segment to split is absent.
    MissingSegment,
    /// The proposed endpoints have identical positions.
    DegenerateSegment,
    /// The junction has fewer or more than two incident segments.
    WrongDegree,
    /// The middle position lies outside the open straight segment.
    OffCenterline,
    /// The edit would exhaust the network's handle space.
    IdExhausted,
}

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonFinitePosition => "junction coordinates must be finite",
            Self::MissingJunction => "junction is absent",
            Self::MissingSegment => "segment is absent",
            Self::DegenerateSegment => "segment endpoints coincide",
            Self::WrongDegree => "merge requires exactly two incident segments",
            Self::OffCenterline => {
                "middle position must lie strictly between the endpoints on the centerline"
            }
            Self::IdExhausted => "network identifier space exhausted",
        })
    }
}

impl std::error::Error for NetworkError {}

#[derive(Clone, Debug, PartialEq)]
struct Junction {
    position: Point2,
    incident: Vec<SegmentId>,
}

/// An undirected network of straight segments with explicit junctions.
///
/// Edits preserve unrelated handles. IDs may coincide in separate networks
/// or after independent edits to clones.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Network {
    next: u64,
    junctions: BTreeMap<JunctionId, Junction>,
    segments: BTreeMap<SegmentId, [JunctionId; 2]>,
}

impl Network {
    /// Creates an empty network.
    pub fn new() -> Self {
        Self::default()
    }

    /// Yields live handles and world positions in insertion order.
    pub fn junctions(&self) -> impl ExactSizeIterator<Item = (JunctionId, Point2)> + '_ {
        self.junctions.iter().map(|(&id, j)| (id, j.position))
    }

    /// Yields live segments in insertion order, including parallel segments.
    pub fn segments(&self) -> impl ExactSizeIterator<Item = (SegmentId, [JunctionId; 2])> + '_ {
        self.segments.iter().map(|(&id, &ends)| (id, ends))
    }

    /// Returns the junction's world position, or `None` for an absent handle.
    pub fn position(&self, id: JunctionId) -> Option<Point2> {
        self.junctions.get(&id).map(|j| j.position)
    }

    /// Returns the stored endpoint order, or `None` for an absent segment.
    pub fn endpoints(&self, id: SegmentId) -> Option<[JunctionId; 2]> {
        self.segments.get(&id).copied()
    }

    /// Returns live segments in insertion order, or `None` for an absent junction.
    pub fn incident(&self, id: JunctionId) -> Option<&[SegmentId]> {
        self.junctions.get(&id).map(|j| j.incident.as_slice())
    }

    /// Tests undirected reachability, including a live junction's path to itself.
    ///
    /// Returns `false` if either junction is absent.
    pub fn connected(&self, from: JunctionId, to: JunctionId) -> bool {
        if !self.junctions.contains_key(&from) || !self.junctions.contains_key(&to) {
            return false;
        }
        let mut pending = vec![from];
        let mut seen = BTreeSet::from([from]);
        while let Some(id) = pending.pop() {
            if id == to {
                return true;
            }
            for &edge in &self.junctions[&id].incident {
                let other = self.other_end(edge, id);
                if seen.insert(other) {
                    pending.push(other);
                }
            }
        }
        false
    }

    /// Adds an isolated junction, even if another junction occupies the same position.
    ///
    /// # Errors
    ///
    /// Rejects nonfinite coordinates and exhausted IDs.
    pub fn add_junction(&mut self, position: Point2) -> Result<JunctionId, NetworkError> {
        validate(position)?;
        let [id] = self.allocate()?;
        self.insert_junction(JunctionId(id), position);
        Ok(JunctionId(id))
    }

    /// Connects two live junctions, storing endpoints in argument order.
    ///
    /// # Errors
    ///
    /// Rejects missing junctions, coincident endpoints and exhausted IDs.
    pub fn add_segment(&mut self, a: JunctionId, b: JunctionId) -> Result<SegmentId, NetworkError> {
        let start = self.position(a).ok_or(NetworkError::MissingJunction)?;
        let end = self.position(b).ok_or(NetworkError::MissingJunction)?;
        if start == end {
            return Err(NetworkError::DegenerateSegment);
        }
        let [id] = self.allocate()?;
        self.insert_segment(SegmentId(id), [a, b]);
        Ok(SegmentId(id))
    }

    /// Replaces a segment with a fresh junction and two segments in original endpoint order.
    ///
    /// # Errors
    ///
    /// Rejects an absent segment, nonfinite position, any point outside the
    /// exact open segment, or insufficient remaining IDs.
    pub fn split(
        &mut self,
        edge: SegmentId,
        position: Point2,
    ) -> Result<(JunctionId, [SegmentId; 2]), NetworkError> {
        let [a, b] = self.endpoints(edge).ok_or(NetworkError::MissingSegment)?;
        validate(position)?;
        self.check_interior(a, position, b)?;
        let [mid, left, right] = self.allocate()?;
        let mid = JunctionId(mid);
        self.remove_segment(edge);
        self.insert_junction(mid, position);
        self.insert_segment(SegmentId(left), [a, mid]);
        self.insert_segment(SegmentId(right), [mid, b]);
        Ok((mid, [SegmentId(left), SegmentId(right)]))
    }

    /// Replaces a degree-two junction and both segments with one straight segment.
    ///
    /// The outer endpoint of the older segment comes first.
    ///
    /// # Errors
    ///
    /// Rejects an absent junction, a degree other than two, a bend or
    /// reversal (including a return to the same endpoint), or exhausted IDs.
    pub fn merge(&mut self, mid: JunctionId) -> Result<SegmentId, NetworkError> {
        let junction = self
            .junctions
            .get(&mid)
            .ok_or(NetworkError::MissingJunction)?;
        let &[first, second] = junction.incident.as_slice() else {
            return Err(NetworkError::WrongDegree);
        };
        let a = self.other_end(first, mid);
        let b = self.other_end(second, mid);
        self.check_interior(a, junction.position, b)?;
        let [id] = self.allocate()?;
        self.remove_segment(first);
        self.remove_segment(second);
        self.junctions.remove(&mid);
        self.insert_segment(SegmentId(id), [a, b]);
        Ok(SegmentId(id))
    }

    fn allocate<const N: usize>(&mut self) -> Result<[u64; N], NetworkError> {
        let start = self.next;
        self.next = start
            .checked_add(N as u64)
            .ok_or(NetworkError::IdExhausted)?;
        Ok(std::array::from_fn(|i| start + i as u64))
    }

    fn insert_junction(&mut self, id: JunctionId, position: Point2) {
        self.junctions.insert(
            id,
            Junction {
                position,
                incident: Vec::new(),
            },
        );
    }

    fn insert_segment(&mut self, id: SegmentId, ends: [JunctionId; 2]) {
        self.segments.insert(id, ends);
        for end in ends {
            self.junctions
                .get_mut(&end)
                .expect("validated endpoint")
                .incident
                .push(id);
        }
    }

    fn remove_segment(&mut self, id: SegmentId) {
        for end in self.segments.remove(&id).expect("validated segment") {
            self.junctions
                .get_mut(&end)
                .expect("live endpoint")
                .incident
                .retain(|&edge| edge != id);
        }
    }

    fn other_end(&self, edge: SegmentId, at: JunctionId) -> JunctionId {
        let [a, b] = self.segments[&edge];
        if at == a { b } else { a }
    }

    fn check_interior(
        &self,
        start: JunctionId,
        p: Point2,
        end: JunctionId,
    ) -> Result<(), NetworkError> {
        let a = self.junctions[&start].position;
        let b = self.junctions[&end].position;
        if p == a
            || p == b
            || !(a.x.min(b.x)..=a.x.max(b.x)).contains(&p.x)
            || !(a.y.min(b.y)..=a.y.max(b.y)).contains(&p.y)
            || !collinear(a, p, b)
        {
            return Err(NetworkError::OffCenterline);
        }
        Ok(())
    }
}

fn validate(p: Point2) -> Result<(), NetworkError> {
    if p.x.is_finite() && p.y.is_finite() {
        Ok(())
    } else {
        Err(NetworkError::NonFinitePosition)
    }
}

fn collinear(a: Point2, p: Point2, b: Point2) -> bool {
    // Each f32 product fits exactly in f64. Expanding signed area before
    // subtraction keeps small offsets between very distant endpoints.
    let [ax, ay] = a.to_array().map(f64::from);
    let [px, py] = p.to_array().map(f64::from);
    let [bx, by] = b.to_array().map(f64::from);
    let terms = [ax * py, px * by, bx * ay, -ay * px, -py * bx, -by * ax];
    let mut expansion = [0.; 6];
    for (i, mut term) in terms.into_iter().enumerate() {
        // TwoSum stores the rounding residual in the lower component.
        for low in &mut expansion[..i] {
            let sum = term + *low;
            let rounded_low = sum - term;
            *low = (term - (sum - rounded_low)) + (*low - rounded_low);
            term = sum;
        }
        expansion[i] = term;
    }
    expansion.into_iter().all(|v| v == 0.)
}
