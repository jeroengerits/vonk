//! Surface routing and reactive steering for authored walkable triangle meshes.
use std::collections::{HashMap, VecDeque};
use vonk_geometry::{Aabb3, LineSegment3, Ray3, Triangle3};
use vonk_math::{Point3 as P, Vector3 as V};

/// Outcome of one behavior evaluation or movement step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Goal reached or condition met.
    Success,
    /// Still moving, waiting or acting.
    Running,
    /// Blocked, invalid or condition unmet.
    Failure,
}

/// A reactive behavior tree. Each tick starts at the first child.
#[derive(Clone, Debug)]
pub enum Behavior<A> {
    /// Caller-defined condition or action.
    Leaf(A),
    /// Stop at the first running or failed child. Empty sequences succeed.
    Sequence(Vec<Self>),
    /// Stop at the first running or successful child. Empty selectors fail.
    Selector(Vec<Self>),
}
impl<A> Behavior<A> {
    /// Evaluates leaves in priority order. Store persistent action state in the caller.
    pub fn tick(&self, run: &mut impl FnMut(&A) -> Status) -> Status {
        let (children, pass) = match self {
            Self::Leaf(action) => return run(action),
            Self::Sequence(children) => (children, Status::Success),
            Self::Selector(children) => (children, Status::Failure),
        };
        for child in children {
            let result = child.tick(run);
            if result != pass {
                return result;
            }
        }
        pass
    }
}

fn clear(a: P, b: P, boxes: &[Aabb3]) -> bool {
    let delta = b - a;
    let length = delta.length();
    if !length.is_finite() {
        return false;
    }
    let Some(ray) = Ray3::try_new(a, delta) else {
        return a == b && !boxes.iter().any(|o| o.contains(a));
    };
    !boxes
        .iter()
        .any(|o| o.ray_intersection(ray).is_some_and(|t| t <= length))
}

/// Tests inclusive sight range and cone, then checks the finite segment for occlusion.
///
/// `cosine` is the cosine of the half-angle. Invalid inputs and a zero
/// forward vector fail. Boxes touching either endpoint block sight.
pub fn visible(eye: P, forward: V, target: P, range: f32, cosine: f32, boxes: &[Aabb3]) -> bool {
    let Some(facing) = forward.try_normalize() else {
        return false;
    };
    let delta = target - eye;
    range.is_finite()
        && (-1.0..=1.).contains(&cosine)
        && delta.length() <= range
        && (eye == target || facing.dot(delta.normalize_or_zero()) >= cosine)
        && clear(eye, target, boxes)
}

fn expand(radius: f32, boxes: &[Aabb3]) -> Option<Vec<Aabb3>> {
    if !radius.is_finite() || radius < 0. {
        return None;
    }
    let pad = V::ONE * radius;
    boxes
        .iter()
        .map(|o| Aabb3::try_new(o.min() - pad, o.max() + pad))
        .collect()
}

#[derive(Debug)]
struct Portal {
    point: P,
    width: f32,
    faces: [usize; 2],
}

/// Connected walkable triangles. Shared edges form bidirectional midpoint portals.
#[derive(Debug)]
pub struct NavMesh {
    faces: Vec<Triangle3>,
    links: Vec<Vec<usize>>,
    portals: Vec<Portal>,
}

fn key(p: P) -> [u32; 3] {
    p.to_array().map(|v| if v == 0. { 0 } else { v.to_bits() })
}

impl NavMesh {
    /// Welds exactly equal endpoints in either winding. Rejects empty meshes,
    /// duplicate triangles and edges belonging to more than two faces.
    pub fn new(faces: Vec<Triangle3>) -> Option<Self> {
        if faces.is_empty() {
            return None;
        }
        let mut edges = HashMap::new();
        let mut unique = std::collections::HashSet::new();
        let mut links = vec![Vec::new(); faces.len()];
        let mut portals = Vec::new();
        for (i, face) in faces.iter().enumerate() {
            let [a, b, c] = face.vertices();
            let mut keys = [key(a), key(b), key(c)];
            keys.sort_unstable();
            if !unique.insert(keys) {
                return None;
            }
            for (p, q) in [(a, b), (b, c), (c, a)] {
                let mut edge = [key(p), key(q)];
                edge.sort_unstable();
                match edges.entry(edge) {
                    std::collections::hash_map::Entry::Vacant(slot) => {
                        slot.insert(Some(i));
                    }
                    std::collections::hash_map::Entry::Occupied(mut slot) => {
                        let other = slot.get_mut().take()?;
                        let width = (q - p).length();
                        if !width.is_finite() {
                            return None;
                        }
                        links[i].push(portals.len());
                        links[other].push(portals.len());
                        portals.push(Portal {
                            point: p + (q - p) * 0.5,
                            width,
                            faces: [other, i],
                        });
                    }
                }
            }
        }
        Some(Self {
            faces,
            links,
            portals,
        })
    }

