//! Map physical buttons to actions and consume them on simulation ticks.
//!
//! Forward button transitions as they arrive. Call [`Input::tick`] once per
//! update, skipping frames with no updates. Call [`Input::clear`] on focus loss.
//!
//! A press and release can both arrive before the first update. Use `tick` for a
//! jump and `held` for sustained movement so the short tap still triggers the
//! jump.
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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Button {
    /// A keyboard key.
    Key(Key),
    /// A mouse button number.
    Mouse(u8),
    /// A controller identifier and a button number on that controller.
    Controller(u32, u8),
    /// Controller instance, analog axis number and direction (`true` for positive).
    /// Hosts send press and release transitions with hysteresis for each direction.
    Axis(u32, u8, bool),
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
    contexts: Vec<BTreeMap<Button, Option<A>>>,
    axes: BTreeMap<A, f32>,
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
            contexts: Vec::new(),
            axes: BTreeMap::new(),
            down: BTreeMap::new(),
            pending: Vec::new(),
            repeats: BTreeMap::new(),
        }
    }

    /// Assigns a base binding, releasing the hold if the effective action changes.
    ///
    /// Queued activations keep the action resolved at press time.
    pub fn bind(&mut self, button: Button, action: A) {
        self.bindings.insert(button, action);
        self.refresh(button);
    }

    /// Moves a base binding, optionally swapping with an occupied destination.
    ///
    /// Active contexts remain in place. Changed effective mappings release
    /// holds while queued presses keep their original meaning.
    ///
    /// # Errors
    /// Returns `Err(None)` for an unbound source or `Err(Some(action))` for
    /// an occupied destination when `swap` is false. Both preserve all state.
    pub fn rebind(&mut self, from: Button, to: Button, swap: bool) -> Result<(), Option<A>> {
        let action = self.bindings.get(&from).copied().ok_or(None)?;
        if from == to {
            return Ok(());
        }
        if let Some(&other) = self.bindings.get(&to) {
            if !swap {
                return Err(Some(other));
            }
            self.bindings.insert(from, other);
        } else {
            self.bindings.remove(&from);
        }
        self.bindings.insert(to, action);
        self.refresh(from);
        self.refresh(to);
        Ok(())
    }

    /// Returns the effective action after applying all active contexts.
    #[must_use]
    pub fn resolve(&self, button: Button) -> Option<A> {
        self.contexts
            .iter()
            .rev()
            .find_map(|layer| layer.get(&button).copied())
            .unwrap_or_else(|| self.bindings.get(&button).copied())
    }

    fn refresh(&mut self, button: Button) {
        if self.down.contains_key(&button)
            && self.down.get(&button).copied() != self.resolve(button)
        {
            self.release(button);
        }
    }

    /// Overlays button mappings. `None` blocks a button; omitted buttons fall through.
    ///
    /// The last mapping for each button wins. Changed holds end without synthetic
    /// presses. Previously queued actions keep their original meaning.
    pub fn push_context(&mut self, mappings: impl IntoIterator<Item = (Button, Option<A>)>) {
        let layer: BTreeMap<_, _> = mappings.into_iter().collect();
        for (&button, &action) in &layer {
            if self.down.get(&button).copied() != action {
                self.release(button);
            }
        }
        self.contexts.push(layer);
    }

    /// Removes the newest overlay, returning `false` when only base bindings remain.
    pub fn pop_context(&mut self) -> bool {
        let Some(layer) = self.contexts.pop() else {
            return false;
        };
        for button in layer.into_keys() {
            self.refresh(button);
        }
        true
    }

    /// Stores a signed sample, rescaling magnitudes outside `dead_zone` to zero through one.
    ///
    /// Non-finite samples or dead zones outside `[0, 1)` return `false` without changes.
    /// Finite samples saturate at ±1. Axes are independent of button contexts and repeats.
    pub fn set_axis(&mut self, action: A, sample: f32, dead_zone: f32) -> bool {
        if !sample.is_finite() || !(0.0..1.0).contains(&dead_zone) {
            return false;
        }
        let magnitude = (sample.abs().min(1.0) - dead_zone).max(0.0) / (1.0 - dead_zone);
        self.axes.insert(action, magnitude.copysign(sample));
        true
    }

    /// Returns the last normalized sample, defaulting to zero until updated.
    #[must_use]
    pub fn axis(&self, action: A) -> f32 {
        self.axes.get(&action).copied().unwrap_or_default()
    }

    /// Combines opposing holds into −1, 0 or 1. Simultaneous holds cancel.
    #[must_use]
    pub fn digital_axis(&self, negative: A, positive: A) -> i8 {
        i8::from(self.held(positive)) - i8::from(self.held(negative))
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
        let Some(action) = self.resolve(button) else {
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

    /// Discards activations, axes and holds, keeping contexts, bindings and repeat settings.
    pub fn clear(&mut self) {
        self.axes.clear();
        self.pending.clear();
        self.down.clear();
        for repeat in self.repeats.values_mut() {
            repeat.remaining = None;
        }
    }
}
