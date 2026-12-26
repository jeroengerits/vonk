use vonk_core::collision::Query;
use vonk_core::geometry::Circle;
use vonk_core::math::{Point2, Vector2};
use vonk_core::{
    app::App,
    audio::Mixer,
    input::{Button, Key},
    random::Random,
    runtime::{Application, Event, Result},
};

pub const STEP: u64 = 8_333_333;
pub const START: Point2 = Point2::new(64., 274.);
pub const CAPACITY: u16 = 900;
pub const COAST_TICKS: u16 = 720;
const TURN: f32 = 0.032;
pub const SHIP_RADIUS: f32 = 9.;
pub const PICKUP_RADIUS: f32 = 21.;
pub const GATE_RADIUS: f32 = 30.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Flight,
    Paused,
    Wrecked,
    Stranded,
    Arrived,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rock {
    pub pos: Point2,
    pub radius: f32,
    pub drift: f32,
    origin: f32,
}

pub struct Flight {
    pub seed: u64,
    pub phase: Phase,
    pub sector: u8,
    pub hull: u8,
    pub fuel: u16,
    pub pos: Point2,
    pub velocity: Vector2,
    pub heading: f32,
    pub gate: Point2,
    pub rocks: Vec<Rock>,
    pub cells: Vec<Point2>,
    pub trail: [Point2; 24],
    pub ticks: u32,
    pub dry_ticks: u16,
    pub burning: bool,
    pub braking: bool,
    pub hit: bool,
    #[cfg(feature = "ecs")]
    pub exhaust: vonk_core::ecs::World,
    #[cfg(feature = "debug-tools")]
    pub tools: vonk_core::debug::Controls,
    #[cfg(feature = "debug-tools")]
    pub sample: vonk_core::debug::Sample,
    keys: [bool; 4],
    clock: App,
    controls: vonk_core::runtime::Controls,
}

impl Flight {
    /// Generates the first sector from `seed` and readies the ship for launch.
    ///
    /// # Errors
    /// Propagates failure to initialize the fixed-step clock.
    pub fn new(seed: u64) -> Result<Self> {
        let mut game = Self {
            seed,
            phase: Phase::Ready,
            sector: 1,
            hull: 3,
            fuel: CAPACITY,
            pos: START,
            velocity: Vector2::ZERO,
            heading: 0.,
            gate: START,
            rocks: Vec::new(),
            cells: Vec::new(),
            trail: [START; 24],
            ticks: 0,
            dry_ticks: 0,
            burning: false,
            braking: false,
            hit: false,
            #[cfg(feature = "ecs")]
            exhaust: Default::default(),
            #[cfg(feature = "debug-tools")]
            tools: Default::default(),
            #[cfg(feature = "debug-tools")]
            sample: Default::default(),
            keys: [false; 4],
            clock: App::new(STEP, 12)?,
            controls: vonk_core::runtime::Controls::new(8),
        };
        game.generate();
        Ok(game)
    }

    fn reset_ship(&mut self) {
        #[cfg(feature = "ecs")]
        {
            self.exhaust = Default::default();
        }
        self.phase = Phase::Ready;
        self.pos = START;
        self.heading = 0.;
        self.velocity = Vector2::ZERO;
        self.trail.fill(START);
        self.keys = [false; 4];
        self.burning = false;
        self.braking = false;
    }

