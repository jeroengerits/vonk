use vonk_core::random::Random;

pub const SPACING: i32 = 1800;
pub const FULL: u8 = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gate {
    pub angle: i32,
    pub spin: i32,
    pub half: i32,
}

impl Gate {
    fn new(index: u64) -> Self {
        let mut rng = Random::new(index.wrapping_mul(7919));
        let angle = match index {
            0 => 0,
            1 => 90,
            2 => -45,
            _ => (rng.next_u64() % 12) as i32 * 30,
        };
        let spin = if index < 3 {
            0
        } else if rng.next_u64().is_multiple_of(2) {
            1
        } else {
            -1
        };
        Self {
            angle,
            spin,
            half: 76 - index.min(15) as i32 * 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    Crystal,
    Clear,
    Hit,
    Crash,
    Boost,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Flight {
    pub gates: u64,
    pub charge: u8,
    pub hull: u8,
    pub angle: i32,
    pub boost: u8,
    pub score: u64,
    pub course: [Gate; 3],
    pub remaining: i32,
    pub distance: u64,
    pub flash: u8,
}

impl Default for Flight {
    fn default() -> Self {
        Self {
            gates: 0,
            charge: 0,
            hull: 3,
            angle: 0,
            boost: 0,
            score: 0,
            course: [Gate::new(0), Gate::new(1), Gate::new(2)],
            remaining: SPACING,
            distance: 0,
            flash: 0,
        }
    }
}

impl Flight {
    pub fn speed(&self) -> i32 {
        16 + self.gates.min(16) as i32 + if self.boost > 0 { 18 } else { 0 }
    }

    pub fn ignite(&mut self) -> Option<Effect> {
        if self.charge != FULL || self.boost > 0 || self.hull == 0 {
            return None;
        }
        self.charge = 0;
        self.boost = 100;
        Some(Effect::Boost)
    }

    pub fn tick(&mut self, turn: i8) -> Option<Effect> {
        if self.hull == 0 {
            return None;
        }
        self.angle = (self.angle + i32::from(turn) * 5).rem_euclid(360);
        let speed = self.speed();
        self.distance += speed.unsigned_abs() as u64;
        self.remaining -= speed;
        let shield = self.boost > 0;
        self.boost = self.boost.saturating_sub(1);
        self.flash = self.flash.saturating_sub(1);
        for gate in &mut self.course {
            gate.angle = (gate.angle + gate.spin).rem_euclid(360);
        }
        if self.remaining < 900 {
            let gate = &mut self.course[0];
            gate.half = (gate.half - 1).max(49 - self.gates.min(15) as i32);
        }
        if self.remaining > 0 {
            return None;
        }
        self.remaining += SPACING;
        let gate = self.course[0];
        let offset = ((self.angle - gate.angle + 180).rem_euclid(360) - 180).abs();
        self.gates += 1;
        self.course.rotate_left(1);
        self.course[2] = Gate::new(self.gates + 2);
        if !shield && offset + 6 > gate.half {
            self.flash = 22;
            self.hull -= 1;
            return Some(if self.hull == 0 {
                Effect::Crash
            } else {
                Effect::Hit
            });
        }
        self.score += if shield { 200 } else { 100 };
        if offset <= 14 {
            self.charge = (self.charge + 1).min(FULL);
            self.score += 50;
            Some(Effect::Crystal)
        } else {
            Some(Effect::Clear)
        }
    }
}
