use std::collections::BTreeMap;

#[cfg(feature = "audio")]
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

#[cfg(feature = "audio")]
const SAMPLE_RATE: i32 = 48_000;
#[cfg(feature = "audio")]
const MAX_SAMPLES: usize = SAMPLE_RATE as usize / 10;

struct Textures<'a> {
    frame: Texture<'a>,
    #[cfg(feature = "gpu")]
    atlas: Option<Texture<'a>>,
}

type Creator = sdl2::render::TextureCreator<sdl2::video::WindowContext>;

self_cell::self_cell!(
    struct TextureCache {
        owner: Creator,
        #[covariant]
        dependent: Textures,
    }
);

/// Desktop input including committed text and editing keys, in arrival order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiEvent {
    /// An ordinary platform event.
    Platform(Event),
    /// Committed UTF-8 input.
    Text(String),
    /// Delete the scalar preceding the caret.
    Backspace,
    /// Traverse focus; true for Shift+Tab.
    Tab(bool),
    /// Vertical wheel units, positive toward later rows.
    Wheel(i32),
}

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
    textures: TextureCache,
    #[cfg(feature = "gpu")]
    lost: bool,
    canvas: WindowCanvas,
    frame: Frame,
    pump: sdl2::EventPump,
    #[cfg(feature = "audio")]
    audio: AudioOutput,
    controllers: BTreeMap<u32, GameController>,
    axes: BTreeMap<(u32, u8), bool>,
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
        let open = || {
            video
                .window(title, width, height)
                .position_centered()
                .resizable()
                .allow_highdpi()
                .build()
                .map_err(|e| Error::Video(e.to_string()))
        };
        let initialize = |builder: sdl2::render::CanvasBuilder| {
            let canvas = builder.build().map_err(|e| Error::Video(e.to_string()))?;
            let texture = TextureCache::try_new(canvas.texture_creator(), |creator| {
                let frame = creator
                    .create_texture_streaming(PixelFormatEnum::RGB24, width, height)
                    .map_err(|e| Error::Video(e.to_string()))?;
                Ok::<_, Error>(Textures {
                    frame,
                    #[cfg(feature = "gpu")]
                    atlas: None,
                })
            })?;
            Ok::<_, Error>((canvas, texture))
        };
        #[cfg(feature = "gpu")]
        let (canvas, texture) = initialize(open()?.into_canvas().accelerated())
            .or_else(|_| initialize(open()?.into_canvas().software()))?;
        #[cfg(not(feature = "gpu"))]
        let (canvas, texture) = initialize(open()?.into_canvas())?;
        #[cfg(feature = "audio")]
        let audio = AudioOutput::open(&sdl);
        Ok(Self {
            #[cfg(feature = "gpu")]
            lost: false,
            textures: texture,
            canvas,
            frame,
            pump,
            #[cfg(feature = "audio")]
            audio,
            controllers: BTreeMap::new(),
            axes: BTreeMap::new(),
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
        self.drain(|event| {
            if let UiEvent::Platform(e) = event {
                events.push(e);
            }
        });
        events
    }

    /// Enables text input and drains editing and ordinary events together.
    ///
    /// Use instead of [`Self::poll`] for the lifetime of a text-enabled window.
    pub fn poll_ui(&mut self) -> Vec<UiEvent> {
        let text = self.canvas.window().subsystem().text_input();
        if !text.is_active() {
            text.start();
        }
        let mut events = Vec::new();
        self.drain(|event| events.push(event));
        events
    }

    fn drain(&mut self, mut send: impl FnMut(UiEvent)) {
        let mut events = Vec::new();
        while let Some(event) = self.pump.poll_event() {
            match event {
                #[cfg(feature = "gpu")]
                Native::RenderDeviceReset { .. } | Native::RenderTargetsReset { .. } => {
                    self.invalidate_renderer();
                    if let Ok((w, h)) = self.drawable() {
                        events.push(Event::Resized(w, h));
                    }
                }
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
                    self.axes.retain(|&(id, axis), positive| {
                        if id == which {
                            events.push(Event::Button(Button::Axis(id, axis, *positive), false));
                        }
                        id != which
                    });
                }
                _ if !self.focused => {}
                Native::TextInput { text, .. } => send(UiEvent::Text(text)),
                Native::KeyDown {
                    scancode: Some(Scancode::Tab),
                    keymod,
                    repeat: false,
                    ..
                } => {
                    use sdl2::keyboard::Mod;
                    send(UiEvent::Tab(
                        keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD),
                    ));
                }
                Native::KeyDown {
                    scancode: Some(Scancode::Backspace),
                    ..
                } => send(UiEvent::Backspace),
                Native::MouseWheel { y, direction, .. } => {
                    send(UiEvent::Wheel(
                        if direction == sdl2::mouse::MouseWheelDirection::Flipped {
                            y
                        } else {
                            y.saturating_neg()
                        },
                    ));
                }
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
                Native::ControllerAxisMotion {
                    which, axis, value, ..
                } => {
                    let axis = axis as u8;
                    let key = (which, axis);
                    let positive = value > 0;
                    if let Some(&held) = self.axes.get(&key) {
                        if held == positive && value.unsigned_abs() > 8192 {
                            continue;
                        }
                        self.axes.remove(&key);
                        events.push(Event::Button(Button::Axis(which, axis, held), false));
                    }
                    if value.unsigned_abs() >= 16384 {
                        self.axes.insert(key, positive);
                        events.push(Event::Button(Button::Axis(which, axis, positive), true));
                    }
                }
                Native::ControllerButtonDown { which, button, .. }
                | Native::ControllerButtonUp { which, button, .. } => {
                    let down = matches!(event, Native::ControllerButtonDown { .. });
                    events.push(Event::Button(Button::Controller(which, button as u8), down));
                }
                _ => {}
            }
            for event in events.drain(..) {
                send(UiEvent::Platform(event));
            }
        }
    }

    fn window_event(&mut self, event: WindowEvent, events: &mut Vec<Event>) {
        match event {
            WindowEvent::Close => events.push(Event::Quit),
            WindowEvent::FocusLost | WindowEvent::FocusGained => {
                self.focused = event == WindowEvent::FocusGained;
                if !self.focused {
                    self.axes.clear();
                }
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

    /// Switches to RGB presentation for the remaining lifetime of a reset renderer.
    #[cfg(feature = "gpu")]
    pub fn invalidate_renderer(&mut self) {
        self.lost = true;
    }

    /// Submits an unscaled logical scene to SDL, using the active native renderer.
    ///
    /// Returns false for a resized drawable, a device reset or an unsupported scene.
    /// The caller must then present the same scene through the RGB path.
    /// Optional RGB readback is for parity checks only.
    ///
    /// # Errors
    /// Reports video or upload failures. A failed submission is never presented.
    #[cfg(feature = "gpu")]
    pub fn present_scene(
        &mut self,
        scene: &mut vonk_render::Scene<'_>,
        clear: vonk_render::Color,
        readback: Option<&mut Vec<u8>>,
    ) -> Result<bool, Error> {
        use sdl2::pixels::Color;
        use vonk_render::Paint;
        let drawable = self.drawable()?;
        if self.lost || drawable != self.frame.size() {
            return Ok(false);
        }
        let rgb = |c: vonk_render::Color| {
            let [r, g, b] = c.channels();
            Color::RGB(r, g, b)
        };
        let mut source: Option<&vonk_render::Texture> = None;
        for (rect, paint) in scene.ordered() {
            let (x, y, w, h) = rect.parts();
            if x.unsigned_abs() > 1 << 28
                || y.unsigned_abs() > 1 << 28
                || w > 1 << 28
                || h > 1 << 28
            {
                return Ok(false);
            }
            if let Paint::Image(sprite) = paint {
                let (texture, region) = sprite.source();
                let (_, _, sw, sh) = region.parts();
                let (tw, th, _) = texture.rgba();
                if tw > 1024
                    || th > 1024
                    || sw != w
                    || sh != h
                    || source.is_some_and(|s| !std::ptr::eq(s, texture))
                {
                    return Ok(false);
                }
                source = Some(texture);
            }
        }
        if let Some(texture) = source {
            let (w, h, bytes) = texture.rgba();
            self.textures.with_dependent_mut(|creator, textures| {
                if textures.atlas.is_none() {
                    let mut atlas = creator
                        .create_texture_streaming(PixelFormatEnum::RGBA32, 1024, 1024)
                        .map_err(|e| Error::Video(e.to_string()))?;
                    atlas.set_blend_mode(sdl2::render::BlendMode::BLEND);
                    textures.atlas = Some(atlas);
                }
                if let Some(atlas) = &mut textures.atlas {
                    atlas
                        .update(Rect::new(0, 0, w, h), bytes, w as usize * 4)
                        .map_err(|e| Error::Video(e.to_string()))?;
                }
                Ok::<_, Error>(())
            })?;
        }
        self.canvas.set_draw_color(rgb(clear));
        self.canvas.clear();
        self.canvas.set_draw_color(Color::BLACK);
        for (r, paint) in scene.ordered() {
            let (x, y, w, h) = r.parts();
            if w == 0 || h == 0 {
                continue;
            }
            let dest = Rect::new(x, y, w, h);
            match paint {
                Paint::Solid(color) => {
                    self.canvas.set_draw_color(rgb(color));
                    let result = self.canvas.fill_rect(dest);
                    self.canvas.set_draw_color(Color::BLACK);
                    result.map_err(Error::Video)?;
                }
                Paint::Image(sprite) => {
                    let (x, y, w, h) = sprite.source().1.parts();
                    let Some(atlas) = &self.textures.borrow_dependent().atlas else {
                        return Ok(false);
                    };
                    self.canvas
                        .copy(atlas, Rect::new(x, y, w, h), dest)
                        .map_err(Error::Video)?;
                }
            }
        }
        if let Some(bytes) = readback {
            *bytes = self
                .canvas
                .read_pixels(None, PixelFormatEnum::RGB24)
                .map_err(Error::Video)?;
        }
        self.canvas.present();
        Ok(true)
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
        self.textures
            .with_dependent_mut(|_, textures| textures.frame.update(None, rgb, self.frame.pitch()))
            .map_err(|e| Error::Video(e.to_string()))?;
        let dest = Rect::new(view.x, view.y, view.width, view.height);
        self.canvas.fill_rect(None).map_err(Error::Video)?;
        self.canvas
            .copy(&self.textures.borrow_dependent().frame, None, dest)
            .map_err(Error::Video)?;
        self.canvas.present();
        Ok(())
    }
}

#[cfg(feature = "audio")]
impl Window {
    /// Borrows the playback device separately from video presentation.
    pub fn audio(&self) -> &AudioOutput {
        &self.audio
    }
}

/// Best-effort desktop playback, independent of the window's renderer.
#[cfg(feature = "audio")]
pub struct AudioOutput {
    audio: Option<AudioQueue<f32>>,
}
#[cfg(feature = "audio")]
impl AudioOutput {
    fn open(sdl: &sdl2::Sdl) -> Self {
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
        Self { audio }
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
        Scancode::W => Key::W,
        Scancode::L => Key::L,
        Scancode::P => Key::P,
        Scancode::Q => Key::Q,
        _ => return None,
    })
}
