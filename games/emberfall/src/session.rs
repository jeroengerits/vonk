use emberfall::{Command, Game, Outcome};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
};
use vonk_core::{
    event::{
        replay::{Replay, portable},
        store::{InMemoryEventStore, Limits, StoreError},
        stream::{
            Revision, StoredEvent, StreamAppender, StreamHeader, StreamId, StreamReader, TickBatch,
        },
    },
    serialization,
};

const STREAM: StreamId = StreamId(1);
const SAVE: u64 = 1;
const COMMANDS: u64 = u64::from_le_bytes(*b"EFINPUT1");
const MAX_COMMANDS: usize = 64;
const TICK_RATE: u32 = 60;
const MAX_TICKS: usize = 2 * 3600 * TICK_RATE as usize;

fn limits() -> Limits {
    Limits {
        streams: 1,
        batches: MAX_TICKS,
        events: MAX_TICKS,
        payload: MAX_COMMANDS,
        snapshots: 0,
        replays: 1,
        ..Limits::default()
    }
}

fn header(seed: u64) -> StreamHeader {
    StreamHeader {
        game: u64::from_le_bytes(*b"EMBERFLL"),
        rules: 1,
        tick_rate: TICK_RATE,
        state_version: 1,
        seed,
        config: COMMANDS.to_le_bytes().to_vec(),
        initial: Vec::new(),
    }
}

fn encode(command: &Command) -> u8 {
    match command {
        Command::Left => 1,
        Command::Right => 2,
        Command::Rotate => 3,
        Command::SoftDrop => 4,
        Command::Drop => 5,
    }
}

fn decode(events: &[StoredEvent]) -> Result<Vec<Command>, StoreError> {
    let event = match events {
        [] => return Ok(Vec::new()),
        [event] => event,
        _ => return Err(StoreError::Corrupt),
    };
    if event.schema != COMMANDS || event.version != 1 || event.phase != 0 {
        return Err(StoreError::Incompatible);
    }
    if event.payload.is_empty() || event.payload.len() > MAX_COMMANDS {
        return Err(StoreError::Corrupt);
    }
    event
        .payload
        .iter()
        .map(|byte| match byte {
            1 => Ok(Command::Left),
            2 => Ok(Command::Right),
            3 => Ok(Command::Rotate),
            4 => Ok(Command::SoftDrop),
            5 => Ok(Command::Drop),
            _ => Err(StoreError::Corrupt),
        })
        .collect()
}

fn read_inputs(
    source: &dyn StreamReader,
    replay: &Replay,
    mut accept: impl FnMut(Vec<Command>) -> Result<(), StoreError>,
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
            accept(decode(&batch.events)?)?;
            at.0 += 1;
        }
    }
    Ok(())
}

pub(super) struct Session {
    game: Game,
    journal: InMemoryEventStore,
}

impl Session {
    pub(super) fn new(seed: u64) -> Result<Self, StoreError> {
        Self::with_limits(seed, limits())
    }

    pub(super) fn with_limits(seed: u64, limits: Limits) -> Result<Self, StoreError> {
        let mut journal = InMemoryEventStore::new(limits);
        journal.create_stream(STREAM, header(seed))?;
        Ok(Self {
            game: Game::new(seed),
            journal,
        })
    }

    pub(super) fn game(&self) -> &Game {
        &self.game
    }

    pub(super) fn tick(&mut self, commands: &[Command]) -> Result<Outcome, StoreError> {
        if self.game.is_over() {
            return Err(StoreError::Invalid("tick after game over"));
        }
        if commands.len() > MAX_COMMANDS {
            return Err(StoreError::Capacity);
        }
        let head = self.journal.head(STREAM)?;
        let events = if commands.is_empty() {
            Vec::new()
        } else {
            vec![StoredEvent {
                phase: 0,
                schema: COMMANDS,
                version: 1,
                payload: commands.iter().map(encode).collect(),
            }]
        };
        let batch = TickBatch {
            tick: head.0,
            events,
        };
        self.journal
            .append(STREAM, head, batch)
            .map_err(|e| e.reason)?;
        Ok(self.game.tick(commands))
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

    pub(super) fn save(&self, path: &Path) -> Result<(), StoreError> {
        portable::save_replay_path(&self.journal, &self.descriptor()?, None, path)
    }

    pub(super) fn load(path: &Path) -> Result<Self, StoreError> {
        let file = portable::load_replay_path(path, limits(), |h| h == &header(h.seed))?;
        let replay = file.descriptor();
        let mut staged = Self::new(replay.header.seed)?;
        read_inputs(&file, replay, |commands| staged.tick(&commands).map(|_| ()))?;
        if staged.descriptor()? != *replay {
            return Err(StoreError::Corrupt);
        }
        Ok(staged)
    }

    pub(super) fn replay(&self) -> Result<Playback, StoreError> {
        let replay = self.descriptor()?;
        let count = usize::try_from(replay.target.0).map_err(|_| StoreError::Capacity)?;
        let mut ticks = Vec::new();
        ticks
            .try_reserve_exact(count)
            .map_err(|_| StoreError::Capacity)?;
        read_inputs(&self.journal, &replay, |commands| {
            ticks.push(commands);
            Ok(())
        })?;
        Ok(Playback {
            game: Game::new(replay.header.seed),
            ticks: ticks.into_iter(),
        })
    }
}

pub(super) struct Playback {
    game: Game,
    ticks: std::vec::IntoIter<Vec<Command>>,
}

impl Playback {
    pub(super) fn game(&self) -> &Game {
        &self.game
    }

    pub(super) fn step(&mut self) -> bool {
        let Some(commands) = self.ticks.next() else {
            return false;
        };
        self.game.tick(&commands);
        true
    }
}

const BEST: [u8; 4] = *b"EFBT";
const SCORE_BYTES: usize = size_of::<u64>();
const SCORE_FRAME_BYTES: u64 = 16 + SCORE_BYTES as u64;

fn read_best(path: &Path) -> io::Result<Option<u64>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    file.take(SCORE_FRAME_BYTES + 1).read_to_end(&mut bytes)?;
    let payload = serialization::decode(&bytes, BEST, SCORE_BYTES)
        .and_then(|frame| frame.upgrade(1, &[], SCORE_BYTES))
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let score = payload
        .as_ref()
        .try_into()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid best score length"))?;
    Ok(Some(u64::from_le_bytes(score)))
}

pub(super) fn load_best(path: &Path) -> io::Result<u64> {
    Ok(read_best(path)?.unwrap_or(0))
}

pub(super) fn save_best(path: &Path, score: u64) -> io::Result<()> {
    let mut lock_path = path.as_os_str().to_owned();
    lock_path.push(".lock");
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)?;
    lock.try_lock()?;
    if read_best(path)?.is_some_and(|best| score <= best) {
        return Ok(());
    }
    let bytes = serialization::encode(BEST, 1, &score.to_le_bytes(), SCORE_BYTES)
        .map_err(io::Error::other)?;
    let (staging, mut file) = score_file(path)?;
    let result = (|| {
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&staging, path)
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(staging);
        return Err(error);
    }
    #[cfg(unix)]
    {
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        File::open(dir)?.sync_all()?;
    }
    Ok(())
}

fn score_file(path: &Path) -> io::Result<(std::path::PathBuf, File)> {
    for index in 0..128 {
        let mut staging = path.as_os_str().to_owned();
        staging.push(format!(".tmp.{index}"));
        match File::create_new(&staging) {
            Ok(file) => return Ok((staging.into(), file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free score staging path",
    ))
}
