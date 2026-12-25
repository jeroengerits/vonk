use super::{ALLOCATOR, game::Game, history::measure};
use stats_alloc::Region;
use std::{
    io::{Read, Write},
    time::Instant,
};
use vonk_event::{
    replay::{portable::*, *},
    snapshot::{Snapshot, portable::*},
    store::RecordingStore,
};

struct Sample<T> {
    io: T,
    region: Region<'static, std::alloc::System>,
    peak: usize,
}
impl<T> Sample<T> {
    fn new(io: T) -> Self {
        Self {
            io,
            region: Region::new(ALLOCATOR),
            peak: 0,
        }
    }
    fn observe(&mut self) {
        let change = self.region.change();
        self.peak = self.peak.max(
            change
                .bytes_allocated
                .saturating_sub(change.bytes_deallocated),
        );
    }
}
impl<T: Read> Read for Sample<T> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.observe();
        self.io.read(buf)
    }
}
impl<T: Write> Write for Sample<T> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.observe();
        self.io.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.io.flush()
    }
}
pub(super) fn run(label: &str, store: &dyn RecordingStore, r: &Replay, image: &Snapshot) {
    let limits = store.limits();
    let mut snap = Vec::new();
    save_snapshot_to(store, image, &mut snap).unwrap();
    let snap_save = measure(10, || {
        save_snapshot_to(store, image, std::io::sink()).unwrap()
    });
    let snap_load = measure(10, || {
        load_snapshot_from(snap.as_slice(), limits, |_| true).unwrap()
    });
    let mut bytes = Vec::new();
    save_replay_to(store, r, Some(image), &mut bytes).unwrap();
    let save = measure(5, || {
        save_replay_to(store, r, Some(image), std::io::sink()).unwrap()
    });
    let load = measure(5, || {
        load_replay_from(bytes.as_slice(), limits, |_| true).unwrap()
    });
    let mut output = Sample::new(std::io::sink());
    save_replay_to(store, r, Some(image), &mut output).unwrap();
    let mut input = Sample::new(bytes.as_slice());
    let loaded = load_replay_from(&mut input, limits, |_| true).unwrap();
    input.observe();
    let seek = measure(5, || {
        ReplayRunner::play::<Game>(&loaded, loaded.descriptor(), None).unwrap()
    });
    let mut file = tempfile::tempfile().unwrap();
    let mut sync = 0;
    for _ in 0..5 {
        file.write_all(&bytes).unwrap();
        let start = Instant::now();
        file.sync_all().unwrap();
        sync += start.elapsed().as_nanos();
    }
    println!(
        "portable {label} ticks={} snapshot_bytes={} snapshot_save_ns={snap_save} snapshot_load_ns={snap_load} replay_bytes={} encode_ns={save} decode_ns={load} seek_ns={seek} sync_ns={} encode_peak={} decode_peak={}",
        r.target.0,
        snap.len(),
        bytes.len(),
        sync / 5,
        output.peak,
        input.peak
    );
}
