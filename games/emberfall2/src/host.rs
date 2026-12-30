use crate::session::{Rules, Session, load_best, save_best};
type Playback = vonk_core::session::Playback<Rules>;
use emberfall2::{Command, Game};
use std::path::{Path, PathBuf};
use vonk_core::{
    animation::{Mode, frame},
    app::App,
    audio::{Mixer, SAMPLE_RATE, Tone},
    input::{Button, Input, Key},
    state::State,
    ui::Menu,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const STEP: u64 = 16_666_667;
pub const MENU_X: i32 = 210;
pub const MENU_WIDTH: u32 = 220;
pub const MENU_STRIDE: i32 = 38;
pub const MENU_HEIGHT: u32 = 32;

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
    pub fn load_index(self) -> Option<usize> {
        match self {
            Self::Title => Some(1),
            Self::Paused => Some(2),
            _ => None,
        }
    }

    fn menu(self, has_save: bool) -> Menu {
        let mut menu = Menu::new(self.choices().len());
        if let Some(index) = self.load_index() {
            menu.set_enabled(index, has_save);
        }
        menu
    }

    pub fn menu_top(self) -> i32 {
        match self {
            Self::Paused => 148,
            Self::Over => 222,
            _ => 258,
        }
    }

    pub fn bounds(self) -> [(std::ops::Range<i32>, std::ops::Range<i32>); 6] {
        vonk_core::ui::vertical(
            MENU_X,
            self.menu_top(),
            MENU_WIDTH,
            MENU_HEIGHT,
            MENU_STRIDE,
        )
    }

    pub fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Title => &["PLAY", "LOAD SAVE", "QUIT"],
            Self::Paused => &["RESUME", "SAVE", "LOAD SAVE", "REPLAY", "RESTART", "QUIT"],
            Self::Over => &["PLAY AGAIN", "REPLAY", "QUIT"],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Impact {
    pub points: u64,
    pub rows: u32,
    pub level_up: bool,
    pub age: u8,
}

pub struct Host {
    #[cfg(feature = "debug-tools")]
    pub tools: vonk_core::debug::Controls,
    #[cfg(feature = "debug-tools")]
    pub sample: vonk_core::debug::Sample,
    state: State<Screen>,
    menu: Menu,
    input: Input<Command>,
    hovered: Option<usize>,
    title_time: u64,
    impact: Option<Impact>,
    chime: Option<Tone>,
    message_time: u64,
    has_save: bool,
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
    /// Opens the title screen with a seeded session and local save information.
    ///
    /// A missing best score starts at zero. An unreadable score also shows a warning.
    ///
    /// # Errors
    /// Fails if the fixed-step clock or the initial game session cannot be created.
    pub fn new(directory: &Path, seed: u64) -> Result<Self> {
        let mut input = Input::new(32);
        for (key, command) in [
            (Key::Left, Command::Left),
            (Key::Right, Command::Right),
            (Key::Down, Command::SoftDrop),
            (Key::Up, Command::Rotate),
            (Key::Space, Command::Drop),
            (Key::W, Command::Frost),
            (Key::Enter, Command::Vent),
        ] {
            input.bind(Button::Key(key), command);
        }
        for command in [Command::Left, Command::Right, Command::SoftDrop] {
            input.set_repeat(
                command,
                if command == Command::SoftDrop { 2 } else { 10 },
                2,
            );
        }
        let mut mixer = Mixer::new(8);
        mixer.set_volume(0.7);
        let best_file = directory.join("best.bin");
        let (best, message) = match load_best(&best_file) {
            Ok(score) => (score, ""),
            Err(_) if !best_file.exists() => (0, ""),
            Err(_) => (0, "CANNOT READ BEST SCORE"),
        };
        let has_save = directory.join("run.vonkreplay").is_file();
        Ok(Self {
            state: State::new(Screen::Title),
            menu: Screen::Title.menu(has_save),
            input,
            clock: App::new(STEP, 8)?,
            #[cfg(feature = "debug-tools")]
            tools: Default::default(),
            #[cfg(feature = "debug-tools")]
            sample: Default::default(),
            mixer,
            hovered: None,
            title_time: 0,
            chime: None,
            impact: None,
            message_time: 0,
            has_save,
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
    pub fn title_phase(&self) -> i32 {
        frame(self.title_time, 100_000_000, 240, Mode::Repeat) as i32
    }

    pub fn impact(&self) -> Option<Impact> {
        self.impact
    }

    pub fn replay_progress(&self) -> Option<usize> {
        let (tick, total) = self.playback.as_ref()?.progress();
        Some(100 * tick / total.max(1))
    }

    pub fn has_save(&self) -> bool {
        self.has_save
    }

    pub fn message(&self) -> &'static str {
        if self.message.is_empty() && self.best_pending {
            "BEST SCORE NOT SAVED"
        } else {
            self.message
        }
    }

    fn chime(&mut self, hz: f32, ms: u32) {
        if !self.muted && self.screen() != Screen::Replay {
            self.chime = Tone::new(hz, SAMPLE_RATE * ms / 1000);
        }
    }

    fn enter(&mut self, next: Screen) {
        if !self
            .state
            .transition(next, |from, to| *from != Screen::Quit && from != to)
        {
            return;
        }
        self.menu = next.menu(self.has_save);
        self.impact = None;
        self.reset_controls();
        self.message = "";
        self.message_time = 0;
    }

    fn reset_controls(&mut self) {
        #[cfg(feature = "debug-tools")]
        {
            let overlay = self.tools.overlay;
            self.tools = Default::default();
            self.tools.overlay = overlay;
        }
        self.clock.reset();
        self.input.clear();
        self.mixer.clear();
        self.chime = None;
        self.hovered = None;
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

    pub fn pointer(&mut self, x: i32, y: i32) {
        let screen = self.screen();
        let previous = self.selected();
        self.hovered = None;
        if !self.focused {
            return;
        }
        if let Some(index) = self.menu.hit_test(x, y, &screen.bounds())
            && self.menu.select(index)
        {
            self.hovered = Some(index);
            if self.selected() != previous {
                self.chime(720., 42);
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
        #[cfg(feature = "debug-tools")]
        {
            use vonk_core::debug::Action;
            match button {
                Button::Mouse(2) => return self.tools.apply(Action::Overlay),
                Button::Mouse(3) if self.tools.paused() => return self.tools.apply(Action::Resume),
                Button::Mouse(3) if matches!(self.screen(), Screen::Playing | Screen::Replay) => {
                    self.clock.reset();
                    self.input.clear();
                    self.mixer.clear();
                    self.chime = None;
                    self.tools.apply(Action::Pause);
                    return;
                }
                Button::Mouse(1) if self.tools.paused() => return self.tools.apply(Action::Step),
                Button::Key(Key::Q) => {}
                _ if self.tools.paused() => return,
                _ => {}
            }
        }
        let key = match button {
            Button::Mouse(1) if self.hovered.is_some() && self.hovered == self.selected() => {
                Key::Enter
            }
            Button::Key(key) => key,
            _ => return,
        };
        self.hovered = None;
        match key {
            Key::Q => self.enter(Screen::Quit),
            Key::M => {
                self.muted = !self.muted;
                self.mixer.clear();
                self.chime = None;
                self.chime(880., 90);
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
                self.chime(720., 42);
            }
            Key::Down => {
                self.menu.next_item();
                self.chime(620., 42);
            }
            Key::Enter => self.activate(),
            _ => {}
        }
    }

    fn activate(&mut self) {
        match (self.screen(), self.selected()) {
            (Screen::Title | Screen::Paused, Some(0)) => {
                self.enter(Screen::Playing);
                self.chime(880., 115);
            }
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

    /// Writes the live session's replay to `path`, even during playback.
    ///
    /// # Errors
    /// Propagates failures to encode or write the session.
    pub fn export(&self, path: &Path) -> Result<()> {
        self.live.save(path)?;
        Ok(())
    }

    fn save(&mut self) {
        self.message_time = 0;
        self.message = if self.export(&self.directory.join("run.vonkreplay")).is_ok() {
            self.has_save = true;
            if let Some(index) = self.screen().load_index() {
                self.menu.set_enabled(index, true);
            }
            self.chime(1060., 120);
            "GAME SAVED"
        } else {
            "SAVE FAILED"
        };
    }

    fn load(&mut self) {
        self.message_time = 0;
        self.has_save = self.directory.join("run.vonkreplay").is_file();
        if let Some(index) = self.screen().load_index() {
            self.menu.set_enabled(index, self.has_save);
        }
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
                self.impact = None;
                self.message = "GAME LOADED";
            }
            Err(_) if !self.has_save => self.message = "NO SAVE TO LOAD",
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

    /// Advances the host by one frame, processing any fixed updates that are due.
    ///
    /// # Errors
    /// Propagates failures from the simulation clock or a live game tick.
    pub fn frame(&mut self, delta: u64) -> Result<()> {
        #[cfg(feature = "debug-tools")]
        let start = std::time::Instant::now();
        let result = self.advance(delta);
        #[cfg(feature = "debug-tools")]
        {
            self.sample.interval = delta;
            self.sample.update = start.elapsed().as_nanos() as u64;
        }
        result
    }

    fn advance(&mut self, delta: u64) -> Result<()> {
        #[cfg(feature = "debug-tools")]
        {
            self.sample.ticks = 0;
        }
        if self.focused && self.screen() == Screen::Title {
            self.title_time = self.title_time.wrapping_add(delta);
        }
        if !self.message.is_empty() {
            self.message_time = self.message_time.saturating_add(delta);
            if self.message_time >= 3_000_000_000 {
                self.message = "";
                self.message_time = 0;
            }
        }
        let rebase = std::mem::take(&mut self.rebase);
        if !matches!(self.screen(), Screen::Playing | Screen::Replay) {
            return Ok(());
        }
        let elapsed = if rebase { 0 } else { delta };
        #[cfg(feature = "debug-tools")]
        let steps = match self.tools.advance(elapsed) {
            vonk_core::debug::Advance::Elapsed(dt) => self.clock.advance(dt)?,
            vonk_core::debug::Advance::Steps(n) => n,
        };
        #[cfg(not(feature = "debug-tools"))]
        let steps = self.clock.advance(elapsed)?;
        for _ in 0..steps {
            if let Some(playback) = &mut self.playback {
                if !playback.step() {
                    self.stop_replay();
                    break;
                }
            } else {
                self.live_tick()?;
            }
            #[cfg(feature = "debug-tools")]
            {
                self.sample.ticks += 1;
            }
            if self.screen() == Screen::Over {
                break;
            }
        }
        Ok(())
    }

    fn live_tick(&mut self) -> Result<()> {
        if let Some(impact) = &mut self.impact {
            impact.age += 1;
            if impact.age >= 54 {
                self.impact = None;
            }
        }
        let commands = self.input.tick();
        let charge = self.game().charge();
        let score = self.game().score();
        let level = self.game().level();
        let before = self.game().active_cells();
        let outcome = self.live.tick(&commands)?;
        if outcome.locked {
            let level_up = self.game().level() > level;
            self.impact = Some(Impact {
                points: self.game().score() - score,
                rows: outcome.cleared,
                level_up,
                age: 0,
            });
            if level_up {
                self.chime(1320., 450);
            } else if outcome.cleared > 0 {
                self.chime(784., 320);
            } else if commands.contains(&Command::Drop) {
                self.chime(108., 130);
            }
        } else if self.game().charge() < charge {
            self.chime(if self.game().frost() > 0 { 1090. } else { 190. }, 260);
        } else if !commands.is_empty() && !before.eq(self.game().active_cells()) {
            if commands.contains(&Command::Rotate) {
                self.chime(540., 70);
            } else if commands
                .iter()
                .any(|c| matches!(c, Command::Left | Command::Right))
            {
                self.chime(310., 26);
            }
        }
        let cue = if outcome.game_over {
            self.enter(Screen::Over);
            self.record_best();
            if self.game().won() {
                Some((22000, 330., 1440., 0.03))
            } else {
                Some((14_400, 165., 32., 0.22))
            }
        } else if outcome.cleared > 0 {
            Some((6_720, 340., 2_100., 0.08))
        } else if outcome.locked {
            Some((2_880, 230., 55., 0.38))
        } else {
            None
        };
        if !self.muted
            && let Some((length, start, end, noise)) = cue
        {
            self.mixer.sweep(length, start, end, noise);
        }
        Ok(())
    }

    pub fn mix(&mut self, samples: &mut [f32]) {
        self.mixer.render(samples);
        if let Some(chime) = &mut self.chime
            && !chime.mix(samples)
        {
            self.chime = None;
        }
    }
}
