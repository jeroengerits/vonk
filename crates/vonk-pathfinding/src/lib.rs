//! Uniform-cost movement on finite boards.
//!
//! ```
//! let map = [[0,0],[1,0]];
//! assert_eq!(vonk_pathfinding::next_step(&map,(0,0),(1,1),|t| *t==0), Some((1,0)));
//! ```
#![forbid(unsafe_code)]
use std::collections::VecDeque;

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
    let mut seen = vec![[false; W]; rows.len()];
    seen[start.1][start.0] = true;
    let mut queue = VecDeque::from([(start, start)]);
    while let Some((cell, first)) = queue.pop_front() {
        for p in vonk_board::neighbors(cell, W, rows.len()) {
            if seen[p.1][p.0] || !passable(&rows[p.1][p.0]) {
                continue;
            }
            seen[p.1][p.0] = true;
            let step = if cell == start { p } else { first };
            if p == goal {
                return Some(step);
            }
            queue.push_back((p, step));
        }
    }
    None
}
