#![doc = include_str!("../README.md")]

/// A fixed set of nodes with append-only, weighted outgoing edges.
///
/// Each source assigns consecutive zero-based ordinals to its edges, including
/// parallel edges with identical costs. Appending edges preserves prior ordinals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    edges: Box<[Vec<(usize, u64)>]>,
}

impl Graph {
    /// Creates isolated nodes indexed by `0..node_count`, allowing an empty graph.
    ///
    /// # Panics
    ///
    /// Panics if the adjacency list headers would exceed `isize::MAX` bytes.
    #[must_use]
    pub fn new(node_count: usize) -> Self {
        Self {
            edges: vec![Vec::new(); node_count].into_boxed_slice(),
        }
    }

    /// Returns the fixed number of nodes, including isolated nodes.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.edges.len()
    }

    /// Appends one edge from `from` to `to`, allowing self-loops and duplicates.
    ///
    /// Returns `false` without changing the graph if either endpoint is invalid.
    #[must_use]
    pub fn add_directed(&mut self, from: usize, to: usize, cost: u64) -> bool {
        if from >= self.node_count() || to >= self.node_count() {
            return false;
        }
        self.edges[from].push((to, cost));
        true
    }

    /// Appends equal-cost edges in both directions, or one self-loop if `a == b`.
    ///
    /// Returns `false` without changing the graph if either endpoint is invalid.
    #[must_use]
    pub fn add_bidirectional(&mut self, a: usize, b: usize, cost: u64) -> bool {
        if !self.add_directed(a, b, cost) {
            return false;
        }
        if a != b {
            self.edges[b].push((a, cost));
        }
        true
    }

    /// Borrows `(destination, cost)` pairs in insertion order, or an empty slice for an invalid source.
    #[must_use]
    pub fn outgoing(&self, source: usize) -> &[(usize, u64)] {
        self.edges.get(source).map_or(&[], Vec::as_slice)
    }

    /// Checks for a directed path of any cost, including a zero-edge path to the same node.
    ///
    /// Returns `false` if either endpoint is invalid.
    #[must_use]
    pub fn reachable(&self, from: usize, to: usize) -> bool {
        if from >= self.node_count() || to >= self.node_count() {
            return false;
        }
        let mut seen = vec![false; self.node_count()];
        let mut stack = vec![from];
        seen[from] = true;
        while let Some(node) = stack.pop() {
            if node == to {
                return true;
            }
            for &(next, _) in &self.edges[node] {
                if !seen[next] {
                    seen[next] = true;
                    stack.push(next);
                }
            }
        }
        false
    }

    /// Groups nodes connected in either direction, ignoring costs and including isolated nodes.
    ///
    /// Members are ascending within each component. Components are ordered by
    /// their smallest member, independent of edge insertion order.
    #[must_use]
    pub fn weak_components(&self) -> Vec<Vec<usize>> {
        let mut parent: Vec<_> = (0..self.node_count()).collect();
        let mut size = vec![1; self.node_count()];
        for (from, edges) in self.edges.iter().enumerate() {
            let mut a = root(&mut parent, from);
            for &(to, _) in edges {
                let mut b = root(&mut parent, to);
                if a == b {
                    continue;
                }
                if size[a] < size[b] {
                    std::mem::swap(&mut a, &mut b);
                }
                parent[b] = a;
                size[a] += size[b];
            }
        }

        // Assign output positions on first encounter so union roots need not be minima.
        let mut positions = vec![None; self.node_count()];
        let mut components = Vec::new();
        for node in 0..self.node_count() {
            let representative = root(&mut parent, node);
            let position = positions[representative].get_or_insert_with(|| {
                components.push(Vec::with_capacity(size[representative]));
                components.len() - 1
            });
            components[*position].push(node);
        }
        components
    }
}

fn root(parent: &mut [usize], mut node: usize) -> usize {
    while parent[node] != node {
        parent[node] = parent[parent[node]];
        node = parent[node];
    }
    node
}
