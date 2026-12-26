use vonk_core::{
    config::{SettingError, Settings, from_env},
    event::{
        ChannelConfig, EventBus, Start, Step,
        stream::{Limits, StoredEvent, StreamHeader, TickBatch},
    },
    id::{HandlePool, Id, IdGenerator},
    serialization::{Decoder, Encoder, Error, decode, encode},
    time::{Clock, FixedStep, Timer},
};

const START: u64 = 120;
const LIMIT: usize = 1024;
const ALARM: u64 = 123;
const GAME: u64 = 1;
const RULES: u32 = 1;
const INTERVAL: u64 = 10;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Rules {
    capacity: u8,
    interval: u64,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            capacity: 20,
            interval: INTERVAL,
        }
    }
}

impl Settings for Rules {
    fn apply(&mut self, key: &str, value: &str) -> std::result::Result<(), SettingError> {
        match key {
            "CAPACITY" => self.capacity = value.parse().map_err(|_| SettingError::InvalidValue)?,
            _ => return Err(SettingError::UnknownKey),
        }
        Ok(())
    }

    fn validate(&self) -> std::result::Result<(), SettingError> {
        if self.capacity == 0 || self.interval != INTERVAL {
            Err(SettingError::InvalidValue)
        } else {
            Ok(())
        }
    }
}

struct Stream;
struct Target;

pub struct Recording {
    stream: Id<Stream>,
    rules: Rules,
    pub costs: Vec<Option<u8>>,
}

impl Recording {
    pub fn demo() -> Self {
        let rules =
            from_env::<Rules>(&[("CAPACITY", "25")], "APP_", [("APP_CAPACITY", "30")]).unwrap();
        Self {
            stream: IdGenerator::default().issue().unwrap(),
            rules,
            costs: vec![Some(12), Some(25), Some(0), None],
        }
    }

    pub fn ticks(&self, frames: &[u64]) -> Result<Vec<u64>> {
        let mut clock = Clock::default();
        let mut fixed = FixedStep::new(self.rules.interval, 8)?;
        for &frame in frames {
            fixed.advance(clock.advance(frame)?)?;
        }
        if clock.state().elapsed_ns / self.rules.interval > u64::from(u8::MAX) {
            return Err(Error::Limit.into());
        }
        while fixed.advance(0)? != 0 {}
        Ok((START..START + fixed.state().tick).collect())
    }

    pub fn header(&self) -> StreamHeader {
        StreamHeader {
            game: GAME,
            rules: RULES,
            tick_rate: 100_000_000,
            state_version: 1,
            seed: 0,
            config: self.rules.interval.to_le_bytes().to_vec(),
            initial: vec![self.rules.capacity],
        }
    }

    pub fn batches(&self) -> impl Iterator<Item = TickBatch> {
        self.costs.iter().enumerate().map(|(i, cost)| TickBatch {
            tick: START + i as u64,
            events: cost
                .iter()
                .map(|&amount| StoredEvent {
                    phase: 0,
                    schema: 1,
                    version: 1,
                    payload: vec![amount],
                })
                .collect(),
        })
    }

    fn checked_prefix(&self, state: &State) -> Result<u32> {
        let revision = state.revision;
        if revision == 0 || revision > self.costs.len() {
            return Err(Error::Invalid.into());
        }
        let mut prefix = self.header().prefix();
        let mut remaining = self.rules.capacity;
        let mut applied = 0u64;
        for (batch, cost) in self.batches().zip(&self.costs).take(revision) {
            prefix = batch.prefix(prefix);
            if let Some(amount) = cost
                && remaining != 0
            {
                remaining = consume(remaining, *amount)?;
                applied += 1;
            }
        }
        let depletions = u8::from(remaining == 0);
        let alarms = u8::from(START + revision as u64 > ALARM);
        if state.remaining != remaining
            || state.depletions != depletions
            || state.due != ALARM
            || state.alarms != alarms
            || state.next_sequence != applied + u64::from(depletions + alarms)
        {
            return Err(Error::Invalid.into());
        }
        Ok(prefix)
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut out = Encoder::new(LIMIT);
        out.u64(self.stream.get())?;
        out.bytes(&self.header().encode())?;
        out.u8(self.costs.len().try_into()?)?;
        for batch in self.batches() {
            out.bytes(&batch.encode())?;
        }
        Ok(encode(*b"HITS", 1, &out.finish(), LIMIT)?)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let payload = decode(bytes, *b"HITS", LIMIT)?.upgrade(1, &[], LIMIT)?;
        let mut input = Decoder::new(&payload);
        let stream = Id::new(input.u64()?).ok_or(Error::Invalid)?;
        let limits = Limits {
            payload: 8,
            bytes: LIMIT,
            events: 1,
            ..Limits::default()
        };
        let header = StreamHeader::decode(input.bytes(LIMIT)?, &limits)?;
        let rules = Rules {
            capacity: *header.initial.first().ok_or(Error::Invalid)?,
            interval: INTERVAL,
        };
        rules.validate()?;
        let mut game = Self {
            stream,
            rules,
            costs: Vec::new(),
        };
        if header != game.header() {
            return Err(Error::Invalid.into());
        }
        for offset in 0..input.u8()? {
            let batch = TickBatch::decode(input.bytes(LIMIT)?, &limits)?;
            if batch.tick != START + u64::from(offset) {
                return Err(Error::Invalid.into());
            }
            game.costs.push(match batch.events.as_slice() {
                [] => None,
                [e] if (e.phase, e.schema, e.version, e.payload.len()) == (0, 1, 1, 1) => {
                    Some(e.payload[0])
                }
                _ => return Err(Error::Invalid.into()),
            });
        }
        input.finish()?;
        Ok(game)
    }

