use vonk_core::{random::Random, session::Simulation};

pub const UNIT: i32 = 16;
pub const CENTER: i32 = 320;
pub const ROOM: i32 = 320;
pub const ZONE: i32 = 10 * ROOM;
pub const BOTTOM: i32 = 5 * ZONE - 80;
pub const LEFT: u8 = 1;
pub const RIGHT: u8 = 2;
pub const UP: u8 = 4;
pub const DOWN: u8 = 8;
pub const START: u8 = 16;
pub const BUY: u8 = 17;
pub const NAMES: [&str; 5] = [
    "SUNLIT SHALLOWS",
    "KELP FOREST",
    "CRYSTAL CAVERNS",
    "THERMAL DEPTHS",
    "THE ABYSS",
];
pub const PARTS: [&str; 5] = ["OXYGEN", "THRUST", "HULL", "CARGO", "SONAR"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Title,
    Diving,
    Dock,
    Lost,
    Won,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Quiet,
    Launch,
    Collect,
    Hit,
    Alarm,
    Return,
    Upgrade,
    Denied,
    Loss,
    Victory,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Room {
    pub left: i32,
    pub right: i32,
    pub loot: i32,
    pub taken: bool,
    pub offset: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Dive {
    pub phase: Phase,
    pub rooms: Vec<Room>,
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    pub hp: i32,
    pub air: i32,
    pub cargo: i32,
    pub bank: i32,
    pub earned: i32,
    pub deepest: i32,
    pub peak: i32,
    pub level: [i32; 5],
    pub selected: usize,
    pub relic: bool,
    pub ticks: i32,
    pub hurt: i32,
    pub flash: i32,
    pub dives: i32,
    pub denied: bool,
}

impl Dive {
    pub fn new(seed: u64) -> Self {
        let mut rng = Random::new(seed);
        let mut roll = |n| rng.below(n).unwrap_or_default() as i32;
        let rooms = (0..50)
            .map(|i| {
                let left = 32 + roll(174);
                let right = 640 - 32 - roll(174);
                let loot = if i == 0 {
                    CENTER
                } else {
                    left + 36 + roll(u64::from((right - left - 72i32).unsigned_abs()))
                };
                Room {
                    left,
                    right,
                    loot,
                    taken: false,
                    offset: roll(240),
                }
            })
            .collect();
        Self {
            phase: Phase::Title,
            rooms,
            x: CENTER * UNIT,
            y: 32 * UNIT,
            vx: 0,
            vy: 0,
            hp: 4,
            air: 4500,
            cargo: 0,
            bank: 0,
            earned: 0,
            deepest: 0,
            peak: 0,
            level: [0; 5],
            selected: 0,
            relic: false,
            ticks: 0,
            hurt: 0,
            flash: 0,
            dives: 0,
            denied: false,
        }
    }
    pub fn depth(&self) -> i32 {
        self.y / UNIT
    }
    pub fn zone(&self) -> usize {
        (self.depth() / ZONE).unsigned_abs() as usize
    }
    pub fn tank(&self) -> i32 {
        (75 + 38 * self.level[0]) * 60
    }
    pub fn speed(&self) -> i32 {
        32 + 4 * self.level[1]
    }
    pub fn hull(&self) -> i32 {
        4 + 2 * self.level[2]
    }
    pub fn capacity(&self) -> i32 {
        3 + self.level[3] * 2
    }
    pub fn cost(&self) -> i32 {
        1 + self.level[self.selected] * 2
    }
    pub fn required_depth(&self) -> i32 {
        [0, 1000, 3000, 6000, 6000][self.level[self.selected].unsigned_abs() as usize]
    }
    pub fn payout(&self) -> i32 {
        self.cargo * (1 + self.peak / ZONE)
    }
    pub fn sonar(&self) -> i32 {
        180 + self.level[4] * 180
    }
    pub fn threat(&self, i: usize) -> Option<(i32, i32, i32)> {
        if i < 3 {
            return None;
        }
        let r = &self.rooms[i];
        let t = (self.ticks + r.offset) % 240;
        let side = if r.offset % 2 == 0 { 1 } else { -1 };
        let kind = if i < 10 {
            0
        } else if i < 20 {
            i % 2
        } else {
            i % 3
        };
        let x = match kind {
            0 => CENTER + (120 - (t - 120).abs()) * 2 - 120,
            1 => {
                CENTER
                    + side
                        * if t < 120 {
                            94
                        } else {
                            94 - 3 * (60 - (t - 180).abs())
                        }
            }
            _ => CENTER + side * 54,
        };
        Some((x.clamp(r.left + 18, r.right - 18), kind as i32, t))
    }
    pub fn act(&mut self, action: u8) -> Cue {
        if self.phase != Phase::Diving {
            if self.phase == Phase::Won {
                return Cue::Quiet;
            }
            if action == START {
                self.phase = Phase::Diving;
                self.dives += 1;
                self.air = self.tank();
                self.hp = self.hull();
                self.x = CENTER * UNIT;
                self.y = 32 * UNIT;
                self.vx = 0;
                self.vy = 0;
                self.ticks = 0;
                self.peak = 0;
                self.hurt = 0;
                self.flash = 0;
                self.relic = false;
                self.denied = false;
                for r in &mut self.rooms {
                    r.taken = false;
                }
                return Cue::Launch;
            }
            if self.phase == Phase::Dock {
                self.denied = false;
                match action {
                    LEFT => self.selected = (self.selected + 4) % 5,
                    RIGHT => self.selected = (self.selected + 1) % 5,
                    BUY if self.bank >= self.cost()
                        && self.level[self.selected] < 4
                        && self.deepest >= self.required_depth() =>
                    {
                        self.bank -= self.cost();
                        self.level[self.selected] += 1;
                        return Cue::Upgrade;
                    }
                    BUY => {
                        self.denied = true;
                        return Cue::Denied;
                    }
                    _ => {}
                }
            }
            return Cue::Quiet;
        }
        self.ticks += 1;
        self.air -= 1;
        self.hurt = (self.hurt - 1).max(0);
        self.flash = (self.flash - 1).max(0);
        let speed = self.speed();
        let accelerate = |v: i32, minus, plus| {
            let sign = i32::from(action & plus != 0) - i32::from(action & minus != 0);
            if sign == 0 {
                v * 15 / 16
            } else {
                (v + sign * 2).clamp(-speed, speed)
            }
        };
        self.vx = accelerate(self.vx, LEFT, RIGHT);
        self.vy = accelerate(self.vy, UP, DOWN);
        let next_y = (self.y + self.vy).clamp(0, (BOTTOM + 40) * UNIT);
        let bounds = |y: i32| {
            let a = &self.rooms[((y / UNIT - 9).max(0) / ROOM).unsigned_abs() as usize];
            let b = &self.rooms[((y / UNIT + 9) / ROOM).unsigned_abs() as usize];
            (
                (a.left.max(b.left) + 16) * UNIT,
                (a.right.min(b.right) - 16) * UNIT,
            )
        };
        let (lo, hi) = bounds(self.y);
        self.x = (self.x + self.vx).clamp(lo, hi);
        let (lo, hi) = bounds(next_y);
        if (lo..=hi).contains(&self.x) {
            self.y = next_y;
        } else {
            self.vy = 0;
        }
        self.peak = self.peak.max(self.depth());
        if self.y == 0 {
            self.deepest = self.deepest.max(self.peak);
            self.bank += self.payout();
            self.earned += self.payout();
            self.cargo = 0;
            self.phase = if self.relic { Phase::Won } else { Phase::Dock };
            return if self.relic {
                Cue::Victory
            } else {
                Cue::Return
            };
        }
        let x = self.x / UNIT;
        let y = self.depth();
        let i = (y / ROOM).unsigned_abs() as usize;
        let room = &self.rooms[i];
        let pressure = i >= 30 && (x - room.left < 30 || room.right - x < 30);
        let contact = self
            .threat(i)
            .is_some_and(|(tx, _, _)| (x - tx).abs() < 27 && (y % ROOM - 244).abs() < 19);
        let mut cue = Cue::Quiet;
        if (pressure || contact) && self.hurt == 0 {
            self.hp -= 1;
            self.hurt = 90;
            cue = Cue::Hit;
        }
        if self.air == 0 || self.hp == 0 {
            self.cargo = 0;
            self.phase = Phase::Lost;
            return Cue::Loss;
        }
        if !room.taken
            && (x - room.loot).abs() <= 22
            && (y % ROOM - 160).abs() <= 16
            && self.cargo < self.capacity()
        {
            self.rooms[i].taken = true;
            self.cargo += 1;
            self.flash = 24;
            cue = Cue::Collect;
        }
        if y >= BOTTOM - 14 && (x - CENTER).abs() < 24 && !self.relic {
            self.relic = true;
            self.flash = 36;
            cue = Cue::Collect;
        }
        if self.air <= 900 && self.air % 180 == 0 && cue == Cue::Quiet {
            Cue::Alarm
        } else {
            cue
        }
    }
}

pub struct Rules;
impl Simulation for Rules {
    type Game = Dive;
    type Command = u8;
    type Outcome = Cue;
    const GAME: u64 = u64::from_le_bytes(*b"ABYSSDVE");
    const SCHEMA: u64 = u64::from_le_bytes(*b"ABYSS001");
    const COMMANDS: u8 = 1;
    fn start(seed: u64) -> Dive {
        Dive::new(seed)
    }
    fn encode(command: &u8) -> u8 {
        *command
    }
    fn decode(code: u8) -> Option<u8> {
        (code <= BUY).then_some(code)
    }
    fn tick(game: &mut Dive, commands: &[u8]) -> Cue {
        game.act(commands.first().copied().unwrap_or_default())
    }
    fn finished(game: &Dive) -> bool {
        game.phase == Phase::Won
    }
}
