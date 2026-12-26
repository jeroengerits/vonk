#![doc = include_str!("../README.md")]

use std::{collections::VecDeque, fmt};

/// One directed connection, independent of parallel and opposite connections.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlowEdge {
    /// Zero-based origin node.
    pub from: usize,
    /// Zero-based destination node.
    pub to: usize,
    /// Maximum units transferable in this solve.
    pub capacity: u64,
}

/// A maximum delivery and one minimum cut of the augmented network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowResult {
    /// Sum of deliveries across all nodes, including local consumption.
    pub total_delivered: u64,
    /// Units transferred along each input edge, in slice order.
    pub edge_flows: Vec<u64>,
    /// Units drawn from each node's supply, in node order.
    pub used_supply: Vec<u64>,
    /// Units consumed at each node, in node order.
    pub delivered: Vec<u64>,
    /// Demand remaining at each node, in node order.
    pub unmet: Vec<u64>,
    /// Whether each node is reachable from the super source in the final residual network.
    pub source_side: Vec<bool>,
    /// Ascending input indices of positive-capacity edges crossing from source side to sink side.
    pub bottlenecks: Vec<usize>,
}

/// Input failures detected before solving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowError {
    /// Supply and demand describe different numbers of nodes.
    LengthMismatch,
    /// An endpoint falls outside the node slices.
    InvalidNode {
        /// Zero-based input edge index.
        edge: usize,
        /// Invalid endpoint index.
        node: usize,
    },
    /// The sum of supplies exceeds `u64::MAX`.
    SupplyOverflow,
    /// The sum of demands exceeds `u64::MAX`.
    DemandOverflow,
}

impl fmt::Display for FlowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch => f.write_str("supply and demand lengths differ"),
            Self::InvalidNode { edge, node } => {
                write!(f, "edge {edge} references invalid node {node}")
            }
            Self::SupplyOverflow => f.write_str("total supply exceeds u64::MAX"),
            Self::DemandOverflow => f.write_str("total demand exceeds u64::MAX"),
        }
    }
}

impl std::error::Error for FlowError {}

/// Maximizes units delivered across all nodes without changing the inputs.
///
/// Each node can supply, consume and relay units in the same solve. Shortest
/// augmenting paths break ties by supplier index, then residual insertion order.
/// Parallel, reverse and zero-capacity edges retain distinct output slots.
///
/// # Examples
///
/// ```
/// use vonk_flow::max_flow;
/// let result = max_flow(&[], &[4], &[6])?;
/// assert_eq!(result.unmet, [2]);
/// # Ok::<(), vonk_flow::FlowError>(())
/// ```
///
/// # Errors
///
/// Returns [`FlowError::LengthMismatch`] for unequal slice lengths,
/// [`FlowError::SupplyOverflow`] or [`FlowError::DemandOverflow`] if either
/// node total exceeds `u64::MAX`, or [`FlowError::InvalidNode`] for an
/// endpoint outside `0..supply.len()`.
pub fn max_flow(
    edges: &[FlowEdge],
    supply: &[u64],
    demand: &[u64],
) -> Result<FlowResult, FlowError> {
    if supply.len() != demand.len() {
        return Err(FlowError::LengthMismatch);
    }
    supply
        .iter()
        .copied()
        .try_fold(0_u64, u64::checked_add)
        .ok_or(FlowError::SupplyOverflow)?;
    demand
        .iter()
        .copied()
        .try_fold(0_u64, u64::checked_add)
        .ok_or(FlowError::DemandOverflow)?;
    let source = supply.len();
    let sink = source + 1;
    let mut network = Residual {
        outgoing: vec![Vec::new(); sink + 1],
        arcs: Vec::new(),
    };
    for (edge, e) in edges.iter().enumerate() {
        for node in [e.from, e.to] {
            if node >= source {
                return Err(FlowError::InvalidNode { edge, node });
            }
        }
        network.add(e.from, e.to, e.capacity);
    }
    let mut supplies = Vec::with_capacity(source);
    let mut demands = Vec::with_capacity(source);
    for (node, (&available, &required)) in supply.iter().zip(demand).enumerate() {
        supplies.push(network.add(source, node, available));
        demands.push(network.add(node, sink, required));
    }
    let source_side = network.solve(source, sink);
    let bottlenecks = edges
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            (e.capacity > 0 && source_side[e.from] && !source_side[e.to]).then_some(i)
        })
        .collect();
    let flow = |id: usize| network.arcs[id ^ 1].remaining;
    let delivered: Vec<_> = demands.iter().copied().map(flow).collect();
    Ok(FlowResult {
        total_delivered: delivered.iter().sum(),
        edge_flows: (0..edges.len()).map(|i| flow(2 * i)).collect(),
        used_supply: supplies.into_iter().map(flow).collect(),
        delivered,
        unmet: demands
            .into_iter()
            .map(|id| network.arcs[id].remaining)
            .collect(),
        source_side,
        bottlenecks,
    })
}

struct Arc {
    to: usize,
    remaining: u64,
}

struct Residual {
    outgoing: Vec<Vec<usize>>,
    arcs: Vec<Arc>,
}

impl Residual {
    fn add(&mut self, from: usize, to: usize, capacity: u64) -> usize {
        // Pair adjacent IDs so id ^ 1 always cancels this specific edge, even for self-loops.
        let id = self.arcs.len();
        self.outgoing[from].push(id);
        self.outgoing[to].push(id + 1);
        self.arcs.push(Arc {
            to,
            remaining: capacity,
        });
        self.arcs.push(Arc {
            to: from,
            remaining: 0,
        });
        id
    }

    fn solve(&mut self, source: usize, sink: usize) -> Vec<bool> {
        let mut parent = vec![None; self.outgoing.len()];
        let mut queue = VecDeque::new();
        loop {
            parent.fill(None);
            queue.clear();
            queue.push_back((source, u64::MAX));
            let mut amount = 0;
            'search: while let Some((node, limit)) = queue.pop_front() {
                for &id in &self.outgoing[node] {
                    let Arc { to, remaining } = self.arcs[id];
                    if remaining == 0 || to == source || parent[to].is_some() {
                        continue;
                    }
                    parent[to] = Some(id);
                    let next_limit = limit.min(remaining);
                    if to == sink {
                        amount = next_limit;
                        break 'search;
                    }
                    queue.push_back((to, next_limit));
                }
            }
            if amount == 0 {
                return parent[..source].iter().map(Option::is_some).collect();
            }
            let mut node = sink;
            while let Some(id) = parent[node] {
                self.arcs[id].remaining -= amount;
                self.arcs[id ^ 1].remaining += amount;
                node = self.arcs[id ^ 1].to;
            }
        }
    }
}
