//! Desktop events and presentation of fixed-size RGB frames.
//!
//! Enable `desktop` to open a window on the main thread. macOS needs SDL2
//! discoverable through `pkg-config` (Homebrew: `brew install sdl2 pkg-config`).
//! Other platforms build bundled SDL2 with `CMake` and a C compiler. Linux also
//! needs development headers for the desired display and audio drivers.
//! The default `audio` feature enables the playback queue with `desktop`.
//! Disable defaults for a window that never opens an audio device.
//!
//! `cargo test --locked -p vonk-window --all-features` runs a finite smoke
//! test with dummy video, once with dummy audio and once without an audio
//! device. Physical fullscreen, scaling and sound require a desktop check.
//!
//! Route focus changes through the same event sequence as button changes. Clear
//! input at the point of focus loss so later events are handled in their
//! original order.
//!
//! ```
//! use vonk_input::{Button, Input, Key};
//! use vonk_window::Event;
//!
//! let mut input = Input::new(8);
//! let key = Button::Key(Key::Space);
//! input.bind(key, "confirm");
//! for event in [Event::Button(key, true), Event::Focus(false)] {
//!     match event {
//!         Event::Button(button, true) => { input.press(button); }
//!         Event::Button(button, false) => { input.release(button); }
//!         Event::Focus(false) => input.clear(),
//!         _ => {}
//!     }
//! }
//! assert!(input.tick().is_empty());
//! ```
#![forbid(unsafe_code)]

use std::fmt;
use vonk_input::Button;

#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
mod frame;

#[cfg(all(feature = "desktop", feature = "audio"))]
pub use desktop::AudioOutput;
#[cfg(feature = "desktop")]
pub use desktop::{UiEvent, Window};

/// A platform event in arrival order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    /// The user requested application exit or closed the window.
    Quit,
    /// Keyboard focus changed. Clear held inputs on `false`.
    Focus(bool),
    /// A physical button was pressed (`true`) or released (`false`).
    Button(Button, bool),
    /// Logical pixel coordinates, or `(-1, -1)` outside the image.
    Pointer(i32, i32),
    /// Drawable width and height in pixels, or `(0, 0)` while minimized.
    Resized(u32, u32),
}

/// A window startup or frame presentation failure.
#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    /// A logical dimension is zero or the frame cannot be represented.
    Dimensions,
    /// The provided frame does not match the logical RGB image.
    FrameLength {
        /// Required byte count, including all three channels.
        expected: usize,
        /// Supplied byte count.
        actual: usize,
    },
    /// The platform failed to initialize or draw the frame.
    Video(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dimensions => f.write_str("invalid logical RGB frame dimensions"),
            Self::FrameLength { expected, actual } => {
                write!(f, "expected {expected} RGB bytes, got {actual}")
            }
            Self::Video(reason) => write!(f, "window video error: {reason}"),
        }
    }
}

impl std::error::Error for Error {}
