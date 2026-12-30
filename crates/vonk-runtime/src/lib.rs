//! Drive a game with ordered events and elapsed nanoseconds.
//!
//! [`advance`] needs no window. The optional `desktop` feature adds a paced
//! loop with presentation. The default `audio` feature adds the mono mixer
//! and, with `desktop`, playback buffering. Disable defaults for silent builds.
//!
//! Use `advance` for a headless replay. Supply the events in recorded order and
//! stop feeding frames once the returned decision requests shutdown.
//!
//! ```
//! use vonk_runtime::{advance, Application, Event};
//!
//! struct Counter(u64);
//!
//! impl Application for Counter {
//!     fn update(&mut self, ns: u64) -> vonk_runtime::Result<()> {
//!         self.0 += ns;
//!         Ok(())
//!     }
//! }
//!
//! let mut app = Counter(0);
//! advance(&mut app, [], 10)?;
//! assert!(advance(&mut app, [Event::Quit], 20)?.quit);
//! assert_eq!(app.0, 10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
#![forbid(unsafe_code)]
pub use vonk_window::Event;
/// Platform or game failure.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Shared lifecycle state with an optional mono mixer.
pub struct Controls {
    /// Game-owned transitions and audio preference.
    pub lifecycle: vonk_app::Lifecycle,
    /// Voices owned by this application.
    #[cfg(feature = "audio")]
    pub mixer: vonk_audio::Mixer,
}

impl Controls {
    /// Starts unmuted. `voices` sets mixer capacity when `audio` is enabled.
    pub fn new(voices: usize) -> Self {
        #[cfg(not(feature = "audio"))]
        let _ = voices;
        Self {
            lifecycle: Default::default(),
            #[cfg(feature = "audio")]
            mixer: vonk_audio::Mixer::new(voices),
        }
    }
    /// Discards pending voices so unmuting cannot resume a stale cue.
    pub fn toggle_mute(&mut self) {
        self.lifecycle.toggle_mute();
        #[cfg(feature = "audio")]
        self.mixer.clear();
    }
}

/// Callbacks shared by scripted and interactive frames.
pub trait Application {
    /// Supplies common shutdown and mute state for the default callbacks.
    fn controls(&self) -> Option<&Controls> {
        None
    }
    /// Supplies the game's voices for the default mixing callback.
    #[cfg(feature = "audio")]
    fn mixer(&mut self) -> Option<&mut vonk_audio::Mixer> {
        None
    }
    /// Handles a platform event other than quit.
    fn event(&mut self, _event: Event) {}
    /// Requests orderly shutdown before another update.
    fn quitting(&self) -> bool {
        self.controls().is_some_and(|c| c.lifecycle.quitting())
    }
    /// Flushes game-owned state on orderly shutdown.
    fn shutdown(&mut self) {}
    /// Advances the game by elapsed nanoseconds.
    ///
    /// # Errors
    /// Return a simulation or persistence error to terminate execution.
    fn update(&mut self, ns: u64) -> Result<()>;
    /// Identifies the current sound context. A change discards queued samples.
    fn audio_context(&self) -> u64 {
        0
    }
    /// Indicates that the game has no audio to produce.
    fn muted(&self) -> bool {
        self.controls().is_none_or(|c| c.lifecycle.muted())
    }
    /// Writes mono samples when audio is enabled.
    fn mix(&mut self, output: &mut [f32]) {
        #[cfg(feature = "audio")]
        if let Some(mixer) = self.mixer() {
            mixer.render(output);
            return;
        }
        output.fill(0.);
    }
}

/// Presentation decisions following a single event batch.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    /// Stop driving this application.
    pub quit: bool,
    /// Present even when the image is unchanged.
    pub refresh: bool,
    /// Discard audio belonging to an earlier state.
    pub clear_audio: bool,
}

/// Dispatches events in order and advances once unless shutdown was requested.
///
/// # Errors
/// Propagates [`Application::update`] failures.
pub fn advance(
    app: &mut impl Application,
    events: impl IntoIterator<Item = Event>,
    ns: u64,
) -> Result<Frame> {
    let mut frame = Frame::default();
    let previous = (app.audio_context(), app.muted());
    for event in events {
        match event {
            Event::Quit => {
                frame.quit = true;
                break;
            }
            Event::Focus(_) => {
                frame.refresh = true;
                frame.clear_audio = true;
            }
            Event::Resized(..) => frame.refresh = true,
            _ => {}
        }
        app.event(event);
    }
    if !frame.quit && !app.quitting() {
        app.update(ns)?;
    }
    frame.quit |= app.quitting();
    if frame.quit {
        app.shutdown();
    }
    frame.clear_audio |= previous != (app.audio_context(), app.muted());
    Ok(frame)
}

