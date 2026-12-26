use vonk_event::{
    Producer, Sequence,
    dispatcher::{Expected, Outbox},
    filter,
    middleware::PublishPipeline,
    prelude::*,
    scheduler::*,
    trace::TraceEntry,
};
use vonk_recording::{replay::*, snapshot::*, store::*, stream::*};
pub const ID: StreamId = StreamId(u64::MAX);
pub const SAVE: u64 = 1 << 63;
const GENERATION: u8 = 4;
#[derive(Debug)]
pub struct Damage(pub u8);
#[derive(Debug)]
struct Death;
#[derive(Debug)]
struct Contact(u8, u8);
pub struct Game {
    pub hp: u8,
    pub counts: [u64; 3],
    pub trace: Vec<TraceEntry>,
    pub effects: Vec<TraceEntry>,
    pub bus: EventBus,
    pub reverse: bool,
    rng: u64,
    offsets: [u64; 3],
    scheduler: TickScheduler<u8>,
    contacts: Subscription<Contact>,
    hits: Subscription<Damage>,
    deaths: Subscription<Death>,
}
pub fn header() -> StreamHeader {
    let mut initial = vec![30, GENERATION];
    for n in [7u64, 0, 0, 0, 119, 1, 123, 0] {
        initial.extend(n.to_le_bytes());
    }
    StreamHeader {
        game: 37,
        rules: 1,
        tick_rate: 60,
        state_version: 1,
        seed: 7,
        config: vec![10, 20, 30, 40],
        initial,
    }
}
pub fn hit(tick: u64, amount: u8) -> TickBatch {
    TickBatch {
        tick,
        events: vec![StoredEvent {
            phase: 10,
            schema: 1,
            version: 1,
            payload: vec![GENERATION, amount],
        }],
    }
}
pub fn inputs() -> [TickBatch; 4] {
    let mut stale = hit(122, 5);
    stale.events[0].payload[0] -= 1;
    [
        hit(120, 12),
        hit(121, 25),
        stale,
        TickBatch {
            tick: 123,
            events: vec![],
        },
    ]
}
fn simulation<T, E>(_: T) -> Result<E, DriverError> {
    Err(DriverError::Simulation)
}
impl Game {
    pub fn confirm(
        &mut self,
        store: &mut dyn StreamAppender,
        expected: Revision,
        batch: TickBatch,
    ) -> Result<Revision, AppendError> {
        let checkpoint = self.image();
        let retained = self.trace.len();
        let released = self.effects.len();
        let result = match self.tick(&batch, ExecutionMode::Live) {
            Ok(()) => store.append(ID, expected, batch),
            Err(_) => Err(AppendError {
                batch,
                reason: StoreError::Invalid("simulation rejected input"),
            }),
        };
        if result.is_err() {
            let mut rollback = Self::restore(
                &StreamHeader {
                    initial: checkpoint,
                    ..header()
                },
                None,
            )
            .expect("valid local checkpoint");
            self.trace.truncate(retained);
            self.effects.truncate(released);
            rollback.trace = std::mem::take(&mut self.trace);
            rollback.effects = std::mem::take(&mut self.effects);
            rollback.reverse = self.reverse;
            *self = rollback;
        }
        result
    }
    pub fn image(&self) -> Vec<u8> {
        let cp = self.scheduler.checkpoint();
        let mut state = vec![self.hp, GENERATION];
        for n in [
            self.rng,
            self.counts[0],
            self.counts[1],
            self.counts[2],
            cp.current_tick.unwrap(),
            cp.next_sequence,
        ] {
            state.extend(n.to_le_bytes());
        }
        for job in cp.pending {
            state.extend(job.due_tick.to_le_bytes());
            state.extend(job.sequence.to_le_bytes());
        }
        state
    }
    fn observe(&mut self, topic: usize, step: Step, seq: u64, value: u8, mode: ExecutionMode) {
        let entry = TraceEntry {
            topic: topic as u64,
            step,
            sequence: Sequence(seq + self.offsets[topic]),
            payload: vec![GENERATION, value],
        };
        self.counts[topic] += 1;
        if mode != ExecutionMode::Replay {
            self.effects.push(entry.clone());
        }
        self.trace.push(entry);
    }
}
impl GameDriver for Game {
    fn supports(version: u32) -> bool {
        version == 1
    }
    fn restore(h: &StreamHeader, at: Option<&Snapshot>) -> Result<Self, DriverError> {
        if (h.game, h.rules, h.tick_rate, h.seed) != (37, 1, 60, 7)
            || h.config != [10, 20, 30, 40]
            || !Self::supports(at.map_or(h.state_version, |s| s.state_version))
        {
            return Err(DriverError::Incompatible);
        }
        let bytes = at.map_or(h.initial.as_slice(), |s| s.state.as_slice());
        if !matches!(bytes.len(), 50 | 66) || bytes[1] != GENERATION || bytes[0] > 30 {
            return Err(DriverError::InvalidState);
        }
        let word = |i: usize| u64::from_le_bytes(bytes[2 + i * 8..10 + i * 8].try_into().unwrap());
        if at.is_some_and(|s| s.last_tick != word(4)) {
            return Err(DriverError::InvalidState);
        }
        let pending = if bytes.len() == 66 {
            vec![Scheduled {
                due_tick: word(6),
                sequence: word(7),
                command: 1,
            }]
        } else {
            vec![]
        };
        let scheduler = TickScheduler::restore(
            1,
            SchedulerCheckpoint {
                current_tick: Some(word(4)),
                next_sequence: word(5),
                pending,
            },
        )
        .map_err(|_| DriverError::InvalidState)?;
        let mut bus = EventBus::new();
        let config = ChannelConfig {
            max_pending: 8,
            history: 16,
        };
        bus.register::<Contact>(config).or_else(simulation)?;
        bus.register::<Damage>(config).or_else(simulation)?;
        bus.register::<Death>(config).or_else(simulation)?;
        let counts = [word(1), word(2), word(3)];
        Ok(Self {
            hp: bytes[0],
            counts,
            offsets: counts,
            rng: word(0),
            scheduler,
            trace: vec![],
            effects: vec![],
            reverse: false,
            contacts: bus.subscribe(Start::Now).or_else(simulation)?,
            hits: bus.subscribe(Start::Now).or_else(simulation)?,
            deaths: bus.subscribe(Start::Now).or_else(simulation)?,
            bus,
        })
    }
    fn tick(&mut self, b: &TickBatch, mode: ExecutionMode) -> Result<(), DriverError> {
        let tick = b.tick;
        if self
            .scheduler
            .checkpoint()
            .current_tick
            .and_then(|t| t.checked_add(1))
            != Some(tick)
        {
            return Err(DriverError::InvalidState);
        }
        let step = Step::new(tick, 20);
        let keys = [0, 1].map(|partition_index| Producer {
            system_order: 1,
            partition_index,
        });
        let mut left = Outbox::new(step, keys[0], 4).or_else(simulation)?;
        let mut right = Outbox::new(step, keys[1], 4).or_else(simulation)?;
        for (index, e) in b.events.iter().enumerate() {
            let [generation, amount] = e.payload.as_slice() else {
                return Err(DriverError::Decode { index });
            };
            if (e.phase, e.schema, e.version) != (10, 1, 1) {
                return Err(DriverError::Decode { index });
            }
            let out = if index < b.events.len().div_ceil(2) {
                &mut left
            } else {
                &mut right
            };
            out.push(Contact(*generation, *amount))
                .or_else(simulation)?;
        }
        self.bus.commit(Step::new(tick, 10)).or_else(simulation)?;
        let mut batches = [left.batch(), right.batch()];
        if self.reverse {
            batches.reverse()
        }
        self.bus
            .merge(step, &keys.map(Expected::of::<Contact>), &mut batches)
            .or_else(simulation)?;
        self.bus.commit(step).or_else(simulation)?;
        let commands: Vec<_> = self
            .bus
            .read(&mut self.contacts)
            .or_else(simulation)?
            .filter(filter::target(GENERATION, |c: &Contact| c.0))
            .map(|r| r.event.1)
            .collect();
        let mut pipeline = PublishPipeline::<Damage>::new();
        pipeline.add_rule("hp", |d| {
            if d.0 <= 30 {
                Ok(())
            } else {
                Err("invalid health")
            }
        });
        for amount in commands {
            if self.hp == 0 {
                continue;
            }
            let next = self.hp.saturating_sub(amount);
            if self.bus.remaining_pending::<Damage>().or_else(simulation)? == 0
                || (next == 0 && self.bus.remaining_pending::<Death>().or_else(simulation)? == 0)
            {
                return Err(DriverError::Simulation);
            }
            pipeline
                .try_publish(&mut self.bus.publisher().or_else(simulation)?, Damage(next))
                .or_else(simulation)?;
            if next == 0 {
                self.bus.try_publish(Death).or_else(simulation)?;
            }
            self.hp = next;
        }
        let step = Step::new(tick, 30);
        self.bus.commit(step).or_else(simulation)?;
        let hits: Vec<_> = self
            .bus
            .read(&mut self.hits)
            .or_else(simulation)?
            .map(|e| (e.sequence.0, e.event.0))
            .collect();
        for (seq, hp) in hits {
            self.observe(0, step, seq, hp, mode);
        }
        let death = self
            .bus
            .read(&mut self.deaths)
            .or_else(simulation)?
            .next()
            .map(|e| e.sequence.0);
        if let Some(seq) = death {
            self.observe(1, step, seq, 0, mode);
        }
        let end = Step::new(tick, 40);
        for command in self.scheduler.advance_to(tick).or_else(simulation)? {
            self.observe(2, end, self.counts[2] - self.offsets[2], command, mode);
        }
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.bus.commit(end).or_else(simulation)?;
        Ok(())
    }
}
pub fn record(s: &mut dyn RecordingStore) -> Result<Game, Box<dyn std::error::Error>> {
    run_session(s, &[4], false, false)
}

