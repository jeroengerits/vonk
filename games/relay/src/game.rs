mod court;
mod screen;
use court::{Court, Hit, MID, Tape, U};
use std::{collections::BTreeSet, path::PathBuf, time::Duration};
use vonk_core::{
    audio::{Cue, Mixer},
    input::{Button, Key},
    particle::Particle,
    runtime::{self, Application, Event, Result, View},
    storage,
    time::FixedStep,
    window::Window,
};

const STEP: u64 = 8_333_333;
const MODES: [&str; 4] = ["CPU / ROOKIE", "CPU / PRO", "CPU / ACE", "LOCAL DUEL"];
const GOALS: [u8; 3] = [3, 5, 9];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Menu,
    Playing,
    Paused,
    Over,
    Replay,
}

struct Game {
    court: Court,
    tape: Tape,
    clock: FixedStep,
    phase: Phase,
    cursor: usize,
    mode: u8,
    goal: u8,
    held: BTreeSet<Button>,
    pads: Vec<u32>,
    controls: vonk_core::runtime::Controls,
    sparks: Vec<(Particle, u32)>,
    trail: [[i32; 2]; 9],
    path: Option<PathBuf>,
    dirty: bool,
}

impl Game {
    fn new(path: Option<PathBuf>) -> Result<Self> {
        let saved = path
            .as_ref()
            .and_then(|path| storage::read(path, 8_000_000).ok().flatten())
            .and_then(|b| Tape::decode(&b));
        let tape = saved.unwrap_or_else(|| Tape::new(1, 5));
        Ok(Self {
            mode: tape.mode,
            goal: tape.goal,
            court: Court::default(),
            tape,
            clock: FixedStep::new(STEP, 12)?,
            phase: Phase::Menu,
            cursor: 0,
            held: BTreeSet::new(),
            pads: Vec::new(),
            controls: vonk_core::runtime::Controls::new(12),
            sparks: Vec::new(),
            trail: [[400 * U, MID * U]; 9],
            path,
            dirty: false,
        })
    }

    fn save(&mut self) {
        if self.dirty
            && let Some(path) = &self.path
        {
            match storage::update(path, || Ok(Some(self.tape.bytes()))) {
                Ok(()) => self.dirty = false,
                Err(e) => eprintln!("Could not save match: {e}"),
            }
        }
    }

    fn reset(&mut self, phase: Phase) {
        self.phase = phase;
        self.trail.fill(self.court.ball);
        self.sparks.clear();
        self.controls.mixer.clear();
        self.held.clear();
    }
    fn start(&mut self) {
        self.dirty = false;
        self.court = Court::default();
        self.tape = Tape::new(self.mode, self.goal);
        self.reset(Phase::Playing);
    }
    fn watch(&mut self) {
        if !self.tape.frames.is_empty() {
            self.save();
            self.court = Court::default();
            self.tape.frames.rewind();
            self.reset(Phase::Replay);
        }
    }
    fn resume(&mut self) {
        if self.tape.frames.is_empty() {
            return;
        }
        self.court = self.tape.restore();
        self.mode = self.tape.mode;
        self.goal = self.tape.goal;
        self.reset(if self.court.score.contains(&self.goal) {
            Phase::Over
        } else {
            Phase::Playing
        });
    }
    fn option(&mut self, dir: i32) {
        match self.cursor {
            1 => self.mode = (i32::from(self.mode) + dir).rem_euclid(4) as u8,
            2 => {
                let i = GOALS.iter().position(|&n| n == self.goal).unwrap_or(1);
                self.goal = GOALS[(i as i32 + dir).rem_euclid(3) as usize];
            }
            3 => self.controls.toggle_mute(),
            _ => {}
        }
    }
    fn press(&mut self, key: Key) {
        use Key::*;
        match key {
            Q => self.controls.lifecycle.request_quit(),
            M => self.controls.toggle_mute(),
            Escape if self.phase == Phase::Menu => self.controls.lifecycle.request_quit(),
            Escape => {
                self.save();
                self.cursor = 0;
                self.reset(Phase::Menu);
            }
            L => self.watch(),
            R => self.start(),
            _ if self.phase == Phase::Menu => {
                match key {
                    Up | W => self.cursor = (self.cursor + 6) % 7,
                    Down | S => self.cursor = (self.cursor + 1) % 7,
                    Left => self.option(-1),
                    Right => self.option(1),
                    Enter | Space => match self.cursor {
                        0 => self.start(),
                        4 => self.resume(),
                        5 => self.watch(),
                        6 => self.controls.lifecycle.request_quit(),
                        _ => self.option(1),
                    },
                    _ => return,
                }
                self.controls.mixer.sweep(1700, 420., 680., 0.);
            }
            P | Space | Enter => match self.phase {
                Phase::Playing => {
                    self.phase = Phase::Paused;
                    self.save();
                }
                Phase::Paused => self.phase = Phase::Playing,
                Phase::Over => self.start(),
                Phase::Replay => self.resume(),
                Phase::Menu => {}
            },
            _ => {}
        }
        if self.controls.lifecycle.muted() {
            self.controls.mixer.clear();
        }
    }
    fn movement(&self, side: usize) -> i8 {
        let held = |k| self.held.contains(&Button::Key(k));
        let pad = |n| {
            self.pads
                .get(side)
                .is_some_and(|&id| self.held.contains(&Button::Controller(id, n)))
        };
        let arrows = side == 1 || self.tape.mode != 3;
        let down = pad(12) || (side == 0 && held(Key::S)) || (arrows && held(Key::Down));
        let up = pad(11) || (side == 0 && held(Key::W)) || (arrows && held(Key::Up));
        i8::from(down) - i8::from(up)
    }
    fn tick(&mut self) {
        let replay = self.phase == Phase::Replay;
        let input = if replay {
            let Some(code) = self.tape.frames.step() else {
                self.phase = Phase::Paused;
                return;
            };
            Tape::movement(code)
        } else {
            let right = if self.tape.mode == 3 {
                self.movement(1)
            } else {
                self.court.cpu(self.tape.mode)
            };
            let frame = [self.movement(0), right];
            self.tape.push(frame);
            self.dirty = true;
            frame
        };
        self.sparks.retain_mut(|(p, age)| {
            *age += 1;
            *age < p.lifetime
        });
        self.trail.rotate_right(1);
        self.trail[0] = self.court.ball;
        let hit = self.court.tick(input);
        if hit != Hit::None {
            let goal = hit == Hit::Goal;
            let origin = if goal { self.trail[0] } else { self.court.ball }.map(|p| p / U);
            if goal {
                self.trail.fill(self.court.ball);
            }
            for i in 0..if goal { 48 } else { 14 } {
                self.sparks.push((
                    Particle {
                        origin,
                        velocity: [(i * 7 % 13) - 6, (i * 5 % 11) - 5],
                        lifetime: if goal { 36 } else { 17 },
                    },
                    0,
                ));
            }
            if !self.controls.lifecycle.muted() {
                match hit {
                    Hit::Wall => {
                        self.controls.mixer.sweep(1800, 390., 240., 0.03);
                    }
                    Hit::Paddle => {
                        self.controls.mixer.sweep(
                            3200,
                            540. + self.court.rally as f32 * 12.,
                            880.,
                            0.05,
                        );
                    }
                    Hit::Goal => {
                        self.controls.mixer.play(Cue::Rise);
                    }
                    Hit::None => {}
                }
            }
            if goal && !replay {
                self.save();
            }
        }
        if self.court.score.contains(&self.tape.goal) {
            self.phase = Phase::Over;
        } else if replay && self.tape.frames.remaining() == 0 {
            self.phase = Phase::Paused;
        }
    }
}

