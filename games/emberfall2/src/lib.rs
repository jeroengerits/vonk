//! Three linked forges share one seed, heat reserve and score.
//!
//! Replay a session by supplying the original seed and one ordered command
//! batch per 60 Hz tick, including empty batches. All coordinates are `(x, y)`
//! measured from the top left, with positive `y` pointing down.
//!
//! ```
//! use emberfall2::{Command, Game};
//!
//! let mut game = Game::new(1);
//! game.tick(&[]);
//! let outcome = game.tick(&[Command::Left, Command::Drop]);
//! assert!(outcome.locked);
//! assert_eq!(game.score(), 10);
//! ```

#![forbid(unsafe_code)]

use vonk_core::{board, random::ShuffleBag};

type Board = [[u8; 9]; 16];
type Cell = (i32, i32);

/// One attempted action on the current cluster.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Command {
    /// Move one column left.
    Left,
    /// Move one column right.
    Right,
    /// Turn clockwise around the cluster's fixed pivot ember.
    Rotate,
    /// Descend one row and restart gravity, locking if the descent is blocked.
    SoftDrop,
    /// Lock at the projected landing immediately.
    Drop,
    /// Spend three heat to suspend automatic descent for four seconds.
    Frost,
    /// Spend six heat to discard the bottom row without scoring.
    Vent,
}

/// The effects of one tick, including the final lock if spawning failed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Whether a cluster joined the board this tick.
    pub locked: bool,
    /// Number of full rows removed by this lock.
    pub cleared: u32,
    /// Whether the session has ended, including on subsequent ticks.
    pub game_over: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Spark = 1,
    Hook,
    Wick,
    Brazier,
    Flare,
    Smoke,
}

impl Shape {
    const SUPPLY: [Self; 6] = [
        Self::Spark,
        Self::Hook,
        Self::Wick,
        Self::Brazier,
        Self::Flare,
        Self::Smoke,
    ];

