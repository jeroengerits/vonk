use crate::Simulation;
use std::collections::VecDeque;

/// A deterministic simulation with independent, comparable world images.
///
/// Capture all future-affecting state at tick boundaries, including allocator
/// order, random streams and queued effects. Keep external I/O out of ticks:
/// replay can execute the same command more than once.
pub trait Checkpointed: Simulation {
    /// Owned value with stable equality across equivalent worlds.
    type Image: Clone + PartialEq;
    /// Captures a complete image without sharing mutable state with the game.
    fn capture(game: &Self::Game) -> Self::Image;
    /// Rebuilds an isolated world, rejecting inconsistent images or tick numbers.
    fn restore(tick: usize, image: &Self::Image) -> Option<Self::Game>;
}

/// World state after `tick` completed batches, with zero denoting the initial world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint<I> {
    /// Initial simulation seed.
    pub seed: u64,
    /// Number of completed ticks.
    pub tick: usize,
    /// Simulation-specific world state.
    pub image: I,
}

/// A rejected operation leaves the active game and retained history unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RollbackError {
    /// Boundary unavailable, or no retained batch for a correction.
    OutsideWindow,
    /// The authority belongs to a different seed.
    WrongSeed,
    /// The image failed restoration or did not round-trip exactly.
    InvalidImage,
    /// A command batch exceeds the simulation limit or the tick counter overflowed.
    Capacity,
    /// Live input or a replay suffix would advance a finished game.
    Finished,
}
impl std::fmt::Display for RollbackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::OutsideWindow => "tick outside rollback window",
            Self::WrongSeed => "checkpoint seed mismatch",
            Self::InvalidImage => "invalid world checkpoint",
            Self::Capacity => "command or tick limit exceeded",
            Self::Finished => "tick after simulation finished",
        })
    }
}
impl std::error::Error for RollbackError {}

struct Frame<S: Checkpointed> {
    commands: Vec<S::Command>,
    after: Checkpoint<S::Image>,
}

/// Bounded in-memory history of ordered command batches and world snapshots.
///
/// Batch one moves the initial world to boundary one. Replay returns new
/// outcomes in tick order; replace speculative outcomes for that suffix.
/// The host must confirm irreversible effects separately.
pub struct Rollback<S: Checkpointed> {
    game: S::Game,
    base: Checkpoint<S::Image>,
    frames: VecDeque<Frame<S>>,
    window: usize,
}

