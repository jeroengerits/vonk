use std::collections::BTreeMap;

use sdl2::audio::{AudioQueue, AudioSpecDesired};
use sdl2::controller::GameController;
use sdl2::event::{Event as Native, WindowEvent};
use sdl2::keyboard::Scancode;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;
use sdl2::render::{Texture, WindowCanvas};
use sdl2::video::FullscreenType;
use vonk_input::{Button, Key};

use super::{Error, Event, frame::Frame};

const SAMPLE_RATE: i32 = 48_000;
const MAX_SAMPLES: usize = SAMPLE_RATE as usize / 10;

/// A resizable desktop window owning the process event pump and optional audio queue.
///
/// Create and use a single window on the main thread. Dropping it releases
/// the pump so another window can be opened.
///
/// # Examples
///
/// ```no_run
/// use vonk_window::{Event, Window};
///
/// let mut window = Window::new("Preview", 160, 90)?;
/// if !window.poll().contains(&Event::Quit) {
///     window.present(&vec![128; 160 * 90 * 3])?;
/// }
/// # Ok::<(), vonk_window::Error>(())
/// ```
pub struct Window {
    // Keep this texture private to its creating canvas. The renderer releases
    // its textures before dropping its reference to the native window.
    texture: Texture,
    canvas: WindowCanvas,
    frame: Frame,
    pump: sdl2::EventPump,
    audio: Option<AudioQueue<f32>>,
    controllers: BTreeMap<u32, GameController>,
    controller_system: Option<sdl2::GameControllerSubsystem>,
    minimized: bool,
    focused: bool,
}

impl Window {
    /// Opens a window with a fixed logical image size and optional 48 kHz mono playback.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Dimensions`] for empty or unrepresentable frames and
    /// [`Error::Video`] if the event pump, window, renderer or texture cannot be created.
    pub fn new(title: &str, width: u32, height: u32) -> Result<Self, Error> {
        let frame = Frame::new(width, height)?;
        let sdl = sdl2::init().map_err(Error::Video)?;
        let video = sdl.video().map_err(Error::Video)?;
        let pump = sdl.event_pump().map_err(Error::Video)?;
        let window = video
            .window(title, width, height)
            .position_centered()
            .resizable()
            .allow_highdpi()
            .build()
            .map_err(|e| Error::Video(e.to_string()))?;
        let canvas = window
            .into_canvas()
            .build()
            .map_err(|e| Error::Video(e.to_string()))?;
        let texture = canvas
            .create_texture_streaming(PixelFormatEnum::RGB24, width, height)
            .map_err(|e| Error::Video(e.to_string()))?;
        let audio = sdl.audio().ok().and_then(|audio| {
            let spec = AudioSpecDesired {
                freq: Some(SAMPLE_RATE),
                channels: Some(1),
                samples: Some(1024),
            };
            let queue = audio.open_queue(None, &spec).ok()?;
            queue.resume();
            Some(queue)
        });
        Ok(Self {
            texture,
            canvas,
            frame,
            pump,
            audio,
            controllers: BTreeMap::new(),
            controller_system: sdl.game_controller().ok(),
            minimized: false,
            focused: true,
        })
    }

    /// Drains pending events, consuming F11 to toggle desktop fullscreen.
    ///
    /// OS keyboard repeats and unfocused input are ignored. Mouse coordinates
    /// precede their button transitions. Presses in the letterbox are ignored;
    /// releases still reach the caller so dragging out cannot leave a button held.
    pub fn poll(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        while let Some(event) = self.pump.poll_event() {
            match event {
                Native::Quit { .. } => events.push(Event::Quit),
                Native::Window { win_event, .. } => self.window_event(win_event, &mut events),
                Native::ControllerDeviceAdded { which, .. } => {
                    if let Some(system) = &self.controller_system
                        && let Ok(controller) = system.open(which)
                    {
                        self.controllers
                            .insert(controller.instance_id(), controller);
                    }
                }
                Native::ControllerDeviceRemoved { which, .. } => {
                    self.controllers.remove(&which);
                }
                _ if !self.focused => {}
                Native::KeyDown {
                    scancode: Some(Scancode::F11),
                    repeat: false,
                    ..
                } => {
                    let window = self.canvas.window_mut();
                    let mode = match window.fullscreen_state() {
                        FullscreenType::Off => FullscreenType::Desktop,
                        _ => FullscreenType::Off,
                    };
                    let _ = window.set_fullscreen(mode);
                }
                Native::KeyDown {
                    scancode: Some(code),
                    repeat: false,
                    ..
                }
                | Native::KeyUp {
                    scancode: Some(code),
                    repeat: false,
                    ..
                } => {
                    if let Some(key) = map_key(code) {
                        events.push(Event::Button(
                            Button::Key(key),
                            matches!(event, Native::KeyDown { .. }),
                        ));
                    }
                }
                Native::MouseMotion { x, y, .. } => {
                    self.pointer(x, y, &mut events);
                }
                Native::MouseButtonDown {
                    x, y, mouse_btn, ..
                }
                | Native::MouseButtonUp {
                    x, y, mouse_btn, ..
                } => {
                    let down = matches!(event, Native::MouseButtonDown { .. });
                    if self.pointer(x, y, &mut events) || !down {
                        events.push(Event::Button(Button::Mouse(mouse_btn as u8), down));
                    }
                }
                Native::ControllerButtonDown { which, button, .. }
                | Native::ControllerButtonUp { which, button, .. } => {
                    let down = matches!(event, Native::ControllerButtonDown { .. });
                    events.push(Event::Button(Button::Controller(which, button as u8), down));
                }
                _ => {}
            }
        }
        events
    }

