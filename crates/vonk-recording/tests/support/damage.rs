use vonk_recording::{replay::*, snapshot::*, store::*, stream::*};

pub struct Counter(pub u8);

impl GameDriver for Counter {
    fn supports(version: u32) -> bool {
        version == 1
    }

    fn restore(h: &StreamHeader, at: Option<&Snapshot>) -> Result<Self, DriverError> {
        if h.game != 1
            || h.rules != 1
            || !Self::supports(at.map_or(h.state_version, |s| s.state_version))
        {
            return Err(DriverError::Incompatible);
        }
        match at.map_or(h.initial.as_slice(), |s| &s.state) {
            [hp] => Ok(Self(*hp)),
            _ => Err(DriverError::InvalidState),
        }
    }

    fn tick(&mut self, b: &TickBatch, mode: ExecutionMode) -> Result<(), DriverError> {
        assert_eq!(mode, ExecutionMode::Replay);
        for (index, event) in b.events.iter().enumerate() {
            if event.schema != 1 || event.version != 1 || event.payload.len() != 1 {
                return Err(DriverError::Decode { index });
            }
            self.0 = self.0.saturating_sub(event.payload[0]);
        }
        Ok(())
    }
}

pub const ID: StreamId = StreamId(7);
pub const ZERO: Revision = Revision(0);
pub const END: Revision = Revision(1);

pub fn header() -> StreamHeader {
    StreamHeader {
        game: 1,
        rules: 1,
        tick_rate: 60,
        state_version: 1,
        seed: 7,
        config: vec![],
        initial: vec![3],
    }
}

pub fn batch() -> TickBatch {
    TickBatch {
        tick: 1,
        events: vec![StoredEvent {
            phase: 1,
            schema: 1,
            version: 1,
            payload: vec![2],
        }],
    }
}

pub fn empty() -> InMemoryEventStore {
    let mut s = InMemoryEventStore::new(Limits::default());
    s.create_stream(ID, header()).unwrap();
    s
}

pub fn written() -> InMemoryEventStore {
    let mut s = empty();
    s.append(ID, ZERO, batch()).unwrap();
    s
}

pub fn recorded() -> InMemoryEventStore {
    let mut s = written();
    let snap = Snapshot::capture(&s, ID, END, 1, vec![1]).unwrap();
    s.save_snapshot(snap).unwrap();
    s.save_replay(1, ID, END).unwrap();
    s
}
