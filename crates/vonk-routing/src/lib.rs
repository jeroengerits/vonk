#![doc = include_str!("../README.md")]

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fmt;

/// A least-cost trip in travel order, including both endpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// Dense node indices from start to goal.
    pub nodes: Vec<usize>,
    /// Hop `i` uses `graph[nodes[i]][ordinals[i]]`, even for parallel edges.
    pub ordinals: Vec<usize>,
    /// Sum of the selected edge costs in the caller's units.
    pub cost: u64,
}

/// A malformed request or a reachable goal whose cost exceeds the output range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteError {
    /// The start, goal or an edge destination has no adjacency row.
    InvalidNode(usize),
    /// The blocked `(source, outgoing ordinal)` does not identify an edge.
    InvalidRestriction((usize, usize)),
    /// Every allowed path to the goal costs more than `u64::MAX`.
    CostOverflow,
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNode(node) => write!(f, "node {node} has no adjacency row"),
            Self::InvalidRestriction((source, ordinal)) => {
                write!(f, "cannot block missing edge {ordinal} from node {source}")
            }
            Self::CostOverflow => f.write_str("least route cost exceeds u64::MAX"),
        }
    }
}

impl std::error::Error for RouteError {}

// Nonnegative weights keep every extension of an overflowing path above all finite costs.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Cost {
    Finite(u64),
    Overflow,
    Unreached,
}

/// Finds a least-cost directed path, returning `Ok(None)` for an unreachable goal.
///
/// Each row lists `(destination, cost)` pairs. Block edges by `(source, outgoing
/// ordinal)` in the original rows. Duplicate restrictions have no extra effect.
/// Dijkstra visits equal-cost candidates by ascending node index and retains
/// the first equal-cost predecessor, scanning each row in order.
///
/// # Errors
///
/// Returns [`RouteError::InvalidNode`] for out-of-range endpoints or destinations,
/// [`RouteError::InvalidRestriction`] for absent blocked edges, or
/// [`RouteError::CostOverflow`] if the optimal cost exceeds `u64::MAX`.
pub fn route(
    graph: &[Vec<(usize, u64)>],
    start: usize,
    goal: usize,
    blocked: &[(usize, usize)],
) -> Result<Option<Route>, RouteError> {
    for node in [start, goal]
        .into_iter()
        .chain(graph.iter().flatten().map(|edge| edge.0))
    {
        if node >= graph.len() {
            return Err(RouteError::InvalidNode(node));
        }
    }
    let mut closures = HashSet::with_capacity(blocked.len());
    for &(source, ordinal) in blocked {
        if graph.get(source).and_then(|row| row.get(ordinal)).is_none() {
            return Err(RouteError::InvalidRestriction((source, ordinal)));
        }
        closures.insert((source, ordinal));
    }

    let mut best = vec![Cost::Unreached; graph.len()];
    let mut previous = vec![None; graph.len()];
    best[start] = Cost::Finite(0);
    let mut pending = BinaryHeap::from([Reverse((best[start], start))]);
    while let Some(Reverse((cost, source))) = pending.pop() {
        if cost != best[source] {
            continue;
        }
        if source == goal {
            break;
        }
        for (ordinal, &(next, weight)) in graph[source].iter().enumerate() {
            if closures.contains(&(source, ordinal)) {
                continue;
            }
            let candidate = match cost {
                Cost::Finite(n) => n.checked_add(weight).map_or(Cost::Overflow, Cost::Finite),
                other => other,
            };
            if candidate < best[next] {
                best[next] = candidate;
                previous[next] = Some((source, ordinal));
                pending.push(Reverse((candidate, next)));
            }
        }
    }

    let cost = match best[goal] {
        Cost::Finite(total) => total,
        Cost::Overflow => return Err(RouteError::CostOverflow),
        Cost::Unreached => return Ok(None),
    };
    let mut nodes = vec![goal];
    let mut ordinals = Vec::new();
    let mut current = goal;
    while let Some((source, ordinal)) = previous[current] {
        nodes.push(source);
        ordinals.push(ordinal);
        current = source;
    }
    nodes.reverse();
    ordinals.reverse();
    Ok(Some(Route {
        nodes,
        ordinals,
        cost,
    }))
}

/// Stores successful and unreachable trips for one revision and restriction list.
#[derive(Debug, Default)]
pub struct RouteCache {
    revision: u64,
    blocked: Vec<(usize, usize)>,
    trips: HashMap<(usize, usize), Option<Route>>,
}

impl RouteCache {
    /// Returns an owned trip, reusing a previous result for matching endpoints.
    ///
    /// Change `revision` whenever node indices, edges, row order or costs change.
    /// Hits skip graph validation. A change to `revision` or `blocked` evicts all
    /// previous trips on the next successful query, including `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`route`] on a miss. Errors leave the cache unchanged.
    pub fn route(
        &mut self,
        graph: &[Vec<(usize, u64)>],
        revision: u64,
        start: usize,
        goal: usize,
        blocked: &[(usize, usize)],
    ) -> Result<Option<Route>, RouteError> {
        let same_snapshot = self.revision == revision && self.blocked == blocked;
        if same_snapshot && let Some(trip) = self.trips.get(&(start, goal)) {
            return Ok(trip.clone());
        }
        let trip = route(graph, start, goal, blocked)?;
        if !same_snapshot {
            self.trips.clear();
            self.revision = revision;
            blocked.clone_into(&mut self.blocked);
        }
        self.trips.insert((start, goal), trip.clone());
        Ok(trip)
    }
}