pub fn run_session(
    s: &mut dyn RecordingStore,
    cadence: &[usize],
    reverse: bool,
    inspect: bool,
) -> Result<Game, Box<dyn std::error::Error>> {
    use vonk_event::diagnostics::Inspector;
    let mut batches = inputs().into_iter();
    assert_eq!(cadence.iter().sum::<usize>(), batches.len());
    s.create_stream(ID, header())?;
    let mut game = Game::restore(&header(), None)?;
    game.reverse = reverse;
    let mut hud = game.bus.subscribe::<Damage>(Start::Now)?;
    let mut shown = Vec::new();
    let mut inspector = inspect
        .then(|| Inspector::<Damage>::new(&game.bus, Start::Now, 2))
        .transpose()?;
    let mut at = Revision(0);
    for &ticks in cadence {
        for batch in batches.by_ref().take(ticks) {
            at = game.confirm(s, at, batch)?;
            if at == Revision(1) {
                let image = Snapshot::capture(s, ID, at, 1, game.image())?;
                s.save_snapshot(image)?;
            }
        }
        shown.extend(game.bus.read(&mut hud)?.map(|e| e.event.0));
        if let Some(i) = &mut inspector {
            i.poll(&game.bus, .., None)?;
        }
    }
    assert_eq!(shown, [18, 0]);
    if let Some(i) = inspector {
        assert_eq!(i.entries().len(), 2);
    }
    s.save_replay(SAVE, ID, at)?;
    Ok(game)
}
