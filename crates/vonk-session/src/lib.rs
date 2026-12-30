//! Record deterministic simulations as one ordered byte-command batch per tick.
//!
//! Empty ticks advance time. Replay starts from the original seed and runs
//! independently of the live simulation. A changed rule or codec needs a new
//! version so saves with different semantics are rejected.
//!
//! Use `CommandTape` for a cursor over individual bytes. Use `Session` when
//! empty ticks and multiple commands in one tick must survive playback.
//!
//! ```
//! use vonk_session::{Session, Simulation};
//!
//! struct Counter;
//!
//! impl Simulation for Counter {
//!     type Game = u64;
//!     type Command = u8;
//!     type Outcome = ();
//!     const GAME: u64 = 10;
//!     const SCHEMA: u64 = 11;
//!
//!     fn start(seed: u64) -> u64 { seed }
//!     fn encode(command: &u8) -> u8 { *command }
//!     fn decode(byte: u8) -> Option<u8> { Some(byte) }
//!     fn tick(value: &mut u64, commands: &[u8]) {
//!         *value += commands.len() as u64;
//!     }
//! }
//!
//! let mut run = Session::<Counter>::new(7)?;
//! run.tick(&[1, 2])?;
//! assert_eq!(*run.game(), 9);
//! # Ok::<(), vonk_recording::store::StoreError>(())
//! ```
#![forbid(unsafe_code)]

#[cfg(feature = "multiplayer")]
pub mod multiplayer;
mod rollback;
pub use rollback::{Checkpoint, Checkpointed, Rollback, RollbackError};
use std::path::Path;
use vonk_recording::{
    replay::{Replay, portable},
    store::{InMemoryEventStore, Limits, StoreError},
    stream::{
        Revision, StoredEvent, StreamAppender, StreamHeader, StreamId, StreamReader, TickBatch,
    },
};
const STREAM: StreamId = StreamId(1);
const SAVE: u64 = 1;

/// A compact recording with exactly one encoded command per tick.
/// The caller owns the file header, command mapping and game rules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandTape {
    bytes: Vec<u8>,
    position: usize,
}

impl CommandTape {
    /// Copies a recording with the cursor at the first command.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes.to_vec(),
            position: 0,
        }
    }
    /// Appends a command without moving the playback cursor.
    pub fn push(&mut self, code: u8) {
        self.bytes.push(code);
    }
    /// Returns all command bytes, including already played commands.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Counts all command bytes, including those already consumed.
    pub fn len(&self) -> usize {
        self.bytes.len()
    }
    /// Returns `true` when the recording contains no commands.
    ///
    /// Use [`Self::remaining`] to check whether playback has finished.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_session::CommandTape;
    ///
    /// let mut tape = CommandTape::from_bytes(&[7]);
    /// assert_eq!(tape.step(), Some(7));
    /// assert_eq!(tape.remaining(), 0);
    /// assert!(!tape.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
    /// Starts playback from the beginning.
    pub fn rewind(&mut self) {
        self.position = 0;
    }
    /// Consumes one command or returns `None` at the end.
    pub fn step(&mut self) -> Option<u8> {
        let code = *self.bytes.get(self.position)?;
        self.position += 1;
        Some(code)
    }
    /// Counts commands that playback has yet to consume.
    pub fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }
    /// Applies the complete recording independently of the playback cursor.
    ///
    /// # Errors
    /// Returns the first rejection from the game's decoder or transition rules.
    pub fn restore<G, E>(
        &self,
        mut game: G,
        mut apply: impl FnMut(&mut G, u8) -> Result<(), E>,
    ) -> Result<G, E> {
        for &code in &self.bytes {
            apply(&mut game, code)?;
        }
        Ok(game)
    }
}

/// Game rules and a reversible one-byte command codec.
pub trait Simulation {
    /// Mutable simulation state.
    type Game;
    /// One ordered action.
    type Command;
    /// Feedback returned by a live tick.
    type Outcome;
    /// Stable game identifier.
    const GAME: u64;
    /// Stable command schema identifier.
    const SCHEMA: u64;
    /// Compatibility version for game rules.
    const RULES: u32 = 1;
    /// Recorded updates per second.
    const RATE: u32 = 60;
    /// Maximum batch width.
    const COMMANDS: u8 = 64;
    /// Default maximum number of recorded ticks.
    const TICKS: usize = 432_000;
    /// Recreates the initial state.
    fn start(seed: u64) -> Self::Game;
    /// Produces a stable code for each command.
    fn encode(command: &Self::Command) -> u8;
    /// Inverts [`Self::encode`], returning `None` for unknown commands.
    fn decode(code: u8) -> Option<Self::Command>;
    /// Advances exactly one tick, including when `commands` is empty.
    fn tick(game: &mut Self::Game, commands: &[Self::Command]) -> Self::Outcome;
    /// Rejects further input once the simulation has ended.
    fn finished(_game: &Self::Game) -> bool {
        false
    }
}

