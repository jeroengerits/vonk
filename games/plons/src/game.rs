pub const FINISH: i32 = 480;
pub const REACH: i32 = 18;
pub const GATES: [(i32, f32); 5] = [
    (85, 224.),
    (165, 355.),
    (245, 222.),
    (320, 340.),
    (400, 235.),
];

pub fn beam(t: i32) -> f32 {
    let a = t as f32 * std::f32::consts::TAU / 240.;
    290. + 59. * a.sin() + 13. * (a * 2.).sin()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Race {
    Bike,
    Tub,
    Glider,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Title,
    Running,
    Lost(&'static str),
    Cleared,
    Champion,
}

#[derive(Debug)]
pub struct Game {
    pub phase: Phase,
    pub race: Race,
    pub time: i32,
    pub y: f32,
    pub speed: f32,
    pub score: i32,
    pub best: i32,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            phase: Phase::Title,
            race: Race::Bike,
            time: 0,
            y: 290.,
            speed: 0.,
            score: 0,
            best: 0,
        }
    }
}

impl Game {
    pub fn start(&mut self) {
        match self.phase {
            Phase::Champion => {
                self.score = 0;
                self.race = Race::Bike;
            }
            Phase::Cleared => {
                self.race = match self.race {
                    Race::Bike => Race::Tub,
                    Race::Tub => Race::Glider,
                    Race::Glider => return,
                }
            }
            Phase::Running | Phase::Lost(_) | Phase::Title => {}
        }
        self.phase = Phase::Running;
        self.time = 0;
        self.y = 290.;
        self.speed = 0.;
    }

    pub fn in_reach(&self) -> bool {
        (self.time - FINISH).abs() <= REACH && (self.y - 290.).abs() <= 46.
    }

    pub fn bell_points(&self) -> i32 {
        1000 - 25 * (self.time - FINISH).abs()
    }

    pub fn ring(&mut self) {
        if self.phase != Phase::Running || !self.in_reach() {
            return;
        }
        self.score += self.bell_points();
        self.phase = if self.race == Race::Glider {
            self.best = self.best.max(self.score);
            Phase::Champion
        } else {
            Phase::Cleared
        };
    }

    pub fn tick(&mut self, axis: i8) {
        if self.phase != Phase::Running {
            return;
        }
        self.time += 1;
        let input = f32::from(axis);
        self.speed = match self.race {
            Race::Bike => self.speed * 0.8 + input * 0.84,
            Race::Tub => self.speed * 0.92 + input * 0.39,
            Race::Glider => (self.speed * 0.98 + 0.12 + input * 0.32).clamp(-4., 5.),
        };
        self.y += self.speed;
        if let Some(reason) = match self.race {
            Race::Bike if (self.y - beam(self.time)).abs() > 31. => Some("OFF THE BEAM"),
            Race::Tub
                if GATES
                    .iter()
                    .any(|&(t, y)| t == self.time && (self.y - y).abs() > 44.) =>
            {
                Some("MISSED GATE")
            }
            _ if self.y < 177. => Some("OUT OF BOUNDS"),
            _ if self.y > 405. => Some("IN THE DRINK"),
            _ if self.time > FINISH + REACH => Some("MISSED BELL"),
            _ => None,
        } {
            self.phase = Phase::Lost(reason);
        }
    }
}
