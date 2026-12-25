use crate::session::{Playback, Session, load_best, save_best};
use emberfall::{Command, Game};
use std::path::{Path, PathBuf};
use vonk_core::{
    app::App,
    audio::{Cue, Mixer},
    input::{Button, Input, Key},
    state::State,
    ui::Menu,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const STEP: u64 = 16_666_667;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    Over,
    Replay,
    Quit,
}

impl Screen {
    pub fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Title => &["PLAY", "LOAD SAVE", "QUIT"],
            Self::Paused => &["RESUME", "SAVE", "LOAD SAVE", "REPLAY", "RESTART", "QUIT"],
            Self::Over => &["PLAY AGAIN", "REPLAY", "QUIT"],
            _ => &[],
        }
    }
}

pub struct Host {
    state: State<Screen>,
    menu: Menu,
    input: Input<Key>,
    clock: App,
    mixer: Mixer,
    muted: bool,
    focused: bool,
    rebase: bool,
    live: Session,
    playback: Option<Playback>,
    return_to: Screen,
    directory: PathBuf,
    best: u64,
    best_pending: bool,
    seed: u64,
    message: &'static str,
}

impl Host {
    pub fn new(directory: &Path, seed: u64) -> Result<Self> {
        let mut input = Input::new(32);
        for key in [Key::Left, Key::Right, Key::Down, Key::Up, Key::Space] {
            input.bind(Button::Key(key), key);
        }
        for key in [Key::Left, Key::Right, Key::Down] {
            let _ = input.set_repeat(key, if key == Key::Down { 2 } else { 10 }, 2);
        }
        let best_file = directory.join("best.bin");
        let (best, message) = match load_best(&best_file) {
            Ok(score) => (score, ""),
            Err(_) if !best_file.exists() => (0, ""),
            Err(_) => (0, "CANNOT READ BEST SCORE"),
        };
        Ok(Self {
            state: State::new(Screen::Title),
            menu: Menu::new(Screen::Title.choices().len()),
            input,
            clock: App::new(STEP, 8)?,
            mixer: Mixer::new(8),
            muted: false,
            focused: true,
            rebase: true,
            live: Session::new(seed)?,
            playback: None,
            return_to: Screen::Title,
            directory: directory.to_owned(),
            best,
            best_pending: false,
            seed,
            message,
        })
    }

    pub fn game(&self) -> &Game {
        self.playback
            .as_ref()
            .map_or_else(|| self.live.game(), Playback::game)
    }

    pub fn screen(&self) -> Screen {
        *self.state.current()
    }
    pub fn best(&self) -> u64 {
        self.best.max(self.live.game().score())
    }
    pub fn selected(&self) -> Option<usize> {
        self.menu.selected()
    }
    pub fn muted(&self) -> bool {
        self.muted
    }
    pub fn message(&self) -> &str {
        if self.message.is_empty() && self.best_pending {
            "BEST SCORE NOT SAVED"
        } else {
            self.message
        }
    }

    fn enter(&mut self, next: Screen) {
        if !self
            .state
            .transition(next, |from, to| *from != Screen::Quit && from != to)
        {
            return;
        }
        self.menu = Menu::new(next.choices().len());
        self.reset_controls();
        self.message = "";
    }

    fn reset_controls(&mut self) {
        self.clock.reset();
        self.input.clear();
        self.mixer.clear();
        self.rebase = true;
    }

    pub fn focus(&mut self, focused: bool) {
        self.focused = focused;
        self.reset_controls();
        if !focused {
            if self.screen() == Screen::Replay {
                self.stop_replay();
            }
            if self.screen() == Screen::Playing {
                self.enter(Screen::Paused);
            }
        }
    }

    pub fn button(&mut self, button: Button, down: bool) {
        if !down {
            self.input.release(button);
            return;
        }
        if !self.focused || self.screen() == Screen::Quit {
            return;
        }
        let Button::Key(key) = button else { return };
        match key {
            Key::Q => self.enter(Screen::Quit),
            Key::M => {
                self.muted = !self.muted;
                self.mixer.clear();
            }
            Key::Escape | Key::P if self.screen() == Screen::Replay => self.stop_replay(),
            _ if self.screen() == Screen::Replay => {}
            Key::Escape if self.screen() == Screen::Playing => self.enter(Screen::Paused),
            Key::Escape if self.screen() == Screen::Paused => self.enter(Screen::Playing),
            Key::L => self.load(),
            Key::S if matches!(self.screen(), Screen::Playing | Screen::Paused) => self.save(),
            Key::R if matches!(self.screen(), Screen::Paused | Screen::Over) => self.restart(),
            Key::P if self.screen() != Screen::Title => self.replay(),
            _ if self.screen() == Screen::Playing => {
                let _ = self.input.press(button);
            }
            Key::Up => {
                self.menu.previous_item();
            }
            Key::Down => {
                self.menu.next_item();
            }
            Key::Enter => self.activate(),
            _ => {}
        }
    }

