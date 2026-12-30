//! Ride a mountain stage with a simulated peloton and manage effort through the climb.

#[path = "peloton.rs"]
mod peloton;
#[path = "race.rs"]
mod race;
#[path = "sound.rs"]
mod sound;
#[path = "view.rs"]
mod view;
#[path = "world.rs"]
mod world;

use race::{HZ, Input, Order, Race};
use std::{collections::BTreeSet, path::PathBuf};
use vonk_core::{
    audio::Mixer,
    input::{Button, Key},
    runtime::{Application, Controls, Event, Result},
    score, storage,
    time::FixedStep,
};

const STEP: u64 = 1_000_000_000 / HZ as u64;
#[cfg(feature = "desktop")]
const PRESENT: std::time::Duration = std::time::Duration::from_nanos(1_000_000_000 / 60);
const TAG: [u8; 4] = *b"COL1";
const SEED: u64 = 72;
const START_INPUT: Input = Input {
    effort: 75,
    order: Order::Pace,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Title,
    Countdown,
    Riding,
    Paused,
    Results,
}

struct Game {
    profile_tour: bool,
    race: Race,
    previous: Option<Race>,
    mode: Mode,
    countdown: u32,
    controls: Controls,
    sound: sound::Roadside,
    held: BTreeSet<Button>,
    input: Input,
    pointer: (i32, i32),
    dragging: bool,
    clock: FixedStep,
    wide: bool,
    best: Option<u64>,
    path: Option<PathBuf>,
    record_failed: bool,
}

impl Game {
    fn new(path: Option<PathBuf>) -> Result<Self> {
        let best = path
            .as_ref()
            .map(|p| score::load(p, TAG))
            .transpose()?
            .flatten();
        Ok(Self {
            profile_tour: false,
            race: Race::new(SEED),
            previous: None,
            mode: Mode::Title,
            countdown: 0,
            controls: Controls::new(8),
            sound: sound::Roadside::default(),
            held: BTreeSet::new(),
            input: START_INPUT,
            pointer: (-1, -1),
            dragging: false,
            clock: FixedStep::new(STEP, 10)?,
            wide: false,
            best,
            path,
            record_failed: false,
        })
    }

    fn clear(&mut self) {
        self.held.clear();
        self.dragging = false;
        self.controls.mixer.clear();
        self.sound = sound::Roadside::default();
    }
    fn cue(&mut self, a: f32, b: f32, noise: f32) {
        if !self.controls.lifecycle.muted() {
            self.controls.mixer.sweep(4200, a, b, noise);
        }
    }
    fn start(&mut self) {
        self.previous = None;
        self.clear();
        self.input = START_INPUT;
        self.mode = Mode::Countdown;
        self.countdown = 3 * HZ;
        self.cue(430., 430., 0.);
    }
    fn advance_stage(&mut self) {
        if self.mode == Mode::Results {
            if self.race.stage == 2 {
                self.race = Race::new(SEED);
            } else {
                self.race.next();
            }
        }
        self.start();
    }

    fn click(&mut self) {
        let (x, y) = self.pointer;
        if x < 0 || y < 0 {
            return;
        }
        if matches!(self.mode, Mode::Title | Mode::Results) {
            self.advance_stage();
            return;
        }
        if !matches!(self.mode, Mode::Countdown | Mode::Riding) {
            return;
        }
        if view::SLIDER.contains(x, y) {
            self.dragging = true;
            self.input.effort = view::effort(x);
            if self.input.order == Order::Sprint {
                self.input.order = Order::Pace;
            }
        } else if view::SPRINT.contains(x, y) && !self.race.riders[0].exhausted {
            self.input.order = if self.input.order == Order::Sprint {
                Order::Pace
            } else {
                Order::Sprint
            };
        } else if view::STATUS.contains(x, y) {
            self.input.order = Order::Pace;
        } else if let Some(i) = view::pick(self) {
            let follow = Order::Follow(i);
            self.input.order = if self.input.order == follow {
                Order::Pace
            } else {
                follow
            };
        }
    }

