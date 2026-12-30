//! Discrete board operations on row-major arrays. Coordinates are `(x, y)` from the top left.
//!
//! Test the entire footprint with `fits` before writing any cells. After locking
//! a piece, call `compact_rows` once so surviving rows keep their relative
//! order.
//!
//! ```
//! let rows = [[0, 0], [1, 0]];
//! assert!(vonk_board::fits(&rows, [(1, 0), (1, 1)], &0));
//! ```
#![forbid(unsafe_code)]

/// Checks that every signed cell is in bounds and equal to `empty`.
pub fn fits<T: PartialEq, const W: usize>(
    rows: &[[T; W]],
    cells: impl IntoIterator<Item = (i32, i32)>,
    empty: &T,
) -> bool {
    cells.into_iter().all(|(x, y)| {
        x >= 0
            && y >= 0
            && rows
                .get(y.cast_unsigned() as usize)
                .and_then(|row| row.get(x.cast_unsigned() as usize))
                == Some(empty)
    })
}

/// Counts removals and neighboring pairs in the original board.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Compaction {
    /// Number of removed rows.
    pub removed: usize,
    /// Number of pairs that shared an edge before removal.
    pub adjacent: usize,
}

/// Moves retained rows down in order and fills the vacated top rows.
pub fn compact_rows<R: Copy>(
    rows: &mut [R],
    empty: R,
    mut remove: impl FnMut(&R) -> bool,
) -> Compaction {
    let mut result = Compaction::default();
    let mut write = rows.len();
    let mut below = false;
    for read in (0..rows.len()).rev() {
        let clear = remove(&rows[read]);
        if clear {
            result.removed += 1;
            result.adjacent += usize::from(below);
        } else {
            write -= 1;
            rows[write] = rows[read];
        }
        below = clear;
    }
    rows[..write].fill(empty);
    result
}

/// Visits valid left, right, up and down neighbors of an in-bounds cell.
pub fn neighbors(
    (x, y): (usize, usize),
    width: usize,
    height: usize,
) -> impl Iterator<Item = (usize, usize)> {
    [
        (x.wrapping_sub(1), y),
        (x.wrapping_add(1), y),
        (x, y.wrapping_sub(1)),
        (x, y.wrapping_add(1)),
    ]
    .into_iter()
    .filter(move |&(a, b)| x < width && y < height && a < width && b < height)
}