fn header<S: Simulation>(seed: u64) -> StreamHeader {
    StreamHeader {
        game: S::GAME,
        rules: S::RULES,
        tick_rate: S::RATE,
        state_version: 1,
        seed,
        config: S::SCHEMA.to_le_bytes().to_vec(),
        initial: Vec::new(),
    }
}
fn limits<S: Simulation>() -> Limits {
    Limits {
        streams: 1,
        batches: S::TICKS,
        events: S::TICKS,
        payload: usize::from(S::COMMANDS).max(size_of::<u64>()),
        snapshots: 0,
        replays: 1,
        ..Limits::default()
    }
}

fn read_inputs<S: Simulation>(
    source: &dyn StreamReader,
    replay: &Replay,
    mut accept: impl FnMut(Vec<S::Command>) -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    if replay.stream_id != STREAM || replay.replay_id != SAVE {
        return Err(StoreError::Incompatible);
    }
    let mut at = Revision(0);
    while at < replay.target {
        let page = replay.read_range(source, at, replay.target)?;
        if page.batches.is_empty() {
            return Err(StoreError::Corrupt);
        }
        for batch in page.batches {
            if batch.tick != at.0 {
                return Err(StoreError::CorruptBatch(STREAM, at));
            }
            let commands = match batch.events.as_slice() {
                [] => Vec::new(),
                [event] => {
                    if event.schema != S::SCHEMA || event.version != 1 || event.phase != 0 {
                        return Err(StoreError::Incompatible);
                    }
                    if event.payload.is_empty() || event.payload.len() > usize::from(S::COMMANDS) {
                        return Err(StoreError::Corrupt);
                    }
                    event
                        .payload
                        .iter()
                        .map(|&b| S::decode(b).ok_or(StoreError::Corrupt))
                        .collect::<Result<_, _>>()?
                }
                _ => return Err(StoreError::Corrupt),
            };
            accept(commands)?;
            at.0 += 1;
        }
    }
    Ok(())
}

/// A live game with an append-only input journal.
pub struct Session<S: Simulation> {
    game: S::Game,
    journal: InMemoryEventStore,
}
impl<S: Simulation> Session<S> {
    /// Starts recording with the simulation's declared limits.
    ///
    /// # Errors
    /// Returns store errors for invalid metadata or insufficient capacity.
    pub fn new(seed: u64) -> Result<Self, StoreError> {
        Self::with_limits(seed, limits::<S>())
    }

