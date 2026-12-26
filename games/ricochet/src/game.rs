use vonk_core::collision::Query;
use vonk_core::geometry::Aabb2;
use vonk_core::math::Point2;
use vonk_core::math::Vector2;
use vonk_core::{
    app::App,
    audio::Mixer,
    input::{Button, Key},
    runtime::{Application, Event, Result},
};

pub(crate) const STEP: u64 = 8_333_333;
pub(crate) const PADDLE_Y: f32 = 432.;
pub(crate) const LEFT: f32 = 20.;
pub(crate) const RIGHT: f32 = 620.;
pub(crate) const TOP: f32 = 56.;
const R: f32 = 4.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Ready,
    Playing,
    Paused,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bonus {
    Wide,
    Shield,
}

pub(crate) struct Brick {
    pub x: i32,
    pub y: i32,
    pub row: usize,
    pub bonus: Option<Bonus>,
}

pub(crate) struct Game {
    pub phase: Phase,
    pub score: u32,
    pub lives: u8,
    pub stage: u8,
    pub bricks: Vec<Brick>,
    pub ball: Point2,
    pub trail: [Point2; 8],
    pub paddle: f32,
    pub bumper: f32,
    pub drops: Vec<(Point2, Bonus)>,
    pub wide: u32,
    pub shield: bool,
    #[cfg(any(feature = "sprites", feature = "debug-tools"))]
    pub ticks: u64,
    #[cfg(feature = "debug-tools")]
    pub tools: vonk_core::debug::Controls,
    #[cfg(feature = "debug-tools")]
    pub sample: vonk_core::debug::Sample,
    #[cfg(feature = "debug-tools")]
    pub contact: Option<(Point2, Vector2)>,
    #[cfg(feature = "debug-tools")]
    pub candidates: Vec<(i32, i32)>,
    #[cfg(feature = "ecs")]
    pub sparks: vonk_core::ecs::World,
    velocity: Vector2,
    drift: f32,
    keys: [bool; 2],
    clock: App,
    controls: vonk_core::runtime::Controls,
}

enum Surface {
    Wall,
    Paddle,
    Bumper,
    Shield,
    Brick(usize),
}

impl Game {
    pub fn new() -> Result<Self> {
        let mut game = Self {
            phase: Phase::Ready,
            score: 0,
            lives: 3,
            stage: 1,
            bricks: Vec::new(),
            ball: Point2::ORIGIN,
            trail: [Point2::ORIGIN; 8],
            paddle: 320.,
            bumper: 0.,
            drops: Vec::new(),
            wide: 0,
            shield: false,
            #[cfg(any(feature = "sprites", feature = "debug-tools"))]
            ticks: 0,
            #[cfg(feature = "debug-tools")]
            tools: Default::default(),
            #[cfg(feature = "debug-tools")]
            sample: Default::default(),
            #[cfg(feature = "debug-tools")]
            contact: None,
            #[cfg(feature = "debug-tools")]
            candidates: vec![],
            #[cfg(feature = "ecs")]
            sparks: Default::default(),
            velocity: Vector2::ZERO,
            drift: 0.,
            keys: [false; 2],
            clock: App::new(STEP, 12)?,
            controls: vonk_core::runtime::Controls::new(8),
        };
        game.layout();
        Ok(game)
    }

    fn layout(&mut self) {
        #[cfg(feature = "ecs")]
        {
            self.sparks = Default::default();
        }
        self.bricks.clear();
        for row in 0..(3 + self.stage) {
            for col in 0..10 {
                if (self.stage == 2 && (row + col) % 4 == 0)
                    || (self.stage == 3 && (col == row || col == 9 - row))
                {
                    continue;
                }
                let bonus = match (col + 3 * row) % 10 {
                    2 => Some(Bonus::Wide),
                    7 => Some(Bonus::Shield),
                    _ => None,
                };
                self.bricks.push(Brick {
                    x: 32 + 58 * i32::from(col),
                    y: 78 + 24 * i32::from(row),
                    row: usize::from(row),
                    bonus,
                });
            }
        }
        self.serve();
    }

    fn serve(&mut self) {
        self.phase = Phase::Ready;
        self.paddle = 320.;
        self.bumper = 130.;
        self.drift = 0.65 + 0.2 * f32::from(self.stage);
        self.wide = 0;
        self.shield = false;
        self.drops.clear();
        self.aim();
    }

    fn aim(&mut self) {
        self.ball = Point2::new(self.paddle, PADDLE_Y - R);
        self.trail.fill(self.ball);
        self.velocity = Vector2::new(0.6, -0.8) * self.speed();
    }

    fn speed(&self) -> f32 {
        2.15 + 0.35 * f32::from(self.stage)
    }

    pub fn half_width(&self) -> f32 {
        if self.wide > 0 { 76. } else { 48. }
    }

    fn steer(&mut self, x: f32) {
        let half = self.half_width();
        self.paddle = x.clamp(LEFT + half, RIGHT - half);
        if self.phase == Phase::Ready {
            self.aim();
        }
    }

