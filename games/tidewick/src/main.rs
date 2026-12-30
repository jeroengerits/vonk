//! Grow a riverside settlement into a city of 240 residents.

#[path = "game.rs"]
pub(crate) mod game;
#[path = "render.rs"]
pub(crate) mod render;

use game::{City, H, Outcome, TOOLS, Tile, W};
use vonk_core::{
    input::{Button, Key},
    runtime::{Application, Controls, Event, Result},
};

const MONTH: u64 = 6_000_000_000;

pub(crate) struct Town {
    city: City,
    controls: Controls,
    cursor: (usize, usize),
    tool: usize,
    pointer: (i32, i32),
    title: bool,
    paused: bool,
    fast: bool,
    elapsed: u64,
    notice: Option<&'static str>,
}

impl Town {
    fn new() -> Self {
        Self {
            city: City::new(),
            controls: Controls::new(5),
            cursor: (7, 5),
            tool: 0,
            pointer: (-1, -1),
            title: true,
            paused: false,
            fast: false,
            elapsed: 0,
            notice: None,
        }
    }

    fn cue(&mut self, from: f32, to: f32) {
        if !self.controls.lifecycle.muted() {
            self.controls.mixer.sweep(4800, from, to, 0.02);
        }
    }

    fn place(&mut self, t: Tile) {
        let (x, y) = self.cursor;
        match self.city.build(x, y, t) {
            Ok(()) => {
                self.notice = None;
                self.cue(340., 620.);
            }
            Err(reason) => {
                self.notice = Some(reason);
                self.cue(180., 85.);
            }
        }
    }

    fn click(&mut self, button: u8) {
        let (x, y) = self.pointer;
        if let Some(cell) = render::cell(x, y) {
            self.cursor = cell;
            self.place(if button == 3 {
                Tile::Clear
            } else {
                TOOLS[self.tool]
            });
        } else if button == 1 && (840..1096).contains(&x) && (94..402).contains(&y) {
            self.tool = ((y - 94) / 44).unsigned_abs() as usize;
        }
    }
}

impl Application for Town {
    fn controls(&self) -> Option<&Controls> {
        Some(&self.controls)
    }
    fn mixer(&mut self) -> Option<&mut vonk_core::audio::Mixer> {
        Some(&mut self.controls.mixer)
    }
    fn event(&mut self, event: Event) {
        if let Event::Pointer(x, y) = event {
            self.pointer = (x, y);
            if let Some(cell) = render::cell(x, y) {
                if self.cursor != cell {
                    self.notice = None;
                }
                self.cursor = cell;
            }
            return;
        }
        if event == Event::Focus(false) && !self.title {
            self.paused = true;
        }
        let Event::Button(button, true) = event else {
            return;
        };
        self.notice = None;
        match button {
            Button::Key(Key::Q) => self.controls.lifecycle.request_quit(),
            Button::Key(Key::M) => self.controls.toggle_mute(),
            Button::Key(Key::R) => {
                let muted = self.controls.lifecycle.muted();
                *self = Self::new();
                self.title = false;
                if muted {
                    self.controls.toggle_mute();
                }
            }
            Button::Key(Key::Enter) | Button::Mouse(1) if self.title => self.title = false,
            Button::Key(Key::Enter) if self.city.outcome == Outcome::Won => {
                self.city.outcome = Outcome::Playing;
                self.paused = false;
            }
            _ if self.title || self.city.outcome != Outcome::Playing => {}
            Button::Key(Key::P | Key::Escape) => self.paused = !self.paused,
            _ if self.paused => {}
            Button::Key(Key::S) => self.fast = !self.fast,
            Button::Key(Key::Left) => self.cursor.0 = self.cursor.0.saturating_sub(1),
            Button::Key(Key::Right) => self.cursor.0 = (self.cursor.0 + 1).min(W - 1),
            Button::Key(Key::Up) => self.cursor.1 = self.cursor.1.saturating_sub(1),
            Button::Key(Key::Down) => self.cursor.1 = (self.cursor.1 + 1).min(H - 1),
            Button::Key(Key::W) => self.tool = (self.tool + 1) % TOOLS.len(),
            Button::Key(Key::Enter | Key::Space) => self.place(TOOLS[self.tool]),
            Button::Mouse(b @ (1 | 3)) => self.click(b),
            _ => {}
        }
    }
    fn update(&mut self, ns: u64) -> Result<()> {
        if !self.title && !self.paused && self.city.outcome == Outcome::Playing {
            self.elapsed += ns.min(MONTH) * if self.fast { 4 } else { 1 };
            while self.elapsed >= MONTH {
                self.elapsed -= MONTH;
                self.city.month();
                if self.city.outcome != Outcome::Playing {
                    if self.city.outcome == Outcome::Won {
                        self.cue(480., 1250.);
                    } else {
                        self.cue(300., 60.);
                    }
                    break;
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn main() -> Result<()> {
    let mut town = Town::new();
    let mut screen = render::Screen::new()?;
    let mut args = std::env::args().skip(1);
    let smoke = match args.next().as_deref() {
        Some("--smoke") => true,
        Some("--preview") => {
            let path = args.next().ok_or("expected output path")?;
            town.title = false;
            town.city.demo()?;
            town.city.outcome = Outcome::Playing;
            screen.draw(&town);
            return screen.export(&path);
        }
        None => false,
        _ => return Err("usage: tidewick [--smoke | --preview FILE.ppm]".into()),
    };
    if smoke {
        town.event(Event::Button(Button::Key(Key::Enter), true));
        town.event(Event::Button(Button::Key(Key::Space), true));
        town.update(MONTH)?;
        if town.city.population != 44 || town.city.tiles[5][7] != Tile::Road {
            return Err("first development failed".into());
        }
        let mut demo = City::new();
        demo.demo()?;
        if demo.outcome != Outcome::Won {
            return Err("town goal missed".into());
        }
        println!(
            "Tidewick: 44 residents after month one; demo reached {} residents with {} cash",
            demo.population, demo.cash
        );
    }
    screen.draw(&town);
    #[cfg(feature = "desktop")]
    vonk_core::runtime::run(
        &mut vonk_core::window::Window::new("Tidewick", 1120, 720)?,
        &mut town,
        &mut screen,
        std::time::Duration::from_millis(33),
        smoke.then_some(3),
    )?;
    #[cfg(not(feature = "desktop"))]
    if !smoke {
        return Err("enable desktop or pass --smoke".into());
    }
    Ok(())
}
