#![doc = include_str!("../README.md")]

use std::collections::HashSet;
use std::fmt;

/// A grid position or offset in whole cells, with x right and y down.
pub type Cell = (i32, i32);

/// Clockwise rotation around the footprint's local origin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuarterTurn {
    /// Keep the original offsets.
    #[default]
    Zero,
    /// Rotate 90 degrees: `(x, y)` becomes `(-y, x)`.
    One,
    /// Rotate 180 degrees.
    Two,
    /// Rotate 270 degrees.
    Three,
}

impl QuarterTurn {
    fn translate(self, (x, y): Cell, (dx, dy): Cell) -> Option<Cell> {
        Some(match self {
            Self::Zero => (x.checked_add(dx)?, y.checked_add(dy)?),
            Self::One => (x.checked_sub(dy)?, y.checked_add(dx)?),
            Self::Two => (x.checked_sub(dx)?, y.checked_sub(dy)?),
            Self::Three => (x.checked_add(dy)?, y.checked_sub(dx)?),
        })
    }
}

/// A footprint that cannot produce a complete list of world cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementError {
    /// The caller supplied no offsets.
    Empty,
    /// A world coordinate falls outside the signed 32-bit range.
    Overflow {
        /// Zero-based index of the first unrepresentable cell in the input.
        index: usize,
    },
}

impl fmt::Display for PlacementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty footprint"),
            Self::Overflow { index } => write!(f, "world coordinate overflow at offset {index}"),
        }
    }
}

impl std::error::Error for PlacementError {}

/// A reason to reject a preview, with the affected world cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementIssue {
    /// A previous offset already covered this cell.
    Duplicate(Cell),
    /// The cell lies outside the caller's grid.
    OutOfBounds(Cell),
    /// The cell already contains a blocker.
    Occupied(Cell),
    /// The caller's placement rule rejected the cell.
    Restricted(Cell),
}

/// A snapshot of the proposed placement. An empty issue list indicates success.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    /// All world cells in input order, including repeated and rejected cells.
    pub cells: Vec<Cell>,
    /// Reasons to reject the proposal in the order found by [`preview`].
    pub issues: Vec<PlacementIssue>,
}

/// Rotates and translates a footprint, then checks each cell without reserving it.
///
/// The `anchor` locates local `(0, 0)` and need not belong to `offsets`.
/// In input order, each repeated cell yields only [`PlacementIssue::Duplicate`].
/// For each first occurrence, `in_bounds` runs first. Only in-bounds cells
/// reach `occupied` and then `allowed`. Both can report issues for one cell.
/// Use read-only queries; the caller controls any callback side effects.
///
/// # Examples
///
/// ```
/// use vonk_placement::{PlacementIssue, QuarterTurn, preview};
///
/// let site = preview(&[(1, 0)], (2, 1), QuarterTurn::One,
///     |_| true, |_| false, |(_, y)| y < 2)?;
/// assert_eq!(site.issues, [PlacementIssue::Restricted((2, 2))]);
/// # Ok::<(), vonk_placement::PlacementError>(())
/// ```
///
/// # Errors
///
/// Returns [`PlacementError::Empty`] for no offsets or [`PlacementError::Overflow`]
/// if a final coordinate cannot fit in `i32`. Neither error invokes any query.
pub fn preview(
    offsets: &[Cell],
    anchor: Cell,
    turn: QuarterTurn,
    mut in_bounds: impl FnMut(Cell) -> bool,
    mut occupied: impl FnMut(Cell) -> bool,
    mut allowed: impl FnMut(Cell) -> bool,
) -> Result<Preview, PlacementError> {
    if offsets.is_empty() {
        return Err(PlacementError::Empty);
    }
    let mut cells = Vec::with_capacity(offsets.len());
    for (index, &offset) in offsets.iter().enumerate() {
        cells.push(
            turn.translate(anchor, offset)
                .ok_or(PlacementError::Overflow { index })?,
        );
    }

    let mut seen = HashSet::with_capacity(cells.len());
    let mut issues = Vec::new();
    for &cell in &cells {
        if !seen.insert(cell) {
            issues.push(PlacementIssue::Duplicate(cell));
        } else if !in_bounds(cell) {
            issues.push(PlacementIssue::OutOfBounds(cell));
        } else {
            if occupied(cell) {
                issues.push(PlacementIssue::Occupied(cell));
            }
            if !allowed(cell) {
                issues.push(PlacementIssue::Restricted(cell));
            }
        }
    }
    Ok(Preview { cells, issues })
}