/// Presents a full-frame scene, falling back to software on resize or native failure.
///
/// The scratch canvas must match the logical window dimensions. Returns true when
/// SDL drew the scene directly. SDL can select a software driver on headless hosts.
/// # Errors
/// Returns the fallback presentation error if both paths fail.
#[cfg(feature = "gpu")]
pub fn present_scene(
    window: &mut vonk_window::Window,
    scene: &mut vonk_render::Scene<'_>,
    scratch: &mut vonk_render::Canvas,
    clear: vonk_render::Color,
) -> Result<bool> {
    if matches!(window.present_scene(scene, clear, None), Ok(true)) {
        return Ok(true);
    }
    let (w, h) = scratch.size();
    let camera = vonk_render::Camera::new(
        vonk_render::Rect::new(0, 0, w, h),
        [f64::from(w) / 2., f64::from(h) / 2.],
        1.,
        0.,
    )
    .ok_or("invalid fallback size")?;
    scratch.clear(clear);
    scene.draw(scratch, camera);
    window.present(scratch.pixels())?;
    Ok(false)
}

/// RGB presentation for a desktop application.
#[cfg(feature = "desktop")]
pub trait View<A> {
    /// Updates the image and reports whether its pixels changed.
    fn update(&mut self, app: &A) -> bool;
    /// Supplies the current packed RGB image.
    fn pixels(&self) -> &[u8];
}

/// Runs a paced desktop loop on the main thread with an already initialized window.
///
/// A frame limit allows finite presentation checks without requesting shutdown.
/// The game owns fixed-step catch-up, focus policy and the initial image.
///
/// # Errors
/// Propagates application and presentation failures.
#[cfg(feature = "desktop")]
pub fn run<A: Application>(
    window: &mut vonk_window::Window,
    app: &mut A,
    view: &mut impl View<A>,
    period: std::time::Duration,
    limit: Option<usize>,
) -> Result<()> {
    use std::time::{Duration, Instant};
    let mut last = Instant::now();
    let mut presented = last;
    let mut deadline = last;
    let profile = std::env::var_os("VONK_FRAME_STATS").is_some();
    #[cfg(feature = "audio")]
    let mut samples = [0.; 1600];
    for i in 0..limit.unwrap_or(usize::MAX) {
        let now = Instant::now();
        let delta = now.duration_since(last).as_nanos();
        last = now;
        let events = window.poll();
        let polled = profile.then(Instant::now);
        let frame = advance(app, events, u64::try_from(delta).unwrap_or(u64::MAX))?;
        if frame.quit {
            break;
        }
        let updated = profile.then(Instant::now);
        #[cfg(feature = "audio")]
        pump_audio(window.audio(), app, frame.clear_audio, &mut samples);
        let mixed = profile.then(Instant::now);
        if view.update(app)
            || frame.refresh
            || now.duration_since(presented) >= Duration::from_secs(1)
        {
            let pre = profile.then(Instant::now);
            window.present(view.pixels())?;
            if let (Some(pre), Some(polled), Some(updated), Some(mixed)) =
                (pre, polled, updated, mixed)
            {
                let end = Instant::now();
                eprintln!(
                    "loop {i} {delta} {} {} {} {} {} {}",
                    end.duration_since(now).as_nanos(),
                    end.duration_since(pre).as_nanos(),
                    polled.duration_since(now).as_nanos(),
                    updated.duration_since(polled).as_nanos(),
                    mixed.duration_since(updated).as_nanos(),
                    pre.duration_since(mixed).as_nanos()
                );
            }
            presented = now;
        }
        if Some(i + 1) != limit {
            let finished = Instant::now();
            deadline = deadline
                .checked_add(period)
                .unwrap_or(finished)
                .max(finished);
            std::thread::sleep(deadline.saturating_duration_since(finished));
        }
    }
    Ok(())
}

#[cfg(all(feature = "desktop", feature = "audio"))]
fn pump_audio(
    audio: &vonk_window::AudioOutput,
    app: &mut impl Application,
    clear: bool,
    samples: &mut [f32],
) {
    if clear {
        audio.clear_audio();
    }
    if !app.muted() {
        let needed = samples.len().saturating_sub(audio.queued_samples());
        if needed > 0 {
            app.mix(&mut samples[..needed]);
            if samples[..needed].iter().any(|&v| v != 0.) {
                audio.queue_audio(&samples[..needed]);
            }
        }
    }
}
