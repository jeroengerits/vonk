//! Map physical buttons to actions and consume them on simulation ticks.
//!
//! Forward button transitions as they arrive. Call [`Input::tick`] once per
//! update, skipping frames with no updates. Call [`Input::clear`] on focus loss.
//!
//! ```
//! use vonk_input::{Button, Input, Key};
//!
//! let mut input = Input::new(8);
//! let key = Button::Key(Key::Space);
//! input.bind(key, "confirm");
//! input.press(key);
//! input.release(key);
//! assert_eq!(input.tick(), ["confirm"]);
//! assert!(input.tick().is_empty());
//! ```

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// Keyboard controls recognized by the host.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Key {
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Space bar.
    Space,
    /// Enter or Return.
    Enter,
    /// Escape.
    Escape,
    /// The R key.
    R,
    /// The M key.
    M,
    /// The S key.
    S,
    /// The L key.
    L,
    /// The P key.
    P,
    /// The Q key.
    Q,
    /// The W key.
    W,
}

/// A physical button identified independently of its assigned action.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Button {
    /// A keyboard key.
    Key(Key),
    /// A mouse button number.
    Mouse(u8),
    /// A controller identifier and a button number on that controller.
    Controller(u32, u8),
}

#[derive(Clone, Debug)]
struct Repeat {
    delay: u32,
    interval: u32,
    remaining: Option<u32>,
}

/// Ordered activations and optional tick-based repeats for a game's actions.
#[derive(Clone, Debug)]
pub struct Input<A> {
    capacity: usize,
    bindings: BTreeMap<Button, A>,
    down: BTreeMap<Button, A>,
    pending: Vec<A>,
    repeats: BTreeMap<A, Repeat>,
}

impl<A: Copy + Ord> Input<A> {
    /// Allows up to `capacity` pending activations. Zero rejects all presses.
    #[must_use]
    pub const fn new(capacity: usize) -> Self {
        Self {
            capacity,
            bindings: BTreeMap::new(),
            down: BTreeMap::new(),
            pending: Vec::new(),
            repeats: BTreeMap::new(),
        }
    }

    /// Assigns a button, releasing its previous action if the binding changes.
    ///
    /// Queued activations keep the action resolved at press time.
    pub fn bind(&mut self, button: Button, action: A) {
        if self.bindings.insert(button, action) != Some(action) {
            self.release(button);
        }
    }

    /// Repeats an action `delay` ticks after activation, then every `interval` ticks.
    ///
    /// A zero delay first repeats on the following tick. A zero interval
    /// returns `false` and leaves the previous settings unchanged. Updating a
    /// held action restarts its delay. Actions default to one activation per press.
    pub fn set_repeat(&mut self, action: A, delay: u32, interval: u32) -> bool {
        if interval == 0 {
            return false;
        }
        let delay = delay.max(1);
        self.repeats.insert(
            action,
            Repeat {
                delay,
                interval,
                remaining: self.held(action).then_some(delay),
            },
        );
        true
    }

    /// Accepts a new button press, queuing only the first press of each held action.
    ///
    /// Returns `false` without changing state for unbound or duplicate presses,
    /// or if a new activation would exceed capacity. Additional buttons for
    /// an already held action remain usable even when the queue is full.
    pub fn press(&mut self, button: Button) -> bool {
        let Some(&action) = self.bindings.get(&button) else {
            return false;
        };
        if self.down.contains_key(&button) {
            return false;
        }
        if !self.held(action) {
            if self.pending.len() >= self.capacity {
                return false;
            }
            self.pending.push(action);
            if let Some(repeat) = self.repeats.get_mut(&action) {
                repeat.remaining = Some(repeat.delay);
            }
        }
        self.down.insert(button, action);
        true
    }

    /// Stops repeat after the last alias is released, preserving pending taps.
    pub fn release(&mut self, button: Button) {
        if let Some(action) = self.down.remove(&button)
            && !self.held(action)
            && let Some(repeat) = self.repeats.get_mut(&action)
        {
            repeat.remaining = None;
        }
    }

    /// Reports whether any accepted button for this action is still down.
    #[must_use]
    pub fn held(&self, action: A) -> bool {
        self.down.values().any(|&held| held == action)
    }

    /// Drains activations in press order, then appends due repeats in action order.
    ///
    /// Repeats are generated on the tick and consume no pending queue capacity.
    #[must_use]
    pub fn tick(&mut self) -> Vec<A> {
        let mut actions = std::mem::take(&mut self.pending);
        for (&action, repeat) in &mut self.repeats {
            if let Some(remaining) = &mut repeat.remaining {
                if *remaining == 0 {
                    actions.push(action);
                    *remaining = repeat.interval;
                }
                *remaining -= 1;
            }
        }
        actions
    }

    /// Discards pending activations and holds, keeping bindings and repeat settings.
    pub fn clear(&mut self) {
        self.pending.clear();
        self.down.clear();
        for repeat in self.repeats.values_mut() {
            repeat.remaining = None;
        }
    }
}
