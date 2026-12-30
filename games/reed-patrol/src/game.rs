use std::collections::VecDeque;

pub const NAMES: [&str; 3] = ["SALT MARSH", "COPPER INLET", "NIGHT FERRY"];
pub const EXIT: Point = Point::cell(22, 6);
pub const START: Point = Point::cell(2, 6);
pub const RANGE: i32 = 210;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point(pub i32, pub i32);

impl Point {
    pub const fn cell(x: i32, y: i32) -> Self {
        Self(x * 32 + 16, y * 32 + 16)
    }
    pub fn distance(self, b: Self) -> i32 {
        ((self.0 - b.0).pow(2) + (self.1 - b.1).pow(2)).isqrt()
    }
    #[must_use]
    pub fn along(self, b: Self, n: i32, d: i32) -> Self {
        Self(
            self.0 + (b.0 - self.0) * n / d,
            self.1 + (b.1 - self.1) * n / d,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Title,
    Play,
    Paused,
    Lost,
    Clear,
    Won,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Grass,
    Water,
    Bridge,
    Rock,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Order,
    Fire,
    Blast,
    Hit,
    Clear,
}

#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub pos: Point,
    pub radio: bool,
    pub hp: i32,
    home: Point,
    clock: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Bolt {
    pub pos: Point,
    from: Point,
    to: Point,
    age: i32,
}

#[derive(Debug)]
pub struct Game {
    pub level: usize,
    pub phase: Phase,
    pub score: i32,
    bank: i32,
    pub time: i32,
    pub health: i32,
    pub charges: i32,
    pub trail: VecDeque<Point>,
    pub path: VecDeque<Point>,
    pub targets: Vec<Target>,
    pub bolts: Vec<Bolt>,
    pub aim: Option<Point>,
    pub beam: Option<(Point, Point)>,
    pub burst: Option<(Point, i32)>,
    pub shield: i32,
    pub cue: Option<Cue>,
    pub message: (&'static str, i32),
    cooldown: i32,
}

impl Game {
    pub fn new(level: usize, bank: i32) -> Self {
        let mut targets = Vec::new();
        let mut add = |x, y, radio| {
            let pos = Point::cell(x, y);
            targets.push(Target {
                pos,
                home: pos,
                radio,
                hp: if radio { 12 } else { 5 },
                clock: 30,
            });
        };
        let (a, b) = match level {
            0 => (3, 9),
            1 => (10, 2),
            _ => (2, 10),
        };
        add(11, a, true);
        add(20, b, true);
        add(6, 5, false);
        add(12, 7, false);
        add(18, 6, false);
        if level > 0 {
            add(10, 4, false);
            add(21, 8, false);
        }
        if level > 1 {
            add(5, 9, false);
            add(17, 2, false);
        }
        Self {
            level,
            phase: Phase::Play,
            score: bank,
            bank,
            time: 0,
            health: 9,
            charges: 3,
            trail: (0..=20).map(|i| Point(START.0 - i * 2, START.1)).collect(),
            path: VecDeque::new(),
            targets,
            bolts: vec![],
            aim: None,
            beam: None,
            burst: None,
            shield: 0,
            cue: None,
            message: ("DISABLE BOTH RELAYS", 120),
            cooldown: 0,
        }
    }
    pub fn retry(&mut self) {
        *self = Self::new(self.level, self.bank);
    }
    pub fn next(&mut self) {
        self.aim = None;
        match self.phase {
            Phase::Title | Phase::Paused => self.phase = Phase::Play,
            Phase::Play => self.phase = Phase::Paused,
            Phase::Lost => self.retry(),
            Phase::Clear if self.level == 2 => self.phase = Phase::Won,
            Phase::Clear => *self = Self::new(self.level + 1, self.score),
            Phase::Won => *self = Self::new(0, 0),
        }
    }
    pub fn lead(&self) -> Point {
        self.trail[0]
    }
    pub fn squad(&self) -> impl Iterator<Item = Point> + '_ {
        self.trail
            .iter()
            .step_by(10)
            .take(((self.health + 2) / 3).unsigned_abs() as usize)
            .copied()
    }
    pub fn open(&self) -> bool {
        !self.targets.iter().any(|t| t.radio)
    }
    pub fn tile(&self, x: i32, y: i32) -> Ground {
        use Ground::{Bridge, Grass, Rock, Water};
        if !(1..23).contains(&x) || !(1..12).contains(&y) {
            return Water;
        }
        let crossings = match self.level {
            0 => [3, 9, 4, 9],
            1 => [2, 8, 3, 7],
            _ => [4, 10, 2, 8],
        };
        match (x, y) {
            (8, _) => {
                if crossings[..2].contains(&y) {
                    Bridge
                } else {
                    Water
                }
            }
            (15, _) => {
                if crossings[2..].contains(&y) {
                    Bridge
                } else {
                    Water
                }
            }
            (4, 3..=5)
            | (5, 3)
            | (6, 8)
            | (10, 6)
            | (13, 4..=5)
            | (12, 5)
            | (17, 7..=9)
            | (20, 5)
            | (19, 5) => Rock,
            (5, 7) | (14, 7) | (19, 8) if self.level > 0 => Rock,
            _ => Grass,
        }
    }
    pub fn visible(&self, a: Point, b: Point) -> bool {
        let n = a.distance(b) / 4 + 1;
        (1..=n).all(|i| {
            let Point(x, y) = a.along(b, i, n);
            self.tile(x / 32, y / 32) != Ground::Rock
        })
    }
    fn route(&self, goal: Point) -> VecDeque<Point> {
        let index = |p: Point| ((p.1 / 32) * 24 + p.0 / 32).unsigned_abs() as usize;
        let start = Point::cell(self.lead().0 / 32, self.lead().1 / 32);
        let mut prev = [None; 312];
        prev[index(start)] = Some(start);
        let mut queue = VecDeque::from([start]);
        while let Some(p) = queue.pop_front() {
            if p == goal {
                let mut path = VecDeque::new();
                let mut at = p;
                while at != start {
                    path.push_front(at);
                    at = prev[index(at)].expect("visited cell has a predecessor");
                }
                if self.lead() != start {
                    path.push_front(start);
                }
                return path;
            }
            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let (x, y) = (p.0 / 32 + dx, p.1 / 32 + dy);
                let next = Point::cell(x, y);
                if matches!(self.tile(x, y), Ground::Grass | Ground::Bridge)
                    && prev[index(next)].is_none()
                {
                    prev[index(next)] = Some(p);
                    queue.push_back(next);
                }
            }
        }
        VecDeque::new()
    }
    pub fn order(&mut self, p: Point) {
        if self.phase != Phase::Play {
            return;
        }
        let p = if p.0 >= EXIT.0 + 16 && (p.1 - EXIT.1).abs() <= 25 {
            EXIT
        } else {
            p
        };
        let goal = Point::cell(p.0 / 32, p.1 / 32);
        if matches!(self.tile(p.0 / 32, p.1 / 32), Ground::Rock | Ground::Water) {
            self.message = ("ROUTE BLOCKED", 60);
            return;
        }
        self.path = self.route(goal);
        self.cue = Some(Cue::Order);
        self.message = ("", 0);
    }
    pub fn pulse(&mut self, p: Point) {
        if self.phase != Phase::Play {
            return;
        }
        if self.charges == 0 || self.lead().distance(p) > RANGE {
            self.message = (
                if self.charges == 0 {
                    "NO CHARGES"
                } else {
                    "OUT OF RANGE"
                },
                60,
            );
            return;
        }
        self.charges -= 1;
        self.burst = Some((p, 20));
        self.cue = Some(Cue::Blast);
        self.bolts.retain(|b| b.pos.distance(p) > 60);
        for t in &mut self.targets {
            if t.pos.distance(p) <= 60 {
                t.hp -= 9;
            }
        }
        self.collect();
    }
    fn collect(&mut self) {
        self.targets.retain(|t| {
            if t.hp > 0 {
                return true;
            }
            self.score += if t.radio { 500 } else { 100 };
            self.burst = Some((t.pos, 20));
            self.cue = Some(Cue::Blast);
            false
        });
    }
    fn shoot(&mut self, p: Point) {
        let target = self
            .targets
            .iter()
            .enumerate()
            .min_by_key(|(_, t)| p.distance(t.pos))
            .filter(|(_, t)| p.distance(t.pos) <= 30)
            .map(|(i, t)| (i, t.pos));
        let end = target.map_or(p, |(_, pos)| pos);
        let mut damage = 0;
        let mut origin = None;
        for pos in self.squad() {
            if pos.distance(end) <= RANGE && self.visible(pos, end) {
                damage += 1;
                origin.get_or_insert(pos);
            }
        }
        self.cooldown = 10;
        let Some(origin) = origin else {
            self.message = ("MOVE CLOSER OR FLANK", 14);
            return;
        };
        self.beam = Some((origin, end));
        self.cue = Some(Cue::Fire);
        if let Some((i, _)) = target {
            self.targets[i].hp -= damage;
            self.collect();
        }
    }
    pub fn tick(&mut self) {
        if self.phase != Phase::Play {
            return;
        }
        self.time = self.time.wrapping_add(1);
        self.message.1 = (self.message.1 - 1).max(0);
        self.shield = (self.shield - 1).max(0);
        self.cooldown = (self.cooldown - 1).max(0);
        if self.cooldown < 7 {
            self.beam = None;
        }
        self.burst = self.burst.filter(|&(_, n)| n > 1).map(|(p, n)| (p, n - 1));
        if let Some(&next) = self.path.front() {
            let p = self.lead();
            let step = Point(
                p.0 + (next.0 - p.0).clamp(-2, 2),
                p.1 + (next.1 - p.1).clamp(-2, 2),
            );
            self.trail.push_front(step);
            self.trail.pop_back();
            if step == next {
                self.path.pop_front();
            }
        }
        if let Some(p) = self.aim
            && self.cooldown == 0
        {
            self.shoot(p);
        }
        let lead = self.lead();
        for i in 0..self.targets.len() {
            let t = &mut self.targets[i];
            if t.radio {
                continue;
            }
            let phase = (self.time % 120 + t.home.0) % 120;
            t.pos.1 = t.home.1 + (phase - 60).abs() - 30;
            t.clock -= 1;
            let pos = t.pos;
            if t.clock <= 0 && lead.distance(pos) < 190 && self.visible(pos, lead) {
                self.targets[i].clock = 85 - 10 * self.level as i32;
                self.bolts.push(Bolt {
                    pos,
                    from: pos,
                    to: lead,
                    age: 0,
                });
            }
        }
        let squad: Vec<_> = self.squad().collect();
        self.bolts.retain_mut(|b| {
            b.age += 1;
            let duration = b.from.distance(b.to) / 3 + 1;
            b.pos = b.from.along(b.to, b.age, duration);
            if squad.iter().any(|p| p.distance(b.pos) < 12) {
                if self.shield == 0 {
                    self.health -= 1;
                    self.shield = 40;
                    self.cue = Some(Cue::Hit);
                }
                return false;
            }
            b.age < duration
        });
        if self.health == 0 {
            self.phase = Phase::Lost;
        } else if self.open() && lead == EXIT {
            self.score += self.health * 50;
            self.phase = Phase::Clear;
            self.cue = Some(Cue::Clear);
        }
    }
}