    pub fn snapshot(&self, state: &State) -> Result<Vec<u8>> {
        let mut out = Encoder::new(LIMIT);
        out.u64(self.stream.get())?;
        out.u8(state.revision.try_into()?)?;
        let prefix = self.checked_prefix(state)?;
        out.u64(START + state.revision as u64 - 1)?;
        out.u32(prefix)?;
        out.u8(state.remaining)?;
        out.u8(state.depletions)?;
        out.u8(state.alarms)?;
        out.u64(state.next_sequence)?;
        out.u64(state.due)?;
        encode(*b"LIFE", 1, &out.finish(), LIMIT).map_err(Into::into)
    }

    fn load(&self, bytes: &[u8]) -> Result<State> {
        let payload = decode(bytes, *b"LIFE", LIMIT)?.upgrade(1, &[], LIMIT)?;
        let mut input = Decoder::new(&payload);
        let stream = input.u64()?;
        let revision = usize::from(input.u8()?);
        if stream != self.stream.get()
            || revision == 0
            || input.u64()? != START + revision as u64 - 1
        {
            return Err(Error::Invalid.into());
        }
        let prefix = input.u32()?;
        let state = State {
            revision,
            remaining: input.u8()?,
            depletions: input.u8()?,
            alarms: input.u8()?,
            next_sequence: input.u64()?,
            due: input.u64()?,
        };
        input.finish()?;
        if prefix != self.checked_prefix(&state)? {
            return Err(Error::Invalid.into());
        }
        Ok(state)
    }
}

fn consume(remaining: u8, amount: u8) -> Result<u8> {
    if amount == 0 {
        return Err(Error::Invalid.into());
    }
    Ok(remaining.saturating_sub(amount))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    revision: usize,
    pub remaining: u8,
    pub depletions: u8,
    pub alarms: u8,
    next_sequence: u64,
    due: u64,
}

impl State {
    pub fn initial(game: &Recording) -> Self {
        Self {
            revision: 0,
            remaining: game.rules.capacity,
            depletions: 0,
            alarms: 0,
            next_sequence: 0,
            due: ALARM,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Fact {
    Remaining(u8),
    Depleted,
    Alarm,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Trace {
    pub step: Step,
    sequence: u64,
    fact: Fact,
}

pub struct Outcome {
    pub state: State,
    pub trace: Vec<Trace>,
    pub effects: usize,
}

pub fn play(
    game: &Recording,
    checkpoint: Option<&[u8]>,
    target: usize,
    live: bool,
) -> Result<Outcome> {
    let mut state = match checkpoint {
        Some(bytes) => game.load(bytes)?,
        None => State::initial(game),
    };
    let suffix = game
        .costs
        .get(state.revision..target)
        .ok_or(Error::Invalid)?;
    let mut bus = EventBus::new();
    bus.register::<Fact>(ChannelConfig {
        max_pending: 3,
        history: 3,
    })?;
    let mut reader = bus.subscribe::<Fact>(Start::Now)?;
    let mut targets = HandlePool::<Target>::default();
    let target = targets.allocate().ok_or(Error::Limit)?;
    if state.remaining == 0 && !targets.release(target) {
        return Err(Error::Invalid.into());
    }
    let interval = game.rules.interval;
    let mut timer = Timer::once((state.due + 1 - START) * interval)?;
    if timer.advance(state.revision as u64 * interval) != u64::from(state.alarms) {
        return Err(Error::Invalid.into());
    }
    let base = state.next_sequence;
    let mut trace = Vec::new();
    let mut effects = 0;
    for cost in suffix {
        let tick = START + state.revision as u64;
        if let Some(amount) = cost
            && targets.contains(target)
        {
            state.remaining = consume(state.remaining, *amount)?;
            bus.try_publish(Fact::Remaining(state.remaining))?;
            if state.remaining == 0 {
                if !targets.release(target) {
                    return Err(Error::Invalid.into());
                }
                state.depletions += 1;
                bus.try_publish(Fact::Depleted)?;
            }
        }
        if timer.advance(interval) > 0 {
            state.alarms += 1;
            bus.try_publish(Fact::Alarm)?;
        }
        bus.commit(Step::new(tick, 30))?;
        for fact in bus.read(&mut reader)? {
            if live && !matches!(fact.event, Fact::Alarm) {
                effects += 1;
            }
            trace.push(Trace {
                step: fact.step,
                sequence: base + fact.sequence.0,
                fact: *fact.event,
            });
            state.next_sequence += 1;
        }
        state.revision += 1;
    }
    Ok(Outcome {
        state,
        trace,
        effects,
    })
}

pub fn restore(active: &mut State, replay: &[u8], snapshot: &[u8], target: usize) -> Result<()> {
    let recording = Recording::decode(replay)?;
    *active = play(&recording, Some(snapshot), target, false)?.state;
    Ok(())
}