    fn activate(&mut self) {
        match (self.screen(), self.selected()) {
            (Screen::Title | Screen::Paused, Some(0)) => self.enter(Screen::Playing),
            (Screen::Paused, Some(1)) => self.save(),
            (Screen::Title, Some(1)) | (Screen::Paused, Some(2)) => self.load(),
            (Screen::Over, Some(1)) | (Screen::Paused, Some(3)) => self.replay(),
            (Screen::Over, Some(0)) | (Screen::Paused, Some(4)) => self.restart(),
            (_, Some(_)) => self.enter(Screen::Quit),
            _ => {}
        }
    }

    fn restart(&mut self) {
        self.record_best();
        self.seed = self.seed.wrapping_add(1);
        match Session::new(self.seed) {
            Ok(fresh) => {
                self.live = fresh;
                self.enter(Screen::Playing);
            }
            Err(_) => self.message = "CANNOT START NEW GAME",
        }
    }

    pub fn export(&self, path: &Path) -> Result<()> {
        self.live.save(path)?;
        Ok(())
    }

    fn save(&mut self) {
        self.message = if self.export(&self.directory.join("run.vonkreplay")).is_ok() {
            "GAME SAVED"
        } else {
            "SAVE FAILED"
        };
    }

    fn load(&mut self) {
        match Session::load(&self.directory.join("run.vonkreplay")) {
            Ok(loaded) => {
                self.record_best();
                self.live = loaded;
                self.enter(if self.live.game().is_over() {
                    Screen::Over
                } else {
                    Screen::Playing
                });
                self.reset_controls();
                self.message = "GAME LOADED";
            }
            Err(_) => self.message = "LOAD FAILED  CHECK SAVE",
        }
    }

    fn replay(&mut self) {
        match self.live.replay() {
            Ok(playback) => {
                self.return_to = self.screen();
                self.playback = Some(playback);
                self.enter(Screen::Replay);
            }
            Err(_) => self.message = "REPLAY UNAVAILABLE",
        }
    }

    fn stop_replay(&mut self) {
        self.playback = None;
        self.enter(self.return_to);
    }

    pub fn record_best(&mut self) {
        let score = self.best();
        if score > self.best || self.best_pending {
            self.best = score;
            self.best_pending = save_best(&self.directory.join("best.bin"), score).is_err();
        }
    }

    pub fn frame(&mut self, delta: u64) -> Result<()> {
        if std::mem::take(&mut self.rebase)
            || !matches!(self.screen(), Screen::Playing | Screen::Replay)
        {
            return Ok(());
        }
        for _ in 0..self.clock.advance(delta)? {
            if let Some(playback) = &mut self.playback {
                if !playback.step() {
                    self.stop_replay();
                    break;
                }
                continue;
            }
            let commands: Vec<_> = self
                .input
                .tick()
                .into_iter()
                .filter_map(|key| match key {
                    Key::Left => Some(Command::Left),
                    Key::Right => Some(Command::Right),
                    Key::Up => Some(Command::Rotate),
                    Key::Down => Some(Command::SoftDrop),
                    Key::Space => Some(Command::Drop),
                    _ => None,
                })
                .collect();
            let outcome = self.live.tick(&commands)?;
            let cue = if outcome.game_over {
                self.enter(Screen::Over);
                self.record_best();
                Some(Cue::GameOver)
            } else if outcome.cleared > 0 {
                Some(Cue::Clear)
            } else if outcome.locked {
                Some(Cue::Lock)
            } else {
                None
            };
            if !self.muted
                && let Some(cue) = cue
            {
                self.mixer.play(cue);
            }
            if outcome.game_over {
                break;
            }
        }
        Ok(())
    }

    pub fn mix(&mut self, samples: &mut [f32]) {
        self.mixer.render(samples);
    }
}
