use vonk_core::random::Random;

pub const COUNT: usize = 13;
pub const HZ: u32 = 50;
pub const LENGTH: [f32; 3] = [1600., 2000., 1400.];
pub const STAGES: [&str; 3] = ["PROVENCE", "COL DES PINS", "RIVIERA"];
pub const NAMES: [&str; COUNT] = [
    "YOU", "ROUX", "SILVA", "MAREK", "COSTA", "BELL", "VIDAL", "LOPEZ", "DUBOIS", "KIM", "BAUER",
    "ROSSI", "DAS",
];
const DT: f32 = 1. / HZ as f32;

pub fn elevation(stage: usize, d: f32) -> f32 {
    match stage {
        0 => 2.8 * (d / 108.).sin() + 0.8 * (d / 49.).sin(),
        1 => d * 0.036 + 10. * ((d - 320.) / 224.).sin() + 1.6 * (d / 78.).sin(),
        _ => -0.017 * d + 3.1 * (d / 127.).sin(),
    }
}
pub fn grade(stage: usize, d: f32) -> f32 {
    (elevation(stage, d + 1.) - elevation(stage, d - 1.)) * 0.5
}
pub fn center(stage: usize, d: f32) -> f32 {
    let amp = [11., 16., 9.][stage];
    amp * (d / 48.).sin() + 4. * (d / 24.).sin()
}
pub fn bend(stage: usize, d: f32) -> f32 {
    (center(stage, d + 4.) + center(stage, d - 4.) - 2. * center(stage, d)) / 16.
}

pub fn rain(stage: usize, d: f32) -> f32 {
    if stage != 1 {
        return 0.;
    }
    let t = ((d - 880.).min(1420. - d) / 80.).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    #[default]
    Pace,
    Follow(usize),
    Sprint,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub effort: u8,
    pub order: Order,
}

impl Input {
    pub fn wheel(self, race: &Race) -> Option<usize> {
        let Order::Follow(i) = self.order else {
            return None;
        };
        let rider = race.riders.get(i)?;
        (rider.finish == 0 && rider.d > race.riders[0].d).then_some(i)
    }