    fn generate(&mut self) {
        self.reset_ship();
        self.hit = false;
        self.rocks.clear();
        self.cells.clear();
        let mut rng = Random::new(
            self.seed
                .wrapping_mul(3)
                .wrapping_add(u64::from(self.sector)),
        );
        let mut roll = |n| rng.below(n).expect("positive sector range") as f32;
        let side = if roll(2) == 0. { -1. } else { 1. };
        let bend = if self.sector == 1 {
            0.
        } else {
            side * (65. + roll(50))
        };
        self.gate = Point2::new(736., 274. - side * (40. + roll(90)));
        let middle = Point2::new(400., (START.y + self.gate.y) * 0.5 + bend);
        self.cells.push(middle);
        self.cells.push(Point2::new(288., 274. - side * 155.));
        for col in 0..6 {
            let x = 170. + col as f32 * 92. + roll(12);
            let (a, b) = if x < middle.x {
                (START, middle)
            } else {
                (middle, self.gate)
            };
            let lane = a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x);
            for row in 0..5 {
                let y = 105. + row as f32 * 82. + roll(12);
                let radius = 17. + roll(14);
                let pos = Point2::new(x, y);
                if (y - lane).abs() < radius + 57. - 5. * f32::from(self.sector)
                    || self
                        .cells
                        .iter()
                        .any(|&cell| (cell - pos).length() < radius + 32.)
                {
                    continue;
                }
                let drift = (0.12 + roll(18) / 100.)
                    * f32::from(self.sector)
                    * if roll(2) == 0. { 1. } else { -1. };
                self.rocks.push(Rock {
                    pos,
                    radius,
                    drift,
                    origin: y,
                });
            }
        }
    }

    fn restart(&mut self) {
        self.sector = 1;
        self.hull = 3;
        self.fuel = CAPACITY;
        self.dry_ticks = 0;
        self.ticks = 0;
        self.controls.mixer.clear();
        self.generate();
    }

    pub fn direction(&self) -> Vector2 {
        Vector2::new(1., 0.).rotate(self.heading)
    }

    fn sound(&mut self, from: f32, to: f32, noise: f32) {
        if !self.controls.lifecycle.muted() {
            self.controls.mixer.sweep(6800, from, to, noise);
        }
    }

    #[cfg(feature = "ecs")]
    fn update_exhaust(&mut self) -> Result<()> {
        let mut expired = vonk_core::ecs::Commands::default();
        self.exhaust
            .each_mut::<(Point2, u8), Vector2>(|id, (pos, life), velocity| {
                *pos = *pos + *velocity;
                *life -= 1;
                if *life == 0 {
                    expired.despawn(id);
                }
            })?;
        if let Some(&error) = expired.flush(&mut self.exhaust).first() {
            return Err(error.into());
        }
        if self.burning || self.braking {
            let jet = if self.burning {
                -self.direction()
            } else {
                self.direction()
            };
            let id = self.exhaust.spawn()?;
            let spread = (self.ticks % 5) as f32 * 0.14 - 0.28;
            self.exhaust.insert(id, (self.pos + jet * 10., 18u8))?;
            self.exhaust
                .insert(id, self.velocity + jet * 1.4 + jet.perp() * spread)?;
        }
        Ok(())
    }

    fn tick(&mut self) -> Result<()> {
        if !matches!(self.phase, Phase::Ready | Phase::Flight) {
            return Ok(());
        }
        let [left, right, up, down] = self.keys;
        self.heading = (self.heading + TURN * (i32::from(right) - i32::from(left)) as f32)
            .rem_euclid(std::f32::consts::TAU);
        if self.phase == Phase::Ready {
            return Ok(());
        }
        self.ticks = self.ticks.saturating_add(1);
        let speed = self.velocity.length();
        self.braking = down && self.fuel > 0 && speed > 0.;
        self.burning = up && !down && self.fuel > 0;
        if self.braking {
            self.velocity = self.velocity.normalize_or_zero() * (speed - 0.045).max(0.);
        } else if self.burning {
            self.velocity += self.direction() * 0.022;
            if self.velocity.length() > 2.6 {
                self.velocity = self.velocity.normalize() * 2.6;
            }
        }
        if self.burning || self.braking {
            self.fuel -= 1;
            if self.ticks % 14 == 1 && !self.controls.lifecycle.muted() {
                self.controls.mixer.sweep(4200, 85., 42., 0.38);
            }
        }
        #[cfg(feature = "ecs")]
        self.update_exhaust()?;
        self.trail.rotate_right(1);
        self.trail[0] = self.pos;
        let mut collision = false;
        for rock in &mut self.rocks {
            if (rock.pos.y + rock.drift - rock.origin).abs() > 14. {
                rock.drift = -rock.drift;
            }
            let delta = Vector2::new(0., rock.drift);
            collision |= intersects(self.pos, self.velocity, rock.pos, delta, rock.radius)?;
            rock.pos = rock.pos + delta;
        }
        self.pos = self.pos + self.velocity;
        if collision {
            self.hull -= 1;
            self.sound(190., 32., 0.95);
            if self.hull == 0 {
                self.phase = Phase::Wrecked;
            } else if self.fuel == 0 {
                self.phase = Phase::Stranded;
            } else {
                self.reset_ship();
                self.hit = true;
            }
            return Ok(());
        }
        for (v, p, lo, hi) in [
            (&mut self.velocity.x, &mut self.pos.x, 21., 779.),
            (&mut self.velocity.y, &mut self.pos.y, 69., 479.),
        ] {
            if *p < lo || *p > hi {
                *p = p.clamp(lo, hi);
                *v *= -0.65;
            }
        }
        if let Some(i) = self
            .cells
            .iter()
            .position(|&cell| (cell - self.pos).length() <= PICKUP_RADIUS)
        {
            let _ = self.cells.swap_remove(i);
            self.fuel = (self.fuel + 220).min(CAPACITY);
            self.sound(470., 950., 0.02);
        }
        if (self.gate - self.pos).length() <= GATE_RADIUS {
            self.sound(230., 1520., 0.06);
            if self.sector == 3 {
                self.phase = Phase::Arrived;
            } else {
                self.sector += 1;
                self.fuel = (self.fuel + 180).min(CAPACITY);
                self.dry_ticks = 0;
                self.generate();
            }
        } else if self.fuel == 0 {
            self.dry_ticks += 1;
            if self.dry_ticks >= COAST_TICKS || self.velocity.length() < 0.001 {
                self.phase = Phase::Stranded;
            }
        } else {
            self.dry_ticks = 0;
        }
        Ok(())
    }
}