    /// Starts with explicit journal bounds. Loading still uses the simulation defaults.
    ///
    /// # Errors
    /// Returns errors creating the stream under the supplied limits.
    pub fn with_limits(seed: u64, limits: Limits) -> Result<Self, StoreError> {
        let mut journal = InMemoryEventStore::new(limits);
        journal.create_stream(STREAM, header::<S>(seed))?;
        Ok(Self {
            game: S::start(seed),
            journal,
        })
    }
    /// Borrows the current state without permitting unrecorded changes.
    pub fn game(&self) -> &S::Game {
        &self.game
    }
    /// Records the batch before advancing the game.
    ///
    /// # Errors
    /// Rejects oversized batches, ticks after completion and failed journal appends.
    pub fn tick(&mut self, commands: &[S::Command]) -> Result<S::Outcome, StoreError> {
        if S::finished(&self.game) {
            return Err(StoreError::Invalid("tick after simulation finished"));
        }
        if commands.len() > usize::from(S::COMMANDS) {
            return Err(StoreError::Capacity);
        }
        let head = self.journal.head(STREAM)?;
        let events = if commands.is_empty() {
            Vec::new()
        } else {
            vec![StoredEvent {
                phase: 0,
                schema: S::SCHEMA,
                version: 1,
                payload: commands.iter().map(S::encode).collect(),
            }]
        };
        self.journal
            .append(
                STREAM,
                head,
                TickBatch {
                    tick: head.0,
                    events,
                },
            )
            .map_err(|e| e.reason)?;
        Ok(S::tick(&mut self.game, commands))
    }
    fn descriptor(&self) -> Result<Replay, StoreError> {
        let target = self.journal.head(STREAM)?;
        Ok(Replay {
            replay_id: SAVE,
            stream_id: STREAM,
            target,
            prefix: self.journal.prefix(STREAM, target)?,
            header: self.journal.header(STREAM)?,
        })
    }
    /// Writes a portable replay using staged file replacement.
    ///
    /// # Errors
    /// Propagates journal and file errors.
    pub fn save(&self, path: &Path) -> Result<(), StoreError> {
        portable::save_replay_path(&self.journal, &self.descriptor()?, None, path)
    }
    /// Reconstructs a fresh session and checks its complete descriptor.
    ///
    /// # Errors
    /// Rejects unreadable, incompatible, invalid or over-capacity recordings.
    pub fn load(path: &Path) -> Result<Self, StoreError> {
        let file = portable::load_replay_path(path, limits::<S>(), |h| h == &header::<S>(h.seed))?;
        let replay = file.descriptor();
        let mut staged = Self::new(replay.header.seed)?;
        read_inputs::<S>(&file, replay, |commands| staged.tick(&commands).map(|_| ()))?;
        if staged.descriptor()? != *replay {
            return Err(StoreError::Corrupt);
        }
        Ok(staged)
    }
    /// Builds independent playback at tick zero.
    ///
    /// # Errors
    /// Returns errors reading, decoding or reserving space for the journal.
    pub fn replay(&self) -> Result<Playback<S>, StoreError> {
        let replay = self.descriptor()?;
        let count = usize::try_from(replay.target.0).map_err(|_| StoreError::Capacity)?;
        let mut lengths = Vec::new();
        let mut inputs = Vec::new();
        lengths
            .try_reserve_exact(count)
            .map_err(|_| StoreError::Capacity)?;
        read_inputs::<S>(&self.journal, &replay, |commands| {
            lengths.push(u8::try_from(commands.len()).map_err(|_| StoreError::Capacity)?);
            inputs
                .try_reserve(commands.len())
                .map_err(|_| StoreError::Capacity)?;
            inputs.extend(commands);
            Ok(())
        })?;
        Ok(Playback {
            seed: replay.header.seed,
            game: S::start(replay.header.seed),
            lengths,
            inputs,
            tick: 0,
            offset: 0,
        })
    }
}

/// An owned recording cursor with its own simulation state.
pub struct Playback<S: Simulation> {
    seed: u64,
    game: S::Game,
    lengths: Vec<u8>,
    inputs: Vec<S::Command>,
    tick: usize,
    offset: usize,
}
impl<S: Simulation> Playback<S> {
    /// Original seed and ordered batches, including empty ticks, independent of cursor position.
    pub fn recording(&self) -> (u64, impl Iterator<Item = &[S::Command]>) {
        let mut offset = 0;
        (
            self.seed,
            self.lengths.iter().map(move |&n| {
                let start = offset;
                offset += usize::from(n);
                &self.inputs[start..offset]
            }),
        )
    }
    /// Restarts from the recorded seed without rereading the journal.
    pub fn rewind(&mut self) {
        self.game = S::start(self.seed);
        self.offset = 0;
        self.tick = 0;
    }
    /// The next batch, including an empty slice for an idle tick.
    pub fn pending(&self) -> Option<&[S::Command]> {
        let n = usize::from(*self.lengths.get(self.tick)?);
        Some(&self.inputs[self.offset..self.offset + n])
    }
    /// Borrows the reproduced state.
    pub fn game(&self) -> &S::Game {
        &self.game
    }
    /// Returns completed and total tick counts.
    pub fn progress(&self) -> (usize, usize) {
        (self.tick, self.lengths.len())
    }
    /// Applies one recorded batch, returning false at the end.
    pub fn step(&mut self) -> bool {
        let Some(&len) = self.lengths.get(self.tick) else {
            return false;
        };
        let end = self.offset + usize::from(len);
        S::tick(&mut self.game, &self.inputs[self.offset..end]);
        self.offset = end;
        self.tick += 1;
        true
    }
}