    fn sound(&mut self, start: f32, end: f32, length: u16) {
        if !self.controls.lifecycle.muted() {
            self.controls.mixer.sweep(length, start, end, 0.07);
        }
    }

    fn tick(&mut self) -> Result<()> {
        if !matches!(self.phase, Phase::Ready | Phase::Playing) {
            return Ok(());
        }
        self.steer(self.paddle + 4.5 * (i32::from(self.keys[1]) - i32::from(self.keys[0])) as f32);
        if self.phase == Phase::Ready {
            return Ok(());
        }
        self.wide = self.wide.saturating_sub(1);
        #[cfg(any(feature = "sprites", feature = "debug-tools"))]
        {
            self.ticks = self.ticks.wrapping_add(1);
        }
        #[cfg(feature = "debug-tools")]
        {
            self.contact = None;
            self.candidates.clear();
        }
        #[cfg(feature = "ecs")]
        {
            let mut queue = vonk_core::ecs::Commands::default();
            self.sparks
                .each_mut::<(Point2, u8), Vector2>(|e, (p, life), velocity| {
                    *p = *p + *velocity;
                    *life -= 1;
                    if *life == 0 {
                        queue.despawn(e);
                    }
                })?;
            if let Some(err) = queue.flush(&mut self.sparks).first() {
                return Err((*err).into());
            }
        }
        self.collect();
        self.trail.rotate_right(1);
        self.trail[0] = self.ball;
        if !(90. ..=550.).contains(&(self.bumper + self.drift)) {
            self.drift = -self.drift;
        }
        self.fly()?;
        if self.bricks.is_empty() {
            self.sound(400., 1600., 12000);
            if self.stage == 3 {
                self.phase = Phase::Won;
            } else {
                self.stage += 1;
                self.layout();
            }
        } else if self.ball.y > 480. + R {
            self.lives -= 1;
            self.sound(280., 55., 13500);
            if self.lives == 0 {
                self.phase = Phase::Lost;
            } else {
                self.serve();
            }
        }
        Ok(())
    }

    fn collect(&mut self) {
        let half = self.half_width();
        let mut caught = false;
        self.drops.retain_mut(|(p, kind)| {
            p.y += 1.55;
            if (p.y - PADDLE_Y).abs() <= 7. && (p.x - self.paddle).abs() <= half + 7. {
                match kind {
                    Bonus::Wide => self.wide = 1200,
                    Bonus::Shield => self.shield = true,
                }
                caught = true;
                return false;
            }
            p.y < 490.
        });
        if caught {
            self.steer(self.paddle);
            self.sound(500., 1250., 6000);
        }
    }

    fn fly(&mut self) -> Result<()> {
        let mut remaining = 1.;
        for _ in 0..6 {
            let ball = bounds(self.ball.x - R, self.ball.y - R, 2. * R, 2. * R);
            let mut first = None;
            let mut check = |surface: Surface, target: Aabb2, dx: f32| -> Result<()> {
                let motion = [
                    f64::from((self.velocity.x - dx) * remaining),
                    f64::from(self.velocity.y * remaining),
                ];
                if let Some((t, n)) = impact(&ball, motion, &target)?
                    && first.as_ref().is_none_or(|&(old, _, _)| t < old)
                {
                    first = Some((t, n, surface));
                }
                Ok(())
            };
            check(Surface::Wall, bounds(0., 0., LEFT, 500.), 0.)?;
            check(Surface::Wall, bounds(RIGHT, 0., 20., 500.), 0.)?;
            check(Surface::Wall, bounds(0., 0., 640., TOP), 0.)?;
            if self.velocity.y > 0. {
                if self.ball.y <= PADDLE_Y - R {
                    let half = self.half_width();
                    check(
                        Surface::Paddle,
                        bounds(self.paddle - half, PADDLE_Y, 2. * half, 10.),
                        0.,
                    )?;
                }
                if self.shield && self.ball.y <= 460. {
                    check(Surface::Shield, bounds(LEFT, 464., 600., 4.), 0.)?;
                }
            }
            check(
                Surface::Bumper,
                bounds(self.bumper - 38., 246., 76., 12.),
                self.drift,
            )?;
            let reach = R + self.velocity.y.abs() * remaining;
            for (i, b) in self.bricks.iter().enumerate() {
                if (self.ball.y - (b.y as f32 + 9.)).abs() > 9. + reach {
                    continue;
                }
                #[cfg(feature = "debug-tools")]
                self.candidates.push((b.x, b.y));
                check(
                    Surface::Brick(i),
                    bounds(b.x as f32, b.y as f32, 54., 18.),
                    0.,
                )?;
            }
            let dt = remaining * first.as_ref().map_or(1., |hit| hit.0 as f32);
            self.ball = self.ball + self.velocity * dt;
            self.bumper += self.drift * dt;
            remaining -= dt;
            let Some((_, n, surface)) = first else {
                break;
            };
            let normal = Vector2::new(n[0] as f32, n[1] as f32);
            #[cfg(feature = "debug-tools")]
            {
                self.contact = Some((self.ball + normal * R, normal));
            }
            self.ball = self.ball - normal * 0.001;
            self.velocity = self.velocity - normal * (2. * self.velocity.dot(normal));
            match surface {
                Surface::Paddle => {
                    let x = ((self.ball.x - self.paddle) / self.half_width()).clamp(-1., 1.) * 0.85;
                    self.velocity = Vector2::new(x, -(1. - x * x).sqrt()) * self.speed();
                    self.sound(210., 410., 2400);
                }
                Surface::Brick(i) => {
                    let b = self.bricks.swap_remove(i);
                    self.score += 100;
                    #[cfg(feature = "ecs")]
                    for dx in [-2., -1., 1., 2.] {
                        let e = self.sparks.spawn()?;
                        self.sparks.insert(e, (self.ball, 16u8))?;
                        self.sparks
                            .insert(e, Vector2::new(dx, -2.5 + dx * dx * 0.5))?;
                    }
                    if let Some(kind) = b.bonus {
                        self.drops
                            .push((Point2::new(b.x as f32 + 27., b.y as f32 + 9.), kind));
                    }
                    self.sound(880. - b.row as f32 * 65., 350., 3400);
                }
                Surface::Bumper => {
                    if normal.x != 0. {
                        self.velocity.x =
                            -normal.x * self.velocity.x.abs().max(self.drift.abs() + 0.1);
                    }
                    self.sound(160., 80., 3300);
                }
                Surface::Shield => {
                    self.shield = false;
                    self.sound(900., 120., 5000);
                }
                Surface::Wall => self.sound(330., 260., 1400),
            }
            if remaining <= 0. {
                break;
            }
        }
        Ok(())
    }
}

