#![forbid(unsafe_code)]
#![doc=include_str!("../README.md")]
#[path = "game.rs"]
pub(crate) mod game;
#[path = "render.rs"]
pub(crate) mod render;

use game::{BUY, Cue, DOWN, LEFT, Phase, RIGHT, Rules, START, UP};
use std::path::PathBuf;
use vonk_core::{
    app::App,
    audio::Mixer,
    input::{Button, Key},
    runtime::{Application, Event, Result},
    score,
    session::Session,
};

const TITLE: &str = "Abyss";
const STEP: u64 = 16_666_667;
const TAG: [u8; 4] = *b"ABYS";
pub(crate) struct Pilot {
    pub(crate) run: Session<Rules>,
    seed: u64,
    clock: App,
    held: u8,
    taps: u8,
    pending: Vec<u8>,
    pub(crate) controls: vonk_core::runtime::Controls,
    best: u64,
    record: Option<PathBuf>,
    audio_epoch: u64,
}

impl Pilot {
    pub(crate) fn new(seed: u64, record: Option<PathBuf>) -> Result<Self> {
        let best = match &record {
            Some(path) => score::load(path, TAG)?.unwrap_or_default(),
            None => 0,
        };
        Ok(Self {
            run: Session::new(seed)?,
            seed,
            clock: App::new(STEP, 8)?,
            held: 0,
            taps: 0,
            pending: Vec::new(),
            controls: vonk_core::runtime::Controls::new(6),
            best,
            record,
            audio_epoch: 0,
        })
    }
    fn clear(&mut self) {
        self.held = 0;
        self.taps = 0;
        self.pending.clear();
        self.clock.reset();
        self.controls.mixer.clear();
        self.audio_epoch += 1;
    }
    pub(crate) fn step(&mut self, action: u8) -> Result<()> {
        let cue = if action == 0 {
            self.run.tick(&[])?
        } else {
            self.run.tick(&[action])?
        };
        if matches!(cue, Cue::Return | Cue::Victory) {
            let value = u64::try_from(self.run.game().earned)?;
            if value > self.best {
                self.best = value;
                if let Some(path) = &self.record
                    && let Err(e) = score::record(path, TAG, score::Order::Highest, value)
                {
                    eprintln!("Could not save record: {e}");
                }
            }
        }
        if matches!(cue, Cue::Loss | Cue::Return | Cue::Victory | Cue::Launch) {
            self.clear();
        }
        if self.controls.lifecycle.muted() {
            return Ok(());
        }
        let (from, to, noise) = match cue {
            Cue::Quiet => return Ok(()),
            Cue::Launch => (230., 70., 0.2),
            Cue::Collect => (650., 1300., 0.01),
            Cue::Hit => (145., 38., 0.6),
            Cue::Alarm => (475., 390., 0.),
            Cue::Return => (310., 570., 0.),
            Cue::Upgrade => (510., 870., 0.),
            Cue::Denied => (180., 120., 0.),
            Cue::Loss => (290., 42., 0.3),
            Cue::Victory => (320., 1480., 0.04),
        };
        self.controls.mixer.sweep(7200, from, to, noise);
        Ok(())
    }
}

impl Application for Pilot {
    fn event(&mut self, event: Event) {
        let phase = self.run.game().phase;
        if event == Event::Focus(false) {
            self.controls.lifecycle.set_paused(phase == Phase::Diving);
            self.clear();
            return;
        }
        let Event::Button(Button::Key(k), down) = event else {
            return;
        };
        let bit = match k {
            Key::Left => LEFT,
            Key::Right => RIGHT,
            Key::Up => UP,
            Key::Down => DOWN,
            _ => 0,
        };
        if !down {
            self.held &= !bit;
            return;
        }
        match k {
            Key::Q => self.controls.lifecycle.request_quit(),
            Key::R => self.controls.lifecycle.request_restart(),
            Key::M => {
                self.controls.toggle_mute();
                self.audio_epoch += 1;
            }
            Key::Escape | Key::P if phase == Phase::Diving => {
                self.controls
                    .lifecycle
                    .set_paused(!self.controls.lifecycle.paused());
                self.clear();
            }
            _ if self.controls.lifecycle.paused() || phase == Phase::Won => {}
            _ if phase == Phase::Diving => {
                self.taps |= bit;
                self.held |= bit;
            }
            Key::Enter => self.pending.push(START),
            Key::Space if phase == Phase::Dock => self.pending.push(BUY),
            Key::Left | Key::Right if phase == Phase::Dock => self.pending.push(bit),
            _ => {}
        }
    }
    fn controls(&self) -> Option<&vonk_core::runtime::Controls> {
        Some(&self.controls)
    }
    fn mixer(&mut self) -> Option<&mut Mixer> {
        Some(&mut self.controls.mixer)
    }
    fn audio_context(&self) -> u64 {
        self.audio_epoch
    }
    fn update(&mut self, ns: u64) -> Result<()> {
        if self.controls.lifecycle.take_restart() {
            self.run = Session::new(self.seed)?;
            self.clear();
        }
        if self.controls.lifecycle.paused() {
            return Ok(());
        }
        if !self.pending.is_empty() {
            for action in std::mem::take(&mut self.pending) {
                self.step(action)?;
                if action == START {
                    break;
                }
            }
            return Ok(());
        }
        if self.run.game().phase == Phase::Diving {
            for _ in 0..self.clock.advance(ns)? {
                let action = self.held | std::mem::take(&mut self.taps);
                self.step(action)?;
                if self.run.game().phase != Phase::Diving {
                    break;
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut smoke = false;
    let mut seed = 42;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--smoke" => smoke = true,
            "--seed" => seed = args.next().ok_or("missing seed")?.parse()?,
            _ => {
                return Err(concat!(
                    "usage: ",
                    env!("CARGO_PKG_NAME"),
                    " [--smoke] [--seed NUMBER]"
                )
                .into());
            }
        }
    }
    let path = if smoke {
        None
    } else {
        Some(
            vonk_core::storage::directory(
                &concat!(env!("CARGO_PKG_NAME"), "_HOME").to_ascii_uppercase(),
                concat!(".", env!("CARGO_PKG_NAME")),
            )?
            .join("best"),
        )
    };
    let mut pilot = Pilot::new(seed, path)?;
    let mut screen = render::Screen::new()?;
    if smoke {
        pilot.event(Event::Button(Button::Key(Key::Enter), true));
        pilot.update(STEP)?;
        pilot.event(Event::Button(Button::Key(Key::Down), true));
        for _ in 0..100 {
            pilot.update(STEP)?;
        }
        if pilot.run.game().cargo != 1 {
            return Err("first salvage missed".into());
        }
        println!("{TITLE}: dive {} collected salvage", pilot.run.game().dives);
    }
    screen.draw(&pilot);
    #[cfg(feature = "desktop")]
    vonk_core::runtime::run(
        &mut vonk_core::window::Window::new(TITLE, 640, 420)?,
        &mut pilot,
        &mut screen,
        std::time::Duration::from_nanos(STEP),
        smoke.then_some(3),
    )?;
    #[cfg(not(feature = "desktop"))]
    if !smoke {
        return Err("enable desktop or pass --smoke".into());
    }
    Ok(())
}
