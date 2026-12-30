//! Guarded transitions for an application-defined state.
//!
//! Put the transition policy in the guard, including the decision to accept or
//! reject a request for the current state. Trigger entry effects only when
//! `transition` succeeds.
//!
//! ```
//! use vonk_state::State;
//!
//! let mut screen = State::new("playing");
//! assert!(screen.transition("paused", |from, _| *from == "playing"));
//! assert!(!screen.transition("paused", |from, to| from != to));
//! assert_eq!(*screen.current(), "paused");
//! ```

#![forbid(unsafe_code)]

/// A value that can be replaced only when a transition guard approves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State<T> {
    current: T,
}

impl<T> State<T> {
    /// Starts in `initial` without consulting a guard.
    #[must_use]
    pub const fn new(initial: T) -> Self {
        Self { current: initial }
    }

    /// Borrows the most recently accepted value.
    #[must_use]
    pub const fn current(&self) -> &T {
        &self.current
    }

    /// Replaces the current value if the guard approves and reports acceptance.
    ///
    /// Calls `guard` once with the current and proposed values, even for
    /// repeated requests. A denial drops `next` and keeps the current value.
    pub fn transition(&mut self, next: T, guard: impl FnOnce(&T, &T) -> bool) -> bool {
        if !guard(&self.current, &next) {
            return false;
        }
        self.current = next;
        true
    }
}
