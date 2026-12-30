//! Manage a stack of loaded scenes at simulation boundaries.
//!
//! Push a pause overlay when the level should resume later. Replace the active
//! scene when it should unload immediately. Clear the stack to leave all scenes
//! without briefly resuming each one.
//!
//! ```
//! use vonk_scene::{SceneStack, Transition};
//! let mut scenes = SceneStack::default();
//! scenes.apply(Transition::Push("base"), |_, _| {});
//! scenes.apply(Transition::Push("overlay"), |_, _| {});
//! scenes.apply(Transition::Pop, |_, _| {});
//! assert_eq!(scenes.active().copied(), Some("base"));
//! ```
#![forbid(unsafe_code)]

/// A change to apply at the next safe transition point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transition<S> {
    /// Suspend the current scene and load an overlay.
    Push(S),
    /// Unload the top scene and resume the one underneath.
    Pop,
    /// Swap the active scene without disturbing suspended scenes.
    Replace(S),
    /// Unload all scenes from top to bottom.
    Clear,
}

/// Lifecycle notification delivered while the scene is still accessible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Initialize a newly active scene.
    Load,
    /// Suspend updates until an overlay closes.
    Pause,
    /// Continue with the retained state.
    Resume,
    /// Release resources before the scene is dropped.
    Unload,
}

/// Loaded scenes in bottom-to-top order.
#[derive(Debug, Clone)]
pub struct SceneStack<S>(Vec<S>);

impl<S> Default for SceneStack<S> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<S> SceneStack<S> {
    /// Borrows the only scene that receives gameplay updates.
    pub fn active(&mut self) -> Option<&mut S> {
        self.0.last_mut()
    }

    /// Applies a transition synchronously, calling `notify` for each lifecycle event.
    ///
    /// Popping an empty stack does nothing. Replacing an empty stack loads the
    /// first scene. Apply [`Transition::Clear`] before shutdown if explicit
    /// unload hooks are needed.
    ///
    /// # Examples
    ///
    /// Replacing an overlay keeps the underlying scene paused until the new
    /// overlay closes.
    ///
    /// ```
    /// use vonk_scene::{Event, SceneStack, Transition};
    ///
    /// let mut stack = SceneStack::default();
    /// stack.apply(Transition::Push("game"), |_, _| {});
    /// stack.apply(Transition::Push("menu"), |_, _| {});
    /// let mut events = Vec::new();
    /// stack.apply(Transition::Replace("settings"), |s, e| events.push((*s, e)));
    /// stack.apply(Transition::Pop, |s, e| events.push((*s, e)));
    /// assert_eq!(events, [
    ///     ("menu", Event::Unload), ("settings", Event::Load),
    ///     ("settings", Event::Unload), ("game", Event::Resume),
    /// ]);
    /// ```
    ///
    /// # Panics
    /// If `notify` panics, earlier lifecycle events and stack changes are not undone.
    pub fn apply(&mut self, action: Transition<S>, mut notify: impl FnMut(&mut S, Event)) {
        let mut incoming = match action {
            Transition::Push(scene) => {
                if let Some(old) = self.active() {
                    notify(old, Event::Pause);
                }
                scene
            }
            Transition::Replace(scene) => {
                self.unload(&mut notify);
                scene
            }
            Transition::Pop => {
                self.unload(&mut notify);
                if let Some(next) = self.active() {
                    notify(next, Event::Resume);
                }
                return;
            }
            Transition::Clear => {
                while let Some(mut old) = self.0.pop() {
                    notify(&mut old, Event::Unload);
                }
                return;
            }
        };
        notify(&mut incoming, Event::Load);
        self.0.push(incoming);
    }

    fn unload(&mut self, notify: &mut impl FnMut(&mut S, Event)) {
        if let Some(mut old) = self.0.pop() {
            notify(&mut old, Event::Unload);
        }
    }
}
