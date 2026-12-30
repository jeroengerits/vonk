//! Keyboard navigation and pointer selection for indexed menus.
//!
//! Use `hit_test` to map a pointer to a row, then check `select` before
//! activating it. Otherwise a rejected click could activate the previously
//! selected item.
//!
//! ```
//! use vonk_ui::Menu;
//!
//! let mut menu = Menu::new(3);
//! menu.set_enabled(1, false);
//! menu.next_item();
//! assert_eq!(menu.activate(), Some(2));
//! let rows = [(0..80, 0..20), (0..80, 20..40), (0..80, 40..60)];
//! if let Some(item) = menu.hit_test(10, 5, &rows) {
//!     menu.select(item);
//! }
//! assert_eq!(menu.selected(), Some(0));
//! ```

#![forbid(unsafe_code)]

pub mod widgets;

use std::ops::Range;

/// A fixed list of items with at most one enabled item in focus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    enabled: Box<[bool]>,
    selected: Option<usize>,
}

impl Menu {
    /// Enables all `count` items and focuses the first, if present.
    ///
    /// # Panics
    ///
    /// Panics if the item storage would exceed `isize::MAX` bytes.
    #[must_use]
    pub fn new(count: usize) -> Self {
        Self {
            enabled: vec![true; count].into_boxed_slice(),
            selected: (count > 0).then_some(0),
        }
    }

    /// Returns the focused index, or `None` when no item is enabled.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Returns the action index for one activation without moving focus.
    ///
    /// Call once per activation press. Empty and fully disabled menus return `None`.
    #[must_use]
    pub const fn activate(&self) -> Option<usize> {
        self.selected()
    }

    /// Focuses an enabled item, returning `false` on a disabled or missing index.
    pub fn select(&mut self, index: usize) -> bool {
        if self.enabled.get(index) != Some(&true) {
            return false;
        }
        self.selected = Some(index);
        true
    }

    /// Changes item availability, returning `false` only for a missing index.
    ///
    /// Disabling the focused item advances focus. Enabling the first available
    /// item restores focus when the menu has no selection.
    pub fn set_enabled(&mut self, index: usize, enabled: bool) -> bool {
        let Some(item) = self.enabled.get_mut(index) else {
            return false;
        };
        *item = enabled;
        if enabled && self.selected.is_none() {
            self.selected = Some(index);
        } else if !enabled && self.selected == Some(index) {
            self.next_item();
        }
        true
    }

    /// Advances to the next enabled item, wrapping past the last item.
    pub fn next_item(&mut self) {
        if let Some(index) = self.selected {
            self.selected = (index + 1..self.enabled.len())
                .chain(0..=index)
                .find(|&i| self.enabled[i]);
        }
    }

    /// Moves to the previous enabled item, wrapping before the first item.
    pub fn previous_item(&mut self) {
        if let Some(index) = self.selected {
            self.selected = (index..self.enabled.len())
                .chain(0..index)
                .rev()
                .find(|&i| self.enabled[i]);
        }
    }

    /// Finds the first enabled item containing `(x, y)` without changing focus.
    ///
    /// Each pair gives the horizontal and vertical ranges of one item in
    /// index order. Left and top edges are included; right and bottom edges
    /// are excluded. Unpaired items and rectangles are ignored.
    #[must_use]
    pub fn hit_test(&self, x: i32, y: i32, bounds: &[(Range<i32>, Range<i32>)]) -> Option<usize> {
        self.enabled
            .iter()
            .zip(bounds)
            .position(|(&enabled, (xs, ys))| enabled && xs.contains(&x) && ys.contains(&y))
    }
}

/// Returns half-open item bounds in menu order for a vertical stack.
///
/// `stride` measures the distance between successive top edges. Coordinates
/// outside the signed range are clipped. Pass the result to [`Menu::hit_test`].
pub fn vertical<const N: usize>(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    stride: i32,
) -> [(Range<i32>, Range<i32>); N] {
    let clip = |edge: i128| edge.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32;
    let mut top = i128::from(y);
    std::array::from_fn(|_| {
        let row = clip(top)..clip(top + i128::from(height));
        top += i128::from(stride);
        (x..x.saturating_add_unsigned(width), row)
    })
}
