//! Uniform-cost movement on boards, graphs and optional 3D navigation meshes.
//!
//! Use `next_step` on a rectangular board and `next_step_by` for custom
//! neighbors. Handle arrival separately if the caller needs to distinguish it
//! from an unreachable goal.
//!
//! ```
//! let map = [[0,0],[1,0]];
//! assert_eq!(vonk_pathfinding::next_step(&map,(0,0),(1,1),|t| *t==0), Some((1,0)));
//! ```
#![forbid(unsafe_code)]
use std::collections::{HashSet, VecDeque};

#[cfg(feature = "ai")]
mod navigation;
#[cfg(feature = "ai")]
pub use navigation::{Agent, Behavior, NavMesh, Status, visible};

/// Returns the first step of a shortest passable path, or `None` if no step exists.
///
/// The start may be occupied. Ties follow [`vonk_board::neighbors`] order.
pub fn next_step<T, const W: usize>(
    rows: &[[T; W]],
    start: (usize, usize),
    goal: (usize, usize),
    passable: impl Fn(&T) -> bool,
) -> Option<(usize, usize)> {
    if start == goal || start.0 >= W || start.1 >= rows.len() || goal.0 >= W || goal.1 >= rows.len()
    {
        return None;
    }
    next_step_by(start, goal, |cell| {
        vonk_board::neighbors(cell, W, rows.len()).filter(|&(x, y)| passable(&rows[y][x]))
    })
}

/// Finds a shortest first hop on a finite unweighted graph, breaking ties in neighbor order.
/// Returns `None` for an unreachable goal or a zero-length route.
pub fn next_step_by<N: Copy + Eq + std::hash::Hash, I: IntoIterator<Item = N>>(
    start: N,
    goal: N,
    neighbors: impl FnMut(N) -> I,
) -> Option<N> {
    search(start, goal, neighbors, |_, _| {})
}

fn search<N: Copy + Eq + std::hash::Hash, I: IntoIterator<Item = N>>(
    start: N,
    goal: N,
    mut neighbors: impl FnMut(N) -> I,
    mut discover: impl FnMut(N, N),
) -> Option<N> {
    if start == goal {
        return None;
    }
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, start)]);
    while let Some((cell, first)) = queue.pop_front() {
        for p in neighbors(cell) {
            if !seen.insert(p) {
                continue;
            }
            discover(cell, p);
            let step = if cell == start { p } else { first };
            if p == goal {
                return Some(step);
            }
            queue.push_back((p, step));
        }
    }
    None
}