    fn plan(self, race: &Race) -> (f32, f32, bool) {
        let me = race.riders[0];
        let limit = f32::from(self.effort.min(100)) * 4.;
        let power = if me.exhausted {
            limit.min(300.)
        } else if self.order == Order::Sprint {
            810.
        } else {
            limit
        };
        let wheel_id = self.wheel(race);
        let (watts, target, brake) = if let Some(i) = wheel_id {
            let wheel = race.riders[i];
            let gap = wheel.d - me.d;
            let desired = wheel.speed + (gap - 2.5) * 0.6;
            let brake = me.speed > desired + 0.65;
            let watts = (wheel.watts + (desired - me.speed) * 400.).clamp(0., power);
            (if brake { 0. } else { watts }, wheel.x, brake)
        } else {
            (power, me.x, false)
        };
        let mut lane = target.clamp(-2.85, 2.85);
        let lookahead = if self.order == Order::Sprint { 6. } else { 3.2 };
        let traffic = |x: f32| {
            race.riders.iter().enumerate().skip(1).any(|(i, a)| {
                Some(i) != wheel_id
                    && a.finish == 0
                    && (-2.0..lookahead).contains(&(a.d - me.d))
                    && (a.x - x).abs() < 0.81
            })
        };
        if power > 0. && traffic(lane) {
            for offset in [-1., 1., -2., 2., -2.85, 2.85] {
                let x = (lane + offset).clamp(-2.85, 2.85);
                if !traffic(x) {
                    lane = x;
                    break;
                }
            }
        }
        (watts, lane, brake)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rider {
    pub d: f32,
    pub x: f32,
    pub speed: f32,
    pub energy: f32,
    pub watts: f32,
    pub cadence: f32,
    pub phase: f32,
    pub draft: f32,
    pub finish: u32,
    pub total: u32,
    pub exhausted: bool,
    target: f32,
    pace: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Race {
    pub riders: [Rider; COUNT],
    pub stage: usize,
    pub ticks: u32,
    pub seed: u64,
}

fn velocity(speed: f32, watts: f32, grade: f32, draft: f32, brake: bool) -> f32 {
    let mass = 78.;
    let drive = (0.97 * watts / speed.max(2.5)).min(210.);
    let drag = 0.5 * 1.21 * 0.31 * speed * speed * (1. - draft);
    let gravity = mass * 9.81 * (grade + 0.004);
    let braking = if brake { 4.5 } else { 0. };
    (speed + DT * ((drive - drag - gravity) / mass - braking)).clamp(0., 29.)
}

fn shelter(r: &Rider, others: &[Rider]) -> f32 {
    others
        .iter()
        .filter(|a| a.finish == 0)
        .map(|a| {
            let gap = a.d - r.d;
            if !(1.5..10.).contains(&gap) {
                return 0.;
            }
            0.38 * (1. - (gap - 1.5) / 8.5) * (1. - (a.x - r.x).abs() / 1.1).max(0.)
        })
        .fold(0., f32::max)
}

impl Race {
    pub fn new(seed: u64) -> Self {
        let mut rng = Random::new(seed);
        let riders = std::array::from_fn(|i| {
            let lane = if i == 0 {
                0.
            } else {
                [-1.85, 0., 1.85][(i - 1) % 3]
            };
            Rider {
                d: if i == 0 {
                    0.
                } else {
                    3.5 + ((i - 1) / 3) as f32 * 3.3 + lane * 0.32
                },
                x: lane,
                speed: 9.,
                energy: 1.,
                watts: 0.,
                cadence: 0.,
                phase: i as f32,
                draft: 0.,
                finish: 0,
                total: 0,
                exhausted: false,
                target: lane,
                pace: 218. + (rng.next_u64() % 64) as f32,
            }
        });
        Self {
            riders,
            stage: 0,
            ticks: 0,
            seed,
        }
    }

    pub fn next(&mut self) {
        if self.stage >= 2 || self.riders[0].finish == 0 {
            return;
        }
        let mut next = Self::new(self.seed);
        next.stage = self.stage + 1;
        for (new, old) in next.riders.iter_mut().zip(self.riders) {
            new.total = old.total;
        }
        *self = next;
    }

    pub fn position(&self) -> usize {
        let me = self.riders[0];
        1 + self.riders[1..]
            .iter()
            .filter(|a| {
                if me.finish > 0 {
                    a.finish < me.finish
                } else {
                    a.d > me.d
                }
            })
            .count()
    }

    pub fn standings(&self) -> [usize; COUNT] {
        let mut order = std::array::from_fn(|i| i);
        order.sort_by_key(|&i| self.riders[i].total);
        order
    }

    pub fn tick(&mut self, input: Input) {
        if self.riders[0].finish > 0 {
            return;
        }
        self.advance(input);
        if self.riders[0].finish > 0 {
            while self.riders.iter().any(|r| r.finish == 0) {
                self.advance(Input::default());
            }
        }
    }

    fn advance(&mut self, input: Input) {
        self.ticks += 1;
        let before = self.riders;
        let length = LENGTH[self.stage];
        let (watts, lane, braking) = input.plan(self);
        for (i, r) in self.riders.iter_mut().enumerate() {
            if r.finish > 0 {
                continue;
            }
            let slope = grade(self.stage, r.d);
            let turn = bend(self.stage, r.d);
            r.draft = shelter(r, &before);
            let brake = i == 0 && braking;
            let effort = if i == 0 {
                watts
            } else {
                r.pace
                    + if length - r.d < 155. {
                        235.
                    } else if slope > 0.04 {
                        32.
                    } else {
                        0.
                    }
            };
            r.watts = effort;
            r.energy = (r.energy
                + DT * if effort > 310. {
                    -(effort - 310.) / 11200.
                } else {
                    0.003 + 0.023 * (1. - effort / 300.).max(0.)
                })
            .clamp(0., 1.);
            if r.energy == 0. {
                r.exhausted = true;
            }
            if r.energy >= 0.2 {
                r.exhausted = false;
            }
            r.speed = velocity(r.speed, effort, slope, r.draft, brake);
            let wet = rain(self.stage, r.d);
            if brake {
                r.speed = (r.speed + wet * 1.35 * DT).min(before[i].speed);
            }
            let steer = if i == 0 {
                ((lane - r.x) * 4.).clamp(-2.35, 2.35)
            } else {
                let target = r.target + 0.28 * (r.d / 69. + i as f32).sin();
                ((target - r.x) * 2.5).clamp(-1.5, 1.5)
            };
            let drift = turn * r.speed * r.speed * (0.23 + wet * 0.09);
            let lateral = (r.x + DT * (steer - drift)).clamp(-3.55, 3.55);
            if !before.iter().enumerate().any(|(j, a)| {
                j != i && a.finish == 0 && (a.d - r.d).abs() < 1.85 && (a.x - lateral).abs() < 0.72
            }) {
                r.x = lateral;
            }
            if r.x.abs() > 3.12 {
                r.speed = (r.speed - 2.6 * DT).max(r.speed.min(4.));
            }
            for a in &before {
                let gap = a.d - r.d;
                if a.finish == 0 && gap > 0. && gap < 2.1 && (a.x - r.x).abs() < 0.72 {
                    r.speed = r.speed.min(a.speed + (gap - 1.85).max(0.) * 2.);
                }
            }
            r.cadence = if effort == 0. {
                0.
            } else {
                (55. + r.speed * 2.3 + effort * 0.032).min(125.)
            };
            r.phase =
                (r.phase + r.cadence * std::f32::consts::TAU * DT / 60.) % std::f32::consts::TAU;
            r.d += r.speed * DT;
            if r.d >= length {
                r.d = length;
                r.finish = self.ticks;
                r.total += r.finish;
            }
        }
    }
}