impl Application for Game {
    fn event(&mut self, event: Event) {
        match event {
            Event::Focus(false) => {
                self.held.clear();
                if self.phase == Phase::Playing {
                    self.phase = Phase::Paused;
                    self.save();
                }
            }
            Event::Button(button, false) => {
                self.held.remove(&button);
            }
            Event::Button(button, true) if self.held.insert(button) => {
                let key = match button {
                    Button::Key(k) => k,
                    Button::Controller(id, n) => {
                        if !self.pads.contains(&id) && self.pads.len() < 2 {
                            self.pads.push(id);
                        }
                        match n {
                            0 => Key::Enter,
                            1 => Key::Escape,
                            2 => Key::R,
                            3 => Key::L,
                            6 => Key::P,
                            11 => Key::Up,
                            12 => Key::Down,
                            13 => Key::Left,
                            14 => Key::Right,
                            _ => return,
                        }
                    }
                    Button::Mouse(_) | Button::Axis(..) => return,
                };
                self.press(key);
            }
            _ => {}
        }
    }
    fn controls(&self) -> Option<&vonk_core::runtime::Controls> {
        Some(&self.controls)
    }
    fn mixer(&mut self) -> Option<&mut Mixer> {
        Some(&mut self.controls.mixer)
    }
    fn shutdown(&mut self) {
        self.save();
    }
    fn update(&mut self, ns: u64) -> Result<()> {
        for _ in 0..self.clock.advance(ns.min(12 * STEP))? {
            if matches!(self.phase, Phase::Playing | Phase::Replay) {
                self.tick();
            }
        }
        Ok(())
    }
}
fn main() -> Result<()> {
    let verify = std::env::args().any(|a| a == "--verify");
    let path = if verify {
        None
    } else {
        storage::directory("NIGHT_RELAY_HOME", ".vonk/night-relay")
            .ok()
            .map(|dir| dir.join("match.nr"))
    };
    let mut game = Game::new(path)?;
    let mut screen = screen::Screen::new()?;
    let mut window = Window::new("Night Relay", 800, 480)?;
    if verify {
        let mut audio = [0.; 800];
        let mut sounded = false;
        let mut returned = false;
        for frame in 0..5000 {
            let events = match frame {
                1 => vec![Event::Button(Button::Key(Key::Enter), true)],
                50 => vec![Event::Button(Button::Key(Key::S), true)],
                71 => vec![Event::Button(Button::Key(Key::S), false)],
                _ => vec![],
            };
            runtime::advance(&mut game, events, STEP)?;
            game.mix(&mut audio);
            sounded |= audio.iter().any(|&v| v != 0.);
            returned |= game.court.rally > 0;
            if frame % 12 == 0 || game.phase == Phase::Over {
                screen.update(&game);
                window.present(screen.pixels())?;
            }
            if game.phase == Phase::Over {
                break;
            }
        }
        assert!(sounded && returned, "audio={sounded} paddle={returned}");
        assert_eq!(game.phase, Phase::Over);
        assert_eq!(game.court, game.tape.restore());
        println!(
            "Match verified: {:?}, {} ticks",
            game.court.score,
            game.tape.frames.len()
        );
        return Ok(());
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