    fn window_event(&mut self, event: WindowEvent, events: &mut Vec<Event>) {
        match event {
            WindowEvent::Close => events.push(Event::Quit),
            WindowEvent::FocusLost | WindowEvent::FocusGained => {
                self.focused = event == WindowEvent::FocusGained;
                events.push(Event::Focus(self.focused));
            }
            WindowEvent::Leave => events.push(Event::Pointer(-1, -1)),
            WindowEvent::Minimized
            | WindowEvent::Maximized
            | WindowEvent::Restored
            | WindowEvent::Resized(..)
            | WindowEvent::SizeChanged(..)
            | WindowEvent::DisplayChanged(_) => {
                match event {
                    WindowEvent::Minimized => self.minimized = true,
                    WindowEvent::Maximized | WindowEvent::Restored => self.minimized = false,
                    _ => {}
                }
                if let Ok((w, h)) = self.drawable() {
                    events.push(Event::Resized(w, h));
                }
            }
            _ => {}
        }
    }

    fn drawable(&self) -> Result<(u32, u32), Error> {
        if self.minimized || self.canvas.window().is_minimized() {
            return Ok((0, 0));
        }
        self.canvas.output_size().map_err(Error::Video)
    }

    fn pointer(&self, x: i32, y: i32, events: &mut Vec<Event>) -> bool {
        let point = self.drawable().ok().and_then(|drawable| {
            self.frame
                .pointer(self.canvas.window().size(), drawable, x, y)
        });
        let (x, y) = point.unwrap_or((-1, -1));
        events.push(Event::Pointer(x, y));
        point.is_some()
    }

    /// Presents tightly packed, row-major RGB bytes with centered black letterboxing.
    ///
    /// A minimized or empty drawable skips the upload after validating the frame.
    ///
    /// # Errors
    ///
    /// Returns [`Error::FrameLength`] unless each logical pixel has three bytes,
    /// or [`Error::Video`] on drawable query, upload or rendering failure.
    pub fn present(&mut self, rgb: &[u8]) -> Result<(), Error> {
        self.frame.check(rgb)?;
        let Some(view) = self.frame.viewport(self.drawable()?) else {
            return Ok(());
        };
        self.texture
            .update(None, rgb, self.frame.pitch())
            .map_err(|e| Error::Video(e.to_string()))?;
        let dest = Rect::new(view.x, view.y, view.width, view.height);
        self.canvas.fill_rect(None).map_err(Error::Video)?;
        self.canvas
            .copy(&self.texture, None, dest)
            .map_err(Error::Video)?;
        self.canvas.present();
        Ok(())
    }

    /// Queues 48 kHz mono PCM, dropping samples beyond 100 ms of buffered sound.
    ///
    /// Playback is best effort. A missing or failed device allows silent play.
    pub fn queue_audio(&self, samples: &[f32]) {
        if let Some(audio) = &self.audio {
            let available = MAX_SAMPLES.saturating_sub(self.queued_samples());
            let count = available.min(samples.len());
            if count > 0 {
                let _ = audio.queue_audio(&samples[..count]);
            }
        }
    }

    /// Discards audio waiting for device playback.
    pub fn clear_audio(&self) {
        if let Some(audio) = &self.audio {
            audio.clear();
        }
    }

    /// Returns the number of buffered mono samples, or zero without a device.
    #[must_use]
    pub fn queued_samples(&self) -> usize {
        self.audio
            .as_ref()
            .map_or(0, |audio| audio.size() as usize / size_of::<f32>())
    }
}

fn map_key(code: Scancode) -> Option<Key> {
    Some(match code {
        Scancode::Left => Key::Left,
        Scancode::Right => Key::Right,
        Scancode::Up => Key::Up,
        Scancode::Down => Key::Down,
        Scancode::Space => Key::Space,
        Scancode::Return | Scancode::KpEnter => Key::Enter,
        Scancode::Escape => Key::Escape,
        Scancode::R => Key::R,
        Scancode::M => Key::M,
        Scancode::S => Key::S,
        Scancode::L => Key::L,
        Scancode::P => Key::P,
        Scancode::Q => Key::Q,
        _ => return None,
    })
}
