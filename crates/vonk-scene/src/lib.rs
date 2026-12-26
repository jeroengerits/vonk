//! Manage a stack of loaded scenes at simulation boundaries.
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
    /// first scene. Apply `Clear` before shutdown if explicit unload hooks are needed.
    pub fn apply(&mut self, action: Transition<S>, mut notify: impl FnMut(&mut S, Event)) {
        match action {
            Transition::Push(mut scene) => {
                if let Some(old) = self.active() {
                    notify(old, Event::Pause);
                }
                notify(&mut scene, Event::Load);
                self.0.push(scene);
            }
            Transition::Replace(mut scene) => {
                if let Some(mut old) = self.0.pop() {
                    notify(&mut old, Event::Unload);
                }
                notify(&mut scene, Event::Load);
                self.0.push(scene);
            }
            Transition::Pop => {
                if let Some(mut old) = self.0.pop() {
                    notify(&mut old, Event::Unload);
                }
                if let Some(next) = self.active() {
                    notify(next, Event::Resume);
                }
            }
            Transition::Clear => {
                while let Some(mut old) = self.0.pop() {
                    notify(&mut old, Event::Unload);
                }
            }
        }
    }
}