    fn visual_race(&self) -> Race {
        let mut pose = self.race.clone();
        if let Some(previous) = &self.previous {
            let t = (self.clock.state().backlog_ns as f32 / STEP as f32).min(1.);
            for (r, last) in pose.riders.iter_mut().zip(&previous.riders) {
                r.d = last.d + (r.d - last.d) * t;
                r.x = last.x + (r.x - last.x) * t;
                r.phase = last.phase + (r.phase - last.phase).rem_euclid(std::f32::consts::TAU) * t;
            }
        }
        pose
    }

    fn step(&mut self) {
        if self.mode == Mode::Countdown {
            self.countdown -= 1;
            if self.countdown == 0 {
                self.mode = Mode::Riding;
                if !self.muted() {
                    self.sound.start();
                }
            } else if self.countdown.is_multiple_of(HZ) {
                self.cue(430., 430., 0.);
            }
            return;
        }
        if self.mode != Mode::Riding {
            return;
        }
        self.race.tick(self.input);
        let r = self.race.riders[0];
        if (self.input.order == Order::Sprint && r.exhausted)
            || (matches!(self.input.order, Order::Follow(_))
                && self.input.wheel(&self.race).is_none())
        {
            self.input.order = Order::Pace;
        }
        if r.finish > 0 {
            self.clear();
            self.mode = Mode::Results;
            if !self.muted() {
                self.sound.finish();
            }
            if self.race.stage == 2 {
                let time = u64::from(r.total);
                if self.best.is_none_or(|best| time < best) {
                    self.best = Some(time);
                    if let Some(path) = &self.path {
                        self.record_failed =
                            score::record(path, TAG, score::Order::Lowest, time).is_err();
                    }
                }
            }
        }
    }
}

