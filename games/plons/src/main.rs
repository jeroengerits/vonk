#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
#[path = "game.rs"]
pub(crate) mod game;
#[path = "render.rs"]
pub(crate) mod render;

use game::{Game, Phase};
use std::collections::HashSet;
use vonk_core::{
    app::App,
    audio::Mixer,
    input::{Button, Key},
    runtime::{Application, Controls, Event, Result},
};

/// Fixed update interval in nanoseconds for the 60 Hz simulation.
pub const STEP: u64 = 16_666_667;

/// Live match state and input history shared across display frames.
pub struct Cup {
    /// Match rules and player state, including the current phase.
    pub game: Game,
    /// Pause, quit and sound settings shared with the runtime.
    pub controls: Controls,
    /// Animation tick that wraps every 36,000 updates.
    pub frame: i32,
    held: HashSet<Button>,
    taps: [bool; 2],
    clock: App,
    epoch: u64,
}

impl Cup {
    /// Prepares a fresh match with no held buttons or pending taps.
    ///
    /// # Errors
    /// Returns the clock error if the fixed update settings are invalid.
    pub fn new() -> Result<Self> {
        Ok(Self {
            game: Game::default(),
            controls: Controls::new(6),
            frame: 0,
            held: HashSet::new(),
            taps: [false; 2],
            clock: App::new(STEP, 8)?,
            epoch: 0,
        })
    }

    fn silence(&mut self) {
        self.controls.mixer.clear();
        self.epoch += 1;
    }

    fn sound(&mut self, samples: u16, from: f32, to: f32) {
        if !self.controls.lifecycle.muted() {
            self.controls.mixer.sweep(samples, from, to, 0.07);
        }
    }

    fn reset_input(&mut self) {
        self.taps = [false; 2];
        for key in [Key::Up, Key::Down] {
            self.held.remove(&Button::Key(key));
        }
        self.clock.reset();
        self.silence();
    }

    fn pause(&mut self, value: bool) {
        self.controls.lifecycle.set_paused(value);
        self.reset_input();
    }

    fn press(&mut self, key: Key) {
        let running = self.game.phase == Phase::Running;
        match key {
            Key::Q => self.controls.lifecycle.request_quit(),
            Key::M => {
                self.controls.toggle_mute();
                self.silence();
            }
            Key::P | Key::Escape if running => self.pause(!self.controls.lifecycle.paused()),
            _ if self.controls.lifecycle.paused() => {}
            Key::Enter if !running => self.start(),
            Key::R if running || matches!(self.game.phase, Phase::Lost(_)) => self.start(),
            Key::Up | Key::Down if running => self.taps[usize::from(key == Key::Down)] = true,
            Key::Space if running => {
                self.game.ring();
                if self.game.phase != Phase::Running {
                    self.frame = 0;
                    self.sound(16000, 880., 874.);
                    self.sound(9600, 1790., 1750.);
                } else {
                    self.sound(1200, 180., 90.);
                }
            }
            _ => {}
        }
    }

    fn start(&mut self) {
        self.reset_input();
        self.game.start();
        self.frame = 0;
        self.sound(4000, 320., 680.);
    }
}

impl Application for Cup {
    fn controls(&self) -> Option<&Controls> {
        Some(&self.controls)
    }
    fn mixer(&mut self) -> Option<&mut Mixer> {
        Some(&mut self.controls.mixer)
    }
    fn audio_context(&self) -> u64 {
        self.epoch
    }
    fn event(&mut self, event: Event) {
        match event {
            Event::Focus(false) => {
                self.held.clear();
                if self.game.phase == Phase::Running {
                    self.pause(true);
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
    fn update(&mut self, ns: u64) -> Result<()> {
        if self.controls.lifecycle.paused() {
            return Ok(());
        }
        for _ in 0..self.clock.advance(ns.min(STEP * 8))? {
            self.frame = (self.frame + 1) % 36000;
            if self.game.phase != Phase::Running {
                continue;
            }
            let [up, down] = [Key::Up, Key::Down].map(|key| self.held.contains(&Button::Key(key)));
            self.game
                .tick(i8::from(down || self.taps[1]) - i8::from(up || self.taps[0]));
            self.taps = [false; 2];
            if matches!(self.game.phase, Phase::Lost(_)) {
                self.frame = 0;
                self.sound(13000, 440., 45.);
            }
        }
        Ok(())
    }
}

pub(crate) fn main() -> Result<()> {
    let mut cup = Cup::new()?;
    let mut screen = render::Screen::new()?;
    let smoke = std::env::args().any(|a| a == "--smoke");
    if smoke {
        cup.event(Event::Button(Button::Key(Key::Enter), true));
        cup.update(STEP)?;
    }
    screen.draw(&cup);
    #[cfg(feature = "desktop")]
    vonk_core::runtime::run(
        &mut vonk_core::window::Window::new("Plons! | Canal Cup", 800, 480)?,
        &mut cup,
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