    /// Finds a minimum-hop portal route, excluding the start and including the goal.
    ///
    /// Endpoints must lie within 0.0001 world units of a face. Returns an
    /// empty route on arrival, or `None` for invalid or unreachable requests.
    /// Radius filters narrow portals and inflates obstacles. Author outer
    /// boundaries with the required clearance; this search samples midpoints.
    pub fn route(&self, start: P, goal: P, radius: f32, boxes: &[Aabb3]) -> Option<Vec<P>> {
        let boxes = expand(radius, boxes)?;
        let locate = |p: P| {
            self.faces
                .iter()
                .enumerate()
                .filter_map(|(i, f)| (f.distance(p) <= 0.0001).then_some(i))
                .collect::<Vec<_>>()
        };
        if !start.to_vector().is_finite() || !goal.to_vector().is_finite() {
            return None;
        }
        let from = locate(start);
        let to = locate(goal);
        if from.is_empty()
            || to.is_empty()
            || boxes.iter().any(|o| o.contains(start) || o.contains(goal))
        {
            return None;
        }
        if start == goal {
            return Some(Vec::new());
        }
        let first = self.portals.len();
        let end = first + 1;
        let point = |i: usize| {
            if i == first {
                start
            } else if i == end {
                goal
            } else {
                self.portals[i].point
            }
        };
        let mut parent = vec![first; end + 1];
        super::search(
            first,
            end,
            |i| {
                let faces = if i == first {
                    from.as_slice()
                } else {
                    &self.portals[i].faces
                };
                let mut next = Vec::new();
                for &f in faces {
                    if to.contains(&f) && clear(point(i), goal, &boxes) {
                        next.push(end);
                    }
                    for &j in &self.links[f] {
                        if j != i
                            && self.portals[j].width >= 2. * radius
                            && clear(point(i), point(j), &boxes)
                        {
                            next.push(j);
                        }
                    }
                }
                next
            },
            |a, b| parent[b] = a,
        )?;
        let mut route = Vec::new();
        let mut at = end;
        while at != first {
            if point(at) != point(parent[at]) {
                route.push(point(at));
            }
            at = parent[at];
        }
        route.reverse();
        Some(route)
    }
}

/// Kinematic waypoint follower suitable for storage as an ECS component.
#[derive(Clone, Debug)]
pub struct Agent {
    position: P,
    speed: f32,
    radius: f32,
    path: Option<VecDeque<P>>,
}
impl Agent {
    /// Starts without a route. Speed must be positive, radius nonnegative and inputs finite.
    pub fn new(position: P, speed: f32, radius: f32) -> Option<Self> {
        (position.to_vector().is_finite()
            && speed.is_finite()
            && speed > 0.
            && radius.is_finite()
            && radius >= 0.)
            .then_some(Self {
                position,
                speed,
                radius,
                path: None,
            })
    }
    /// Current center on the walkable surface.
    pub fn position(&self) -> P {
        self.position
    }

    /// Replaces the route, clearing stale waypoints on failure.
    pub fn plan(&mut self, mesh: &NavMesh, goal: P, boxes: &[Aabb3]) -> bool {
        self.path = mesh
            .route(self.position, goal, self.radius, boxes)
            .map(Into::into);
        self.path.is_some()
    }

    /// Seeks successive waypoints for `seconds` without overshooting.
    ///
    /// Exclude this agent from `peers`. A swept approach inside combined radii
    /// yields for the remainder of this tick. A new obstacle cancels the route
    /// before entering the blocked segment. Earlier clear segments remain traveled.
    /// Invalid time or peer input fails without moving.
    pub fn advance(&mut self, seconds: f32, boxes: &[Aabb3], peers: &[(P, f32)]) -> Status {
        let mut budget = self.speed * seconds;
        if !budget.is_finite()
            || seconds < 0.
            || peers
                .iter()
                .any(|(p, r)| !p.to_vector().is_finite() || !r.is_finite() || *r < 0.)
        {
            return Status::Failure;
        }
        let Some(path) = &mut self.path else {
            return Status::Failure;
        };
        let Some(boxes) = expand(self.radius, boxes) else {
            return Status::Failure;
        };
        while let Some(&target) = path.front() {
            let delta = target - self.position;
            let distance = delta.length();
            if !clear(self.position, target, &boxes) {
                self.path = None;
                return Status::Failure;
            }
            let next = if distance <= budget {
                target
            } else {
                self.position + delta * (budget / distance)
            };
            if next == self.position {
                return Status::Running;
            }
            let Some(segment) = LineSegment3::try_new(self.position, next) else {
                return Status::Failure;
            };
            if peers.iter().any(|&(center, r)| {
                let gap = (segment.closest_point(center) - center).length();
                gap < r + self.radius
            }) {
                return Status::Running;
            }
            self.position = next;
            if next != target {
                return Status::Running;
            }
            budget = (budget - distance).max(0.);
            path.pop_front();
        }
        Status::Success
    }
}