impl Application for Game {
    fn event(&mut self, event: Event) {
        #[cfg(feature = "debug-tools")]
        {
            use vonk_core::debug::Action;
            if let Event::Button(Button::Key(key), true) = event {
                let action = match key {
                    Key::Up => Some(Action::Overlay),
                    Key::S => Some(Action::Spatial),
                    Key::L => Some(Action::Collisions),
                    Key::Down => Some(Action::Step),
                    Key::R if self.tools.paused() => Some(Action::Resume),
                    Key::R => {
                        self.keys = [false; 2];
                        self.clock.reset();
                        self.controls.mixer.clear();
                        Some(Action::Pause)
                    }
                    _ => None,
                };
                if let Some(a) = action {
                    self.tools.apply(a);
                    return;
                }
            }
            if self.tools.paused()
                && !matches!(
                    event,
                    Event::Focus(_) | Event::Button(Button::Key(Key::Q), _)
                )
            {
                return;
            }
        }
        match event {
            Event::Focus(false) => {
                self.keys = [false; 2];
                if self.phase == Phase::Playing {
                    self.phase = Phase::Paused;
                }
            }
            Event::Pointer(x, _)
                if x >= 0 && matches!(self.phase, Phase::Ready | Phase::Playing) =>
            {
                self.steer(x as f32)
            }
            Event::Button(Button::Key(Key::Left), down) => self.keys[0] = down,
            Event::Button(Button::Key(Key::Right), down) => self.keys[1] = down,
            Event::Button(Button::Key(Key::Space | Key::Enter) | Button::Mouse(1), true) => {
                match self.phase {
                    Phase::Ready => {
                        self.phase = Phase::Playing;
                        self.sound(220., 640., 3200);
                    }
                    Phase::Won | Phase::Lost => {
                        self.score = 0;
                        self.stage = 1;
                        self.lives = 3;
                        self.layout();
                    }
                    Phase::Paused => self.phase = Phase::Playing,
                    Phase::Playing => {}
                }
            }
            Event::Button(Button::Key(Key::P | Key::Escape), true) => {
                self.phase = match self.phase {
                    Phase::Playing => Phase::Paused,
                    Phase::Paused => Phase::Playing,
                    other => other,
                };
            }
            Event::Button(Button::Key(Key::M), true) => {
                self.controls.toggle_mute();
            }
            Event::Button(Button::Key(Key::Q), true) => self.controls.lifecycle.request_quit(),
            _ => {}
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
        let previous = self.ticks;
        for _ in 0..steps {
            self.tick()?;
        }
        #[cfg(feature = "debug-tools")]
        {
            self.sample = vonk_core::debug::Sample {
                interval: ns,
                update: start.elapsed().as_nanos() as u64,
                ticks: self.ticks.wrapping_sub(previous) as u32,
                draw: 0,
            };
        }
        Ok(())
    }
}

fn bounds(x: f32, y: f32, w: f32, h: f32) -> Aabb2 {
    Aabb2::try_new(Point2::new(x, y), Point2::new(x + w, y + h))
        .expect("positive finite game rectangle")
}

fn impact(ball: &Aabb2, motion: [f64; 2], target: &Aabb2) -> Result<Option<(f64, [f64; 2])>> {
    let hit = Query::default().shape_cast(ball, motion, target)?;
    Ok(hit.and_then(|hit| {
        let normal = hit.contact?.normal;
        (normal[0] * motion[0] + normal[1] * motion[1] > 0.).then_some((hit.fraction, normal))
    }))
}