    fn offsets(self) -> &'static [Cell] {
        match self {
            Self::Spark => &[(0, 0), (1, 0)],
            Self::Hook => &[(0, 0), (1, 0), (0, 1)],
            Self::Wick => &[(-1, 0), (0, 0), (1, 0)],
            Self::Brazier => &[(-1, -1), (1, -1), (-1, 0), (0, 0), (1, 0)],
            Self::Flare => &[(-1, 0), (0, 0), (1, 0), (0, -1), (0, 1)],
            Self::Smoke => &[(-1, -1), (-1, 0), (0, 0), (0, 1), (1, 1)],
        }
    }

    fn spawn(self) -> Cluster {
        let top = self.offsets().iter().map(|&(_, y)| y).min().unwrap_or(0);
        Cluster {
            shape: self,
            x: 4,
            y: -top,
            turns: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cluster {
    shape: Shape,
    x: i32,
    y: i32,
    turns: u8,
}

impl Cluster {
    fn cells(self) -> impl Iterator<Item = Cell> {
        self.shape.offsets().iter().map(move |&(x, y)| {
            let (dx, dy) = match self.turns {
                0 => (x, y),
                1 => (-y, x),
                2 => (-x, -y),
                _ => (y, -x),
            };
            (self.x + dx, self.y + dy)
        })
    }

    fn indices(self) -> impl Iterator<Item = (usize, usize)> {
        self.cells()
            .map(|(x, y)| (y.cast_unsigned() as usize, x.cast_unsigned() as usize))
    }

    fn fits(self, board: &Board) -> bool {
        board::fits(board, self.cells(), &0)
    }

    fn descend(&mut self, board: &Board) -> bool {
        let below = Self {
            y: self.y + 1,
            ..*self
        };
        if !below.fits(board) {
            return false;
        }
        *self = below;
        true
    }

    fn landing(mut self, board: &Board) -> Self {
        while self.descend(board) {}
        self
    }
}

/// A complete session, including gravity progress and the future draw sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    ticks: u64,
    charge: u32,
    frost: u32,
    board: Board,
    active: Option<Cluster>,
    supply: ShuffleBag<Shape, 6>,
    gravity: u32,
    lines: u32,
    score: u64,
}

impl Game {
    /// Starts with an empty kiln and a shuffled supply of six distinct clusters.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut supply = ShuffleBag::new(seed, Shape::SUPPLY);
        Self {
            ticks: 0,
            charge: 3,
            frost: 0,
            board: [[0; 9]; 16],
            active: Some(supply.draw().spawn()),
            supply,
            gravity: 0,
            lines: 0,
            score: 0,
        }
    }

    /// Advances one 60 Hz tick, processing commands in order before gravity.
    ///
    /// The first lock ends the tick. Gravity attempts a descent every 36 ticks
    /// at level one, three ticks sooner per level down to a six-tick minimum.
    /// A blocked descent locks the cluster. Finished games remain frozen.
    pub fn tick(&mut self, commands: &[Command]) -> Outcome {
        let Some(mut cluster) = self.active else {
            return Outcome {
                game_over: true,
                ..Outcome::default()
            };
        };
        self.ticks += 1;
        for command in commands {
            let candidate = match command {
                Command::Frost => {
                    if self.frost == 0 && self.spend("frost", 3) {
                        self.frost = 240;
                    }
                    continue;
                }
                Command::Vent => {
                    let mut shifted = self.board;
                    shifted.copy_within(..15, 1);
                    shifted[0] = [0; 9];
                    if self.board[15] != [0; 9] && cluster.fits(&shifted) && self.spend("vent", 6) {
                        self.board = shifted;
                    }
                    continue;
                }
                Command::Left => Cluster {
                    x: cluster.x - 1,
                    ..cluster
                },
                Command::Right => Cluster {
                    x: cluster.x + 1,
                    ..cluster
                },
                Command::Rotate => Cluster {
                    turns: (cluster.turns + 1) % 4,
                    ..cluster
                },
                Command::SoftDrop => {
                    if !cluster.descend(&self.board) {
                        return self.lock(cluster);
                    }
                    self.gravity = 0;
                    continue;
                }
                Command::Drop => return self.lock(cluster.landing(&self.board)),
            };
            if candidate.fits(&self.board) {
                cluster = candidate;
            }
        }

        if self.frost > 0 {
            self.frost -= 1;
        } else if !commands.contains(&Command::SoftDrop) {
            self.gravity += 1;
        }
        let interval = 36 - 3 * (self.level() - 1).min(10);
        if self.gravity >= interval {
            self.gravity = 0;
            if !cluster.descend(&self.board) {
                return self.lock(cluster);
            }
        }
        self.active = Some(cluster);
        Outcome::default()
    }

    fn spend(&mut self, name: &str, cost: u32) -> bool {
        use vonk_core::{
            ability::{Ability, AbilityState, activate},
            ecs::World,
        };
        let mut world = World::default();
        let kiln = world.spawn().expect("empty ability world");
        let mut state = AbilityState::default();
        state
            .define("heat", self.charge, 6)
            .expect("bounded kiln heat");
        world.insert(kiln, state).expect("new kiln");
        let skill = Ability {
            name: name.into(),
            costs: [("heat".into(), cost)].into(),
            ..Default::default()
        };
        if activate(&mut world, kiln, kiln, &skill).is_err() {
            return false;
        }
        self.charge = world
            .get::<AbilityState>(kiln)
            .and_then(|s| s.base("heat"))
            .expect("defined heat");
        true
    }

    fn lock(&mut self, cluster: Cluster) -> Outcome {
        self.frost = self.frost.saturating_sub(1);
        let stage = self.stage();
        for (row, col) in cluster.indices() {
            self.board[row][col] = cluster.shape as u8;
        }
        let rows = board::compact_rows(&mut self.board, [0; 9], |row| !row.contains(&0));
        let (cleared, pairs) = (rows.removed as u32, rows.adjacent as u32);
        let points = 5 * cluster.shape.offsets().len() as u64
            + 100 * u64::from(cleared)
            + 75 * u64::from(pairs);
        self.score = self.score.saturating_add(points * u64::from(self.level()));
        self.lines = self.lines.saturating_add(cleared);
        self.charge = (self.charge + 1 + cleared).min(6);
        if self.stage() != stage {
            self.board = [[0; 9]; 16];
            for row in 0..self.stage() {
                self.board[15 - row] = [6; 9];
                for x in 0..3 {
                    self.board[15 - row][(row * 3 + x + 2) % 9] = 0;
                }
            }
        }
        self.gravity = 0;
        let next = self.supply.draw().spawn();
        self.active = (!self.won() && next.fits(&self.board)).then_some(next);
        Outcome {
            locked: true,
            cleared,
            game_over: self.is_over(),
        }
    }

    /// Returns settled rows from top to bottom, with zero empty and shape IDs 1–6.
    #[must_use]
    pub const fn board(&self) -> &[[u8; 9]; 16] {
        &self.board
    }

    /// Returns falling cells in board coordinates, or an empty list after game over.
    #[must_use]
    pub fn active(&self) -> Vec<Cell> {
        self.active_cells().map(|(x, y, _)| (x, y)).collect()
    }

    /// Yields falling `(x, y, shape_id)` cells using the same IDs as [`Self::board`].
    pub fn active_cells(&self) -> impl Iterator<Item = (i32, i32, u8)> + use<> {
        self.active
            .into_iter()
            .flat_map(|c| c.cells().map(move |(x, y)| (x, y, c.shape as u8)))
    }

    /// Projects the cells that an immediate [`Command::Drop`] would lock.
    #[must_use]
    pub fn landing(&self) -> Vec<Cell> {
        self.landing_cells().collect()
    }

    /// Yields the projected drop coordinates without allocating a list.
    pub fn landing_cells(&self) -> impl Iterator<Item = Cell> + use<> {
        self.active
            .map(|c| c.landing(&self.board))
            .into_iter()
            .flat_map(Cluster::cells)
    }

    /// Returns the next cluster relative to its top-left bounding corner.
    #[must_use]
    pub fn preview(&self) -> Vec<Cell> {
        self.preview_cells().map(|(x, y, _)| (x, y)).collect()
    }

    /// Yields `(x, y, shape_id)` relative to the next cluster's top-left corner.
    pub fn preview_cells(&self) -> impl Iterator<Item = (i32, i32, u8)> + use<> {
        let next = self.supply.peek().spawn();
        let left = next.cells().map(|(x, _)| x).min().unwrap_or(0);
        next.cells()
            .map(move |(x, y)| (x - left, y, next.shape as u8))
    }

    /// Returns the cumulative score, saturating at [`u64::MAX`].
    ///
    /// Each lock earns five points per cell, 100 per cleared row and 75 per
    /// adjacent pair of cleared rows, all multiplied by the pre-lock level.
    #[must_use]
    pub const fn score(&self) -> u64 {
        self.score
    }

    /// Returns the level, starting at one and increasing every five cleared rows.
    #[must_use]
    pub const fn level(&self) -> u32 {
        1 + self.lines / 5
    }

    /// Returns the total number of rows removed, saturating at [`u32::MAX`].
    #[must_use]
    pub const fn lines(&self) -> u32 {
        self.lines
    }

    /// Zero-based forge, advancing after five and ten cumulative clears.
    #[must_use]
    pub fn stage(&self) -> usize {
        (self.lines / 5).min(2) as usize
    }

    /// A final multi-clear may carry the score beyond the fifteen-row goal.
    #[must_use]
    pub const fn won(&self) -> bool {
        self.lines >= 15
    }

    /// Heat available for casts, capped at six.
    #[must_use]
    pub const fn charge(&self) -> u32 {
        self.charge
    }

    /// Remaining ticks of suspended gravity.
    #[must_use]
    pub const fn frost(&self) -> u32 {
        self.frost
    }

    /// Simulation time shared by live and recorded effects.
    #[must_use]
    pub const fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Reports a blocked spawn or a completed campaign.
    #[must_use]
    pub const fn is_over(&self) -> bool {
        self.active.is_none()
    }
}