impl<S: Checkpointed> Rollback<S>
where
    S::Command: Clone,
{
    /// Starts from `seed`, retaining at most `window` batches and one extra baseline.
    pub fn new(seed: u64, window: usize) -> Self {
        let game = S::start(seed);
        let base = Checkpoint {
            seed,
            tick: 0,
            image: S::capture(&game),
        };
        Self {
            game,
            base,
            frames: VecDeque::new(),
            window,
        }
    }

    /// Borrows the current world. Restoring a world may invalidate live handles.
    pub fn game(&self) -> &S::Game {
        &self.game
    }

    /// Returns the latest completed boundary, even with no history.
    pub fn current(&self) -> &Checkpoint<S::Image> {
        self.frames.back().map_or(&self.base, |f| &f.after)
    }

    /// Looks up a retained boundary by absolute tick number.
    pub fn checkpoint(&self, tick: usize) -> Option<&Checkpoint<S::Image>> {
        match tick.checked_sub(self.base.tick)? {
            0 => Some(&self.base),
            n => self.frames.get(n - 1).map(|f| &f.after),
        }
    }

    /// Advances one tick and captures the resulting state, including for empty input.
    ///
    /// # Errors
    /// Rejects finished games, batches wider than [`Simulation::COMMANDS`] and tick overflow.
    pub fn tick(&mut self, commands: &[S::Command]) -> Result<S::Outcome, RollbackError> {
        if S::finished(&self.game) {
            return Err(RollbackError::Finished);
        }
        if commands.len() > usize::from(S::COMMANDS) {
            return Err(RollbackError::Capacity);
        }
        let tick = self
            .current()
            .tick
            .checked_add(1)
            .ok_or(RollbackError::Capacity)?;
        let outcome = S::tick(&mut self.game, commands);
        let after = Checkpoint {
            seed: self.base.seed,
            tick,
            image: S::capture(&self.game),
        };
        if self.window == 0 {
            self.base = after;
        } else {
            if self.frames.len() == self.window
                && let Some(old) = self.frames.pop_front()
            {
                self.base = old.after;
            }
            self.frames.push_back(Frame {
                commands: commands.to_vec(),
                after,
            });
        }
        Ok(outcome)
    }

    fn rebuild(point: &Checkpoint<S::Image>) -> Result<S::Game, RollbackError> {
        let game = S::restore(point.tick, &point.image).ok_or(RollbackError::InvalidImage)?;
        if S::capture(&game) != point.image {
            return Err(RollbackError::InvalidImage);
        }
        Ok(game)
    }

    /// Restores a boundary and discards all later commands to start a new branch.
    ///
    /// # Errors
    /// Rejects unavailable boundaries and invalid snapshots.
    pub fn restore(&mut self, tick: usize) -> Result<(), RollbackError> {
        let point = self.checkpoint(tick).ok_or(RollbackError::OutsideWindow)?;
        self.game = Self::rebuild(point)?;
        self.frames.truncate(tick - self.base.tick);
        Ok(())
    }

    /// Restores `tick` and re-executes all later batches up to the current head.
    ///
    /// # Errors
    /// Rejects unavailable or invalid boundaries and ticks after a terminal state.
    pub fn replay(&mut self, tick: usize) -> Result<Vec<S::Outcome>, RollbackError> {
        self.resimulate(tick, None, None)
    }

    /// Replaces the entire one-based batch at `tick` and replays through the head.
    ///
    /// # Errors
    /// Rejects unavailable batches, invalid snapshots, excessive command counts
    /// and replacements that finish the game before the retained suffix ends.
    pub fn correct(
        &mut self,
        tick: usize,
        commands: &[S::Command],
    ) -> Result<Vec<S::Outcome>, RollbackError> {
        if tick <= self.base.tick || tick > self.current().tick {
            return Err(RollbackError::OutsideWindow);
        }
        self.resimulate(tick - 1, None, Some(commands))
    }

    /// Installs an authoritative boundary and replays only unconfirmed later commands.
    ///
    /// Successful reconciliation discards earlier history so an old prediction
    /// cannot overwrite confirmed state. Validate stream identity and rules at
    /// the transport boundary before supplying an image.
    ///
    /// # Errors
    /// Rejects seed mismatches, unavailable boundaries, invalid images and
    /// authoritative states that finish before the retained suffix ends.
    pub fn reconcile(
        &mut self,
        authority: &Checkpoint<S::Image>,
    ) -> Result<Vec<S::Outcome>, RollbackError> {
        if authority.seed != self.base.seed {
            return Err(RollbackError::WrongSeed);
        }
        self.resimulate(authority.tick, Some(authority), None)
    }

    fn resimulate(
        &mut self,
        tick: usize,
        authority: Option<&Checkpoint<S::Image>>,
        first: Option<&[S::Command]>,
    ) -> Result<Vec<S::Outcome>, RollbackError> {
        let local = self.checkpoint(tick).ok_or(RollbackError::OutsideWindow)?;
        let point = authority.unwrap_or(local);
        let offset = tick - self.base.tick;
        let mut candidate = Self {
            game: Self::rebuild(point)?,
            base: point.clone(),
            frames: VecDeque::new(),
            window: self.window,
        };
        let mut outcomes = Vec::with_capacity(self.frames.len() - offset);
        for (i, frame) in self.frames.range(offset..).enumerate() {
            let commands = if i == 0 {
                first.unwrap_or(&frame.commands)
            } else {
                &frame.commands
            };
            outcomes.push(candidate.tick(commands)?);
        }
        if authority.is_some() {
            *self = candidate;
        } else {
            self.frames.truncate(offset);
            self.frames.append(&mut candidate.frames);
            self.game = candidate.game;
        }
        Ok(outcomes)
    }
}
