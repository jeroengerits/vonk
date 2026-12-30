#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
#[path = "game.rs"]
pub(crate) mod game;
#[path = "render.rs"]
pub(crate) mod render;

use game::{Action, Phase, Shop};
use vonk_core::{
    app::App,
    audio::Mixer,
    input::{Button, Key},
    runtime::{Application, Controls, Event, Result},
};

const STEP: u64 = 16_666_667;

pub(crate) struct Workshop {
    pub shop: Shop,
    pub controls: Controls,
    pub tick: u32,
    pub best: i32,
    clock: App,
    epoch: u64,
}

impl Workshop {
    pub fn new() -> Result<Self> {
        Ok(Self {
            shop: Shop::new(),
            controls: Controls::new(6),
            tick: 0,
            best: 0,
            clock: App::new(STEP, 8)?,
            epoch: 0,
        })
    }

    fn silence(&mut self) {
        self.controls.mixer.clear();
        self.epoch += 1;
    }

    fn pause(&mut self, paused: bool) {
        self.controls.lifecycle.set_paused(paused);
        self.clock.reset();
        self.silence();
    }

    fn play(&mut self, samples: u16, from: f32, to: f32) {
        if !self.controls.lifecycle.muted() {
            self.controls.mixer.sweep(samples, from, to, 0.06);
        }
    }

    fn command(&mut self, action: Action) {
        let before = self.shop.phase;
        let running = self.shop.running();
        self.shop.act(action);
        if self.shop.phase != before {
            self.tick = 0;
            self.silence();
            match self.shop.phase {
                Phase::Lost | Phase::Won => self.best = self.best.max(self.shop.cash),
                Phase::Receipt if self.shop.paid == 0 => self.play(6400, 260., 70.),
                Phase::Receipt => self.play(6400, 450., 990.),
                _ => self.play(1200, 380., 510.),
            }
        } else if !running && self.shop.running() {
            self.play(3600, 300., 750.);
        }
    }
}

impl Application for Workshop {
    fn event(&mut self, event: Event) {
        if event == Event::Focus(false) {
            self.pause(true);
            return;
        }
        let Event::Button(Button::Key(key), true) = event else {
            return;
        };
        match key {
            Key::Q => self.controls.lifecycle.request_quit(),
            Key::P | Key::Escape => self.pause(!self.controls.lifecycle.paused()),
            Key::M => {
                self.controls.toggle_mute();
                self.silence();
            }
            Key::R => {
                self.shop = Shop::new();
                self.tick = 0;
                self.pause(false);
            }
            _ if self.controls.lifecycle.paused() => {}
            Key::Enter => self.command(Action::Enter),
            Key::Left => self.command(Action::Left),
            Key::Right => self.command(Action::Right),
            Key::Space => self.command(Action::Inspect),
            Key::W => self.command(Action::Tool),
            Key::S => self.command(Action::Repair),
            Key::Up => self.command(Action::Faster),
            Key::Down => self.command(Action::Slower),
            Key::L => self.command(Action::Return),
        }
    }
    fn controls(&self) -> Option<&Controls> {
        Some(&self.controls)
    }
    fn mixer(&mut self) -> Option<&mut Mixer> {
        Some(&mut self.controls.mixer)
    }
    fn audio_context(&self) -> u64 {
        self.epoch
    }
    fn update(&mut self, ns: u64) -> Result<()> {
        if !self.controls.lifecycle.paused() && self.shop.running() {
            for _ in 0..self.clock.advance(ns)? {
                self.tick = (self.tick + 1) % 3600;
                if self.shop.phase == Phase::Bench && self.tick.is_multiple_of(15) {
                    let pitch = if self.tick.is_multiple_of(30) {
                        1100.
                    } else {
                        850.
                    };
                    self.play(420, pitch, 240.);
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn main() -> Result<()> {
    let smoke = std::env::args().any(|arg| arg == "--smoke");
    let mut workshop = Workshop::new()?;
    let mut screen = render::Screen::new()?;
    if smoke {
        for key in [
            Key::Enter,
            Key::Enter,
            Key::Space,
            Key::S,
            Key::Down,
            Key::Enter,
        ] {
            workshop.event(Event::Button(Button::Key(key), true));
            workshop.update(STEP)?;
            screen.draw(&workshop);
        }
        if workshop.shop.cash != 58 || workshop.shop.phase != Phase::Receipt {
            return Err("first repair failed".into());
        }
        println!("Second Hand: first watch delivered, $58 in till");
    }
    screen.draw(&workshop);
    #[cfg(feature = "desktop")]
    vonk_core::runtime::run(
        &mut vonk_core::window::Window::new("Second Hand", 1000, 640)?,
        &mut workshop,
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