impl Application for Game {
    fn controls(&self) -> Option<&Controls> {
        Some(&self.controls)
    }
    fn mixer(&mut self) -> Option<&mut Mixer> {
        Some(&mut self.controls.mixer)
    }
    fn audio_context(&self) -> u64 {
        self.mode as u64
    }
    fn mix(&mut self, output: &mut [f32]) {
        if self.muted() {
            output.fill(0.);
            return;
        }
        match self.mode {
            Mode::Countdown => self.controls.mixer.render(output),
            Mode::Riding | Mode::Results => self.sound.render(&self.race, output),
            Mode::Paused | Mode::Title => output.fill(0.),
        }
    }
    fn event(&mut self, e: Event) {
        if self.profile_tour && !matches!(e, Event::Button(Button::Key(Key::Q), true)) {
            return;
        }
        match e {
            Event::Focus(false) => {
                self.clear();
                if matches!(self.mode, Mode::Riding | Mode::Countdown) {
                    self.mode = Mode::Paused;
                }
            }
            Event::Pointer(x, y) => {
                self.pointer = (x, y);
                if self.dragging && x >= 0 {
                    self.input.effort = view::effort(x);
                }
            }
            Event::Button(Button::Mouse(1), true) => self.click(),
            Event::Button(Button::Mouse(1), false) => self.dragging = false,
            Event::Button(button, false) => {
                self.held.remove(&button);
            }
            Event::Button(b @ Button::Key(key), true) if self.held.insert(b) => match key {
                Key::Q => self.controls.lifecycle.request_quit(),
                Key::M => {
                    self.controls.toggle_mute();
                    self.sound = sound::Roadside::default();
                }
                Key::W => self.wide = !self.wide,
                Key::R => {
                    self.race = Race::new(SEED);
                    self.start();
                }
                Key::Enter if matches!(self.mode, Mode::Title | Mode::Results) => {
                    self.advance_stage()
                }
                Key::Escape | Key::P => {
                    if self.mode == Mode::Paused {
                        self.mode = if self.countdown == 0 {
                            Mode::Riding
                        } else {
                            Mode::Countdown
                        };
                    } else if matches!(self.mode, Mode::Countdown | Mode::Riding) {
                        self.clear();
                        self.mode = Mode::Paused;
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    fn update(&mut self, ns: u64) -> Result<()> {
        if self.profile_tour && self.mode == Mode::Results {
            eprintln!(
                "finish {} {}",
                self.race.stage + 1,
                self.race.riders[0].finish
            );
            if self.race.stage == 2 {
                self.controls.lifecycle.request_quit();
            } else {
                self.advance_stage();
            }
        }
        if matches!(self.mode, Mode::Countdown | Mode::Riding) {
            for _ in 0..self.clock.advance(ns.min(STEP * 10))? {
                self.previous = (self.mode == Mode::Riding).then(|| self.race.clone());
                self.step();
                if self.mode != Mode::Riding {
                    self.previous = None;
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next();
    let smoke = mode.as_deref() == Some("--smoke");
    let path = if mode.is_none() {
        Some(storage::directory("COL_DOR_HOME", ".col-dor")?.join("best"))
    } else {
        None
    };
    let mut game = Game::new(path)?;
    let mut screen = view::Screen::new()?;
    let profile = mode.as_deref() == Some("--profile");
    if profile || mode.as_deref() == Some("--preview") {
        let out = if profile {
            None
        } else {
            Some(args.next().ok_or("expected output.ppm")?)
        };
        game.mode = Mode::Riding;
        game.race.stage = match args.next().as_deref() {
            None | Some("1") => 0,
            Some("2") => 1,
            Some("3") => 2,
            _ => return Err("stage must be 1, 2 or 3".into()),
        };
        let distance: f32 = args.next().as_deref().unwrap_or("0").parse()?;
        if !(0. ..race::LENGTH[game.race.stage] - 16.).contains(&distance) {
            return Err("preview outside course".into());
        }
        for r in &mut game.race.riders {
            r.d += distance;
        }
        for _ in 0..17 {
            game.step();
        }
        if let Some(out) = out {
            if let Some(frames) = args.next() {
                let frames = frames.parse::<usize>()?;
                if !(1..=3000).contains(&frames) {
                    return Err("expected 1 to 3000 preview frames".into());
                }
                for frame in 0..frames {
                    screen.draw(&game)?;
                    if frame % 25 == 0 || (120..=130).contains(&frame) || frame + 1 == frames {
                        screen.export(&format!("{out}-{frame:04}.ppm"))?;
                    }
                    game.step();
                }
                return Ok(());
            }
            screen.draw(&game)?;
            return screen.export(&out);
        }
    }
    if mode.as_deref() == Some("--profile-tour") {
        game.profile_tour = true;
        game.start();
    } else if smoke {
        game.event(Event::Button(Button::Key(Key::Enter), true));
        for _ in 0..4 * HZ {
            game.update(STEP)?;
        }
        if game.race.riders[0].d < 8. || game.race.riders[0].watts <= 0. {
            return Err("rolling start failed".into());
        }
        println!(
            "Col d'Or: 13 riders, {:.1} metres, {:.1} km/h",
            game.race.riders[0].d,
            game.race.riders[0].speed * 3.6
        );
    } else if mode.is_some() && !profile {
        return Err("usage: col-dor [--smoke | --preview FILE.ppm [STAGE [METRES [FRAMES]]] | --profile [STAGE [METRES]] | --profile-tour]".into());
    }
    screen.draw(&game)?;
    #[cfg(feature = "desktop")]
    vonk_core::runtime::run(
        &mut vonk_core::window::Window::new("Col d'Or", view::WIDTH, view::HEIGHT)?,
        &mut game,
        &mut screen,
        PRESENT,
        if profile {
            Some(240)
        } else {
            smoke.then_some(3)
        },
    )?;
    if game.profile_tour && (game.race.stage != 2 || game.mode != Mode::Results) {
        return Err("tour interrupted before the final result".into());
    }
    #[cfg(not(feature = "desktop"))]
    if !smoke {
        return Err("enable desktop or use --smoke".into());
    }
    Ok(())
}
