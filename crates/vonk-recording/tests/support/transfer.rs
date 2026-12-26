use vonk_event::trace::TraceEntry;
#[path = "game.rs"]
pub mod game;

use game::{Game, ID, SAVE};
use std::path::{Path, PathBuf};
use vonk_recording::{
    replay::{portable::*, *},
    snapshot::portable::*,
    store::*,
    stream::*,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Files {
    pub snapshot: PathBuf,
    pub replay: PathBuf,
}
impl Files {
    pub fn new(dir: &Path) -> Self {
        Self {
            snapshot: dir.join("s1.vonksnap"),
            replay: dir.join("r4.vonkreplay"),
        }
    }
    pub fn bytes(&self) -> Result<[Vec<u8>; 2]> {
        Ok([std::fs::read(&self.snapshot)?, std::fs::read(&self.replay)?])
    }
}
pub fn create(path: Option<&Path>) -> Result<Box<dyn RecordingStore>> {
    let config = path.map_or(StoreConfig::Memory, |p| StoreConfig::Sqlite {
        path: p.into(),
        mode: OpenMode::CreateNew,
    });
    Ok(open_store(config, Limits::default())?)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome(Vec<u8>, Vec<TraceEntry>);

pub fn verify(s: &dyn RecordingStore, head: Revision) -> Result<Outcome> {
    assert_eq!(s.head(ID)?, head);
    let r = s.load_replay(SAVE)?;
    assert_eq!(r.target, Revision(4));
    let exact = ReplayRunner::play::<Game>(s, &r, Some(Revision(1)))?;
    assert_eq!(exact.from, Revision(1));
    assert_eq!(exact.game.hp, 18);
    assert!(exact.game.trace.is_empty());
    let image = s.load_snapshot(ID, Revision(1))?;
    assert_eq!(image.last_tick, 120);
    assert_eq!(exact.game.image(), image.state);
    let full = ReplayRunner::from_start::<Game>(s, &r)?.game;
    let resumed = ReplayRunner::play::<Game>(s, &r, None)?;
    assert_eq!(resumed.from, Revision(1));
    assert_eq!((full.hp, full.counts), (0, [2, 1, 1]));
    assert_eq!(full.trace.last().unwrap().step.tick, 123);
    assert_eq!(resumed.game.image(), full.image());
    assert_eq!(resumed.game.trace, full.trace[1..]);
    assert!(full.effects.is_empty() && resumed.game.effects.is_empty());
    Ok(Outcome(full.image(), full.trace))
}

pub fn write_run(mut store: Box<dyn RecordingStore>, files: &Files) -> Result<Outcome> {
    let s = store.as_mut();
    let game = game::record(s)?;
    let live = Outcome(game.image(), game.trace);
    save_snapshot_path(s, &s.load_snapshot(ID, Revision(1))?, &files.snapshot)?;
    save_replay_path(s, &s.load_replay(SAVE)?, None, &files.replay)?;
    let head = s.append(
        ID,
        Revision(4),
        TickBatch {
            tick: 124,
            events: vec![],
        },
    )?;
    assert_eq!(head, Revision(5));
    assert_eq!(verify(s, head)?, live);
    Ok(live)
}

fn compatible(h: &StreamHeader) -> bool {
    Game::restore(h, None).is_ok()
}

pub fn import_files(s: &mut dyn RecordingStore, files: &Files) -> Result<Outcome> {
    let limits = s.limits();
    let image = load_snapshot_path(&files.snapshot, limits, compatible)?;
    let mut branch = Game::restore(&image.branch(), None)?;
    assert_eq!(branch.hp, 18);
    let mut alternate = InMemoryEventStore::new(limits);
    alternate.create_stream(ID, image.branch())?;
    branch.confirm(&mut alternate, Revision(0), game::hit(121, 5))?;
    assert_eq!(branch.hp, 13);
    assert!(alternate.import_snapshot(image.clone()).is_err());
    let file = load_replay_path(&files.replay, limits, compatible)?;
    assert!(file.embedded_snapshot().is_none());
    let playback = ReplayRunner::from_start::<Game>(&file, file.descriptor())?.game;
    assert!(playback.effects.is_empty());
    s.import_replay(&file, file.descriptor(), None)?;
    s.import_snapshot(image)?;
    let outcome = verify(s, Revision(4))?;
    assert_eq!(outcome, Outcome(playback.image(), playback.trace));
    let [mut snapshot, mut replay] = files.bytes()?;
    snapshot.pop();
    replay.pop();
    assert!(load_snapshot_from(snapshot.as_slice(), limits, compatible).is_err());
    assert!(load_replay_from(replay.as_slice(), limits, compatible).is_err());
    assert_eq!(outcome, verify(s, Revision(4))?);
    assert_eq!(branch.hp, 13);
    Ok(outcome)
}

pub fn restore_run(s: &mut dyn RecordingStore, files: &Files, live: &Outcome) -> Result<()> {
    assert_eq!(&import_files(s, files)?, live);
    Ok(())
}
