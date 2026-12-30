use vonk_runtime::{Application, Controls, Event, Result};

pub struct Game {
    pub controls: Controls,
    pub elapsed: u64,
    pub updates: u8,
    pub focused_at_update: Option<bool>,
    pub focused: bool,
    pub closed: bool,
}

impl Game {
    pub fn new() -> Self {
        Self {
            controls: Controls::new(1),
            elapsed: 0,
            updates: 0,
            focused_at_update: None,
            focused: true,
            closed: false,
        }
    }

    #[cfg(feature = "audio")]
    pub fn sounding() -> Self {
        let mut game = Self::new();
        assert!(game.controls.mixer.play(vonk_audio::Cue::Rise));
        game
    }
}

impl Application for Game {
    fn controls(&self) -> Option<&Controls> {
        Some(&self.controls)
    }

    #[cfg(feature = "audio")]
    fn mixer(&mut self) -> Option<&mut vonk_audio::Mixer> {
        Some(&mut self.controls.mixer)
    }

    fn event(&mut self, event: Event) {
        if let Event::Focus(focused) = event {
            self.focused = focused;
        }
    }

    fn audio_context(&self) -> u64 {
        u64::from(self.focused)
    }

    fn update(&mut self, ns: u64) -> Result<()> {
        self.updates += 1;
        self.focused_at_update = Some(self.focused);
        self.elapsed += ns;
        Ok(())
    }

    fn shutdown(&mut self) {
        self.closed = true;
    }
}

#[cfg(feature = "audio")]
pub fn full_controls() -> Controls {
    let mut controls = Controls::new(12);
    for _ in 0..12 {
        assert!(controls.mixer.play(vonk_audio::Cue::Rise));
    }
    controls
}

#[cfg(feature = "desktop")]
pub struct Counter(pub [u8; 32 * 32 * 3]);

#[cfg(feature = "desktop")]
impl vonk_runtime::View<Game> for Counter {
    fn update(&mut self, game: &Game) -> bool {
        self.0[0] += 1;
        self.0[1] = game.updates;
        true
    }

    fn pixels(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(feature = "gpu")]
pub fn scene() -> (vonk_render::Scene<'static>, vonk_render::Canvas) {
    use vonk_render::{Canvas, Color, Paint, Rect, Scene};
    let mut scene = Scene::default();
    scene.push(0, Rect::new(1, 0, 1, 1), Paint::Solid(Color::rgb(4, 5, 6)));
    (scene, Canvas::new(2, 1).unwrap())
}

#[cfg(feature = "desktop")]
pub struct Image(pub [u8; 32 * 32 * 3]);

#[cfg(feature = "desktop")]
impl Image {
    pub fn blank() -> Self {
        Self([0; 32 * 32 * 3])
    }
}

#[cfg(feature = "desktop")]
impl vonk_runtime::View<Game> for Image {
    fn update(&mut self, game: &Game) -> bool {
        let red = game.elapsed as u8;
        let changed = self.0[0] != red;
        self.0[0] = red;
        changed
    }

    fn pixels(&self) -> &[u8] {
        &self.0
    }
}