impl Application for Flight {
    fn event(&mut self, event: Event) {
        if event == Event::Focus(false) {
            #[cfg(feature = "debug-tools")]
            self.tools.apply(vonk_core::debug::Action::Resume);
            self.keys = [false; 4];
            if self.phase == Phase::Flight {
                self.phase = Phase::Paused;
            }
            return;
        }
        #[cfg(feature = "debug-tools")]
        if let Event::Button(button, true) = event {
            use vonk_core::debug::Action;
            match button {
                Button::Mouse(2) => return self.tools.apply(Action::Overlay),
                Button::Key(Key::L) => return self.tools.apply(Action::Collisions),
                Button::Mouse(3) if self.tools.paused() => return self.tools.apply(Action::Resume),
                Button::Mouse(3) if matches!(self.phase, Phase::Ready | Phase::Flight) => {
                    self.keys.fill(false);
                    self.clock.reset();
                    self.controls.mixer.clear();
                    return self.tools.apply(Action::Pause);
                }
                Button::Mouse(1) if self.tools.paused() => return self.tools.apply(Action::Step),
                Button::Key(Key::Q) => {}
                _ if self.tools.paused() => return,
                _ => {}
            }
        }
        if let Event::Button(button, down) = event {
            self.play_button(button, down);
        }
    }
    fn controls(&self) -> Option<&vonk_core::runtime::Controls> {
        Some(&self.controls)
    }
    fn mixer(&mut self) -> Option<&mut Mixer> {
        Some(&mut self.controls.mixer)
    }
    fn update(&mut self, ns: u64) -> Result<()> {
        #[cfg(feature = "debug-tools")]
        let start = std::time::Instant::now();
        #[cfg(feature = "debug-tools")]
        let steps = match self.tools.advance(ns) {
            vonk_core::debug::Advance::Elapsed(dt) => self.clock.advance(dt)?,
            vonk_core::debug::Advance::Steps(n) => n,
        };
        #[cfg(not(feature = "debug-tools"))]
        let steps = self.clock.advance(ns)?;
        #[cfg(feature = "debug-tools")]
        let before = self.ticks;
        for _ in 0..steps {
            self.tick()?;
        }
        #[cfg(feature = "debug-tools")]
        {
            self.sample = vonk_core::debug::Sample {
                ticks: self.ticks - before,
                interval: ns,
                update: start.elapsed().as_nanos() as u64,
                draw: 0,
            };
        }
        Ok(())
    }
}

impl Flight {
    fn play_button(&mut self, button: Button, down: bool) {
        let Button::Key(key) = button else {
            return;
        };
        match key {
            Key::Left => self.keys[0] = down,
            Key::Right => self.keys[1] = down,
            Key::Up => self.keys[2] = down,
            Key::Down => self.keys[3] = down,
            Key::Space | Key::Enter if down => match self.phase {
                Phase::Ready => {
                    self.phase = Phase::Flight;
                    self.hit = false;
                    self.velocity = self.direction() * 0.85;
                    self.sound(90., 380., 0.2);
                }
                Phase::Paused => self.phase = Phase::Flight,
                Phase::Arrived | Phase::Wrecked | Phase::Stranded => self.restart(),
                Phase::Flight => {}
            },
            Key::P | Key::Escape if down => {
                self.phase = match self.phase {
                    Phase::Flight => Phase::Paused,
                    Phase::Paused => Phase::Flight,
                    other => other,
                }
            }
            Key::M if down => {
                self.controls.toggle_mute();
            }
            Key::R if down => self.restart(),
            Key::S if down => {
                self.seed = self.seed.wrapping_add(1);
                self.restart();
            }
            Key::Q if down => self.controls.lifecycle.request_quit(),
            _ => {}
        }
    }
}

fn intersects(
    ship: Point2,
    velocity: Vector2,
    rock: Point2,
    drift: Vector2,
    radius: f32,
) -> Result<bool> {
    let ship = Circle::try_new(ship, SHIP_RADIUS).expect("finite ship position");
    let rock = Circle::try_new(rock, radius).expect("valid asteroid");
    Ok(Query::default()
        .shape_cast_vector(&ship, velocity - drift, &rock)?
        .is_some())
}
