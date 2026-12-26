mod flight;
mod screen;

use flight::{Effect, Flight};
use std::{collections::BTreeSet, path::PathBuf, time::Duration};
use vonk_core::{
    audio::Mixer,
    input::{Button, Key},
    runtime::{self, Application, Controls, Event, Result, View},
    score, storage,
    time::FixedStep,
    window::Window,
};

const STEP: u64 = 16_666_667;
const TAG: [u8; 4] = *b"NEON";
const SHIPS: [(&str, u64); 3] = [("DART", 0), ("MANTA", 600), ("VIPER", 1800)];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Hangar,
    Flying,
    Paused,
    Wreck,
}

struct Game {
    phase: Phase,
    flight: Flight,
    controls: Controls,
    held: BTreeSet<Button>,
    taps: [bool; 2],
    clock: FixedStep,
    best: u64,
    path: Option<PathBuf>,
    ship: usize,
    intro: u32,
}

impl Game {
    fn new(path: Option<PathBuf>) -> Result<Self> {
        let best = path
            .as_ref()
            .and_then(|p| {
                score::load(p, TAG).unwrap_or_else(|e| {
                    eprintln!("Cannot load best score: {e}");
                    None
                })
            })
            .unwrap_or_default();
        Ok(Self {
            phase: Phase::Hangar,
            flight: Flight::default(),
            controls: Controls::new(8),
            held: BTreeSet::new(),
            taps: [false; 2],
            clock: FixedStep::new(STEP, 8)?,
            best,
            path,
            ship: 0,
            intro: 0,
        })
    }

    fn sound(&mut self, effect: Effect) {
        if self.controls.lifecycle.muted() {
            return;
        }
        let (length, start, end, noise) = match effect {
            Effect::Crystal => (6000, 700., 1650., 0.),
            Effect::Clear => (3000, 350., 540., 0.),
            Effect::Boost => (16000, 90., 1200., 0.08),
            Effect::Hit => (8500, 210., 45., 0.3),
            Effect::Crash => (28000, 320., 32., 0.4),
        };
        self.controls.mixer.sweep(length, start, end, noise);
    }

    fn save(&mut self) {
        if self.flight.score > self.best {
            self.best = self.flight.score;
            if let Some(path) = &self.path
                && let Err(e) = score::record(path, TAG, score::Order::Highest, self.best)
            {
                eprintln!("Cannot save best score: {e}");
            }
        }
    }

    fn transition(&mut self, phase: Phase) {
        self.phase = phase;
        self.taps = [false; 2];
        self.controls.mixer.clear();
        if phase == Phase::Hangar || phase == Phase::Wreck {
            self.save();
        }
        if phase == Phase::Hangar {
            self.flight = Flight::default();
        }
    }

    fn press(&mut self, key: Key) {
        use Key::*;
        use Phase::*;
        match (self.phase, key) {
            (_, Q) | (Hangar, Escape) => self.controls.lifecycle.request_quit(),
            (_, M) => self.controls.toggle_mute(),
            (_, Escape) => self.transition(Hangar),
            (Hangar, Left | Right) => {
                let count = SHIPS.iter().filter(|(_, cost)| self.best >= *cost).count();
                self.ship = (self.ship + if key == Right { 1 } else { count - 1 }) % count;
            }
            (Hangar | Wreck, Enter) | (Wreck, R) => {
                self.flight = Flight::default();
                self.transition(Flying);
                self.sound(Effect::Clear);
            }
            (Flying, P) => self.transition(Paused),
            (Paused, P | Enter) => self.transition(Flying),
            (Flying, Left | Right) => self.taps[usize::from(key == Right)] = true,
            (Flying, Space) => {
                if let Some(effect) = self.flight.ignite() {
                    self.sound(effect);
                }
            }
            _ => {}
        }
    }
}

impl Application for Game {
    fn event(&mut self, event: Event) {
        match event {
            Event::Focus(false) => {
                self.held.clear();
                if self.phase == Phase::Flying {
                    self.transition(Phase::Paused);
                }
            }
            Event::Button(button, false) => {
                self.held.remove(&button);
            }
            Event::Button(button @ Button::Key(key), true) if self.held.insert(button) => {
                self.press(key)
            }
            _ => {}
        }
    }
    fn controls(&self) -> Option<&Controls> {
        Some(&self.controls)
    }
    fn mixer(&mut self) -> Option<&mut Mixer> {
        Some(&mut self.controls.mixer)
    }
    fn shutdown(&mut self) {
        self.save();
    }
    fn update(&mut self, ns: u64) -> Result<()> {
        for _ in 0..self.clock.advance(ns.min(STEP * 8))? {
            if self.phase == Phase::Hangar {
                self.intro = self.intro.wrapping_add(1);
            }
            if self.phase != Phase::Flying {
                continue;
            }
            let [left, right] =
                [Key::Left, Key::Right].map(|key| self.held.contains(&Button::Key(key)));
            let turn = i8::from(right || self.taps[1]) - i8::from(left || self.taps[0]);
            self.taps = [false; 2];
            if let Some(effect) = self.flight.tick(turn) {
                if effect == Effect::Crash {
                    self.transition(Phase::Wreck);
                }
                self.sound(effect);
            }
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let verify = std::env::args().any(|arg| arg == "--verify");
    let path = if verify {
        None
    } else {
        Some(storage::directory("NEON_DESCENT_HOME", ".vonk/neon-descent")?.join("best.nd"))
    };
    let mut game = Game::new(path)?;
    let mut screen = screen::Screen::new()?;
    let mut window = Window::new("Neon Descent", 640, 400)?;
    if verify {
        for tick in 0..1200 {
            let events = (tick == 1).then_some(Event::Button(Button::Key(Key::Enter), true));
            runtime::advance(&mut game, events, STEP)?;
            if tick % 60 == 0 || game.phase == Phase::Wreck {
                screen.update(&game);
                window.present(screen.pixels())?;
            }
            if game.phase == Phase::Wreck {
                println!(
                    "Completed run: {} gates, {} points",
                    game.flight.gates, game.best
                );
                return Ok(());
            }
        }
        return Err("Idle run did not end".into());
    }
    runtime::run(
        &mut window,
        &mut game,
        &mut screen,
        Duration::from_nanos(STEP),
        None,
    )?;
    game.save();
    Ok(())
}
