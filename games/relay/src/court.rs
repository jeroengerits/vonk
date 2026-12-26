pub const U: i32 = 16;
pub const MID: i32 = 260;
pub const TOP: i32 = 74;
pub const BOTTOM: i32 = 446;
pub const HALF: i32 = 38;
pub const FACE: i32 = 54;
pub const R: i32 = 6;

#[derive(Debug, PartialEq, Eq)]
pub enum Hit {
    None,
    Wall,
    Paddle,
    Goal,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Court {
    pub ball: [i32; 2],
    pub velocity: [i32; 2],
    pub pads: [i32; 2],
    speed: [i32; 2],
    pub score: [u8; 2],
    pub wait: u8,
    pub rally: u32,
}

impl Default for Court {
    fn default() -> Self {
        Self {
            ball: [400 * U, MID * U],
            velocity: [-64, 28],
            pads: [MID * U; 2],
            speed: [0; 2],
            score: [0; 2],
            wait: 90,
            rally: 0,
        }
    }
}

impl Court {
    pub fn cpu(&self, level: u8) -> i8 {
        let distance = 740 * U - self.ball[0];
        let follow = self.velocity[0] > 0 && distance < [285, 450, 700][level as usize] * U;
        let target = if follow {
            self.ball[1] + self.velocity[1] * [0, 4, 9][level as usize]
        } else {
            MID * U
        };
        let delta = target - self.pads[1];
        if delta.abs() < [28, 17, 9][level as usize] * U {
            0
        } else {
            delta.signum() as i8
        }
    }

    pub fn tick(&mut self, movement: [i8; 2]) -> Hit {
        for (i, d) in movement.into_iter().enumerate() {
            let change = (i32::from(d) * 80 - self.speed[i]).clamp(-12, 12);
            self.speed[i] += change;
            self.pads[i] =
                (self.pads[i] + self.speed[i]).clamp((TOP + HALF) * U, (BOTTOM - HALF) * U);
        }
        if self.wait > 0 {
            self.wait -= 1;
            return Hit::None;
        }
        let [dx, dy] = self.velocity;
        let old = self.ball[0];
        self.ball[0] += dx;
        self.ball[1] += dy;
        let mut hit = Hit::None;
        let y = self.ball[1].clamp((TOP + R) * U, (BOTTOM - R) * U);
        if y != self.ball[1] {
            self.ball[1] = 2 * y - self.ball[1];
            self.velocity[1] = -dy;
            hit = Hit::Wall;
        }
        let side = usize::from(dx > 0);
        let face = if side == 0 {
            (FACE + R) * U
        } else {
            (800 - FACE - R) * U
        };
        let sign = dx.signum();
        let offset = self.ball[1] - self.pads[side];
        if (old - face) * sign <= 0
            && (self.ball[0] - face) * sign >= 0
            && offset.abs() <= (HALF + R) * U
        {
            self.ball[0] = 2 * face - self.ball[0];
            self.velocity[0] = -sign * (dx.abs() + 4).min(144);
            self.velocity[1] = (offset / 7 + self.speed[side] / 3).clamp(-108, 108);
            self.rally += 1;
            return Hit::Paddle;
        }
        if self.ball[0] < -R * U || self.ball[0] > (800 + R) * U {
            self.score[1 - side] += 1;
            let total = self.score[0] + self.score[1];
            self.ball = [400 * U, MID * U];
            self.velocity = [
                sign * (64 + i32::from(total) * 3).min(100),
                [28, -35, 39, -24][usize::from(total) % 4],
            ];
            self.wait = 84;
            self.rally = 0;
            return Hit::Goal;
        }
        hit
    }
}

pub struct Tape {
    pub mode: u8,
    pub goal: u8,
    pub frames: vonk_core::session::CommandTape,
}

impl Tape {
    pub fn new(mode: u8, goal: u8) -> Self {
        Self {
            mode,
            goal,
            frames: Default::default(),
        }
    }
    pub fn push(&mut self, input: [i8; 2]) {
        self.frames
            .push((input[0] + 1 + 3 * (input[1] + 1)).cast_unsigned());
    }
    pub fn movement(code: u8) -> [i8; 2] {
        let n = code as i8;
        [n % 3 - 1, n / 3 - 1]
    }
    pub fn bytes(&self) -> Vec<u8> {
        let mut v = b"NR01".to_vec();
        v.extend([self.mode, self.goal]);
        v.extend_from_slice(self.frames.bytes());
        v
    }
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let [
            b'N',
            b'R',
            b'0',
            b'1',
            mode @ 0..=3,
            goal @ (3 | 5 | 9),
            frames @ ..,
        ] = bytes
        else {
            return None;
        };
        if frames.is_empty() || frames.iter().any(|&v| v > 8) {
            return None;
        }
        let tape = Self {
            mode: *mode,
            goal: *goal,
            frames: vonk_core::session::CommandTape::from_bytes(frames),
        };
        tape.try_restore().ok()?;
        Some(tape)
    }
    fn try_restore(&self) -> Result<Court, ()> {
        self.frames.restore(Court::default(), |court, code| {
            if court.score.contains(&self.goal) {
                return Err(());
            }
            court.tick(Self::movement(code));
            Ok(())
        })
    }
    pub fn restore(&self) -> Court {
        self.try_restore()
            .expect("validated tape ends at or before match point")
    }
}
