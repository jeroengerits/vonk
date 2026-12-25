use vonk_event::{CommitError, PublishError, PublishReason, ReadError, prelude::*};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entity {
    pub slot: u32,
    pub generation: u32,
}

pub const TARGET: Entity = Entity {
    slot: 7,
    generation: 1,
};

#[derive(Debug, Clone, Copy)]
pub struct CollisionStarted {
    pub target: Entity,
    pub damage: u16,
}

pub struct DamageApplied {
    pub target: Entity,
    pub hp_after: u16,
}

pub struct EntityDied(pub Entity);
pub struct ScoreChanged(pub u16);
pub struct LootDropped(pub Entity);
pub struct EntityRemoved(pub Entity);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEdge {
    FirePressed,
    FireReleased,
    JumpPressed,
    JumpReleased,
}

pub struct PauseChanged(pub bool);

pub struct Game {
    pub bus: EventBus,
    pub ui: EventBus,
    pub inputs: Vec<InputEdge>,
    pause: Subscription<PauseChanged>,
    paused: bool,
    pub target: Entity,
    pub hp: u16,
    pub score: u16,
    pub removed: bool,
    pub displayed_hp: u16,
    pub audio: Subscription<DamageApplied>,
    pub hud: Subscription<DamageApplied>,
    pub vfx: Subscription<EntityDied>,
    contacts: Subscription<CollisionStarted>,
    reactions: Subscription<EntityDied>,
    pending: Option<(u64, CollisionStarted)>,
    last_tick: Option<u64>,
}

impl Game {
    pub fn new(target: Entity) -> Result<Self> {
        let mut bus = EventBus::new();
        let config = ChannelConfig {
            max_pending: 1,
            history: 8,
        };
        bus.register::<CollisionStarted>(config)?;
        bus.register::<DamageApplied>(config)?;
        bus.register::<EntityDied>(config)?;
        bus.register::<ScoreChanged>(config)?;
        bus.register::<LootDropped>(config)?;
        bus.register::<EntityRemoved>(config)?;
        bus.register::<InputEdge>(ChannelConfig {
            max_pending: 8,
            history: 16,
        })?;
        let mut ui = EventBus::new();
        ui.register::<PauseChanged>(config)?;
        let hp = 30;
        Ok(Self {
            pause: ui.subscribe(Start::Now)?,
            paused: false,
            ui,
            inputs: Vec::new(),
            target,
            hp,
            score: 0,
            removed: false,
            displayed_hp: hp,
            audio: bus.subscribe(Start::Now)?,
            hud: bus.subscribe(Start::Now)?,
            vfx: bus.subscribe(Start::Now)?,
            contacts: bus.subscribe(Start::Now)?,
            reactions: bus.subscribe(Start::Now)?,
            pending: None,
            last_tick: None,
            bus,
        })
    }

    pub fn advance_frame(
        &mut self,
        frame: u64,
        ticks: &[(u64, CollisionStarted)],
    ) -> Result<Vec<usize>> {
        self.ui.commit(Step::new(frame, 0))?;
        for change in self.ui.read(&mut self.pause)? {
            self.paused = change.event.0;
        }
        if self.paused {
            return Ok(Vec::new());
        }
        ticks
            .iter()
            .map(|&(tick, hit)| self.tick(tick, hit))
            .collect()
    }

    pub fn tick(&mut self, tick: u64, hit: CollisionStarted) -> Result<usize> {
        self.begin_tick(tick, hit)?;
        self.finish_tick()
    }

    pub fn begin_tick(&mut self, tick: u64, hit: CollisionStarted) -> Result<()> {
        if self.pending.is_some() {
            return Err("finish the current tick first".into());
        }
        if self.last_tick.is_some_and(|last| tick <= last) {
            return Err(CommitError::InvalidStep.into());
        }
        if self.inputs.len() > self.bus.remaining_pending::<InputEdge>()? {
            return Err("input burst exceeds available slots".into());
        }
        for &edge in &self.inputs {
            self.bus.try_publish(edge)?;
        }
        self.bus.commit(Step::new(tick, 10))?;
        self.inputs.clear();
        self.bus.try_publish(hit)?;
        self.bus.commit(Step::new(tick, 20))?;
        let hit = *self
            .bus
            .read(&mut self.contacts)?
            .next()
            .ok_or("missing contact")?
            .event;
        self.pending = Some((tick, hit));
        Ok(())
    }

    pub fn finish_tick(&mut self) -> Result<usize> {
        let (tick, hit) = self.pending.ok_or("no tick in progress")?;
        let mut hp_after = self.hp;
        let mut score_after = self.score;
        if hit.target == self.target && self.hp > 0 {
            hp_after = self.hp.saturating_sub(hit.damage);
            let damage = self.preflight(DamageApplied {
                target: hit.target,
                hp_after,
            })?;
            if hp_after == 0 {
                score_after += 1;
                let death = self.preflight(EntityDied(hit.target))?;
                let score = self.preflight(ScoreChanged(score_after))?;
                self.bus.try_publish(death)?;
                self.bus.try_publish(score)?;
            }
            self.bus.try_publish(damage)?;
        }
        self.bus.commit(Step::new(tick, 30))?;
        self.hp = hp_after;
        self.score = score_after;
        let sounds = self.bus.read(&mut self.audio)?.count();
        let died = self
            .bus
            .read(&mut self.reactions)?
            .any(|r| r.event.0 == self.target);
        if died {
            let loot = self.preflight(LootDropped(self.target))?;
            let removal = self.preflight(EntityRemoved(self.target))?;
            self.bus.try_publish(loot)?;
            self.bus.try_publish(removal)?;
        }
        self.bus.commit(Step::new(tick, 40))?;
        self.removed |= died;
        self.last_tick = Some(tick);
        self.pending = None;
        Ok(sounds)
    }

    fn preflight<E: Event>(&self, event: E) -> Result<E> {
        if self.bus.remaining_pending::<E>()? == 0 {
            return Err(PublishError {
                event,
                reason: PublishReason::Full,
            }
            .into());
        }
        Ok(event)
    }

    pub fn present(&mut self) -> Result<(Vec<u16>, usize)> {
        let mut changes = Vec::new();
        match self.bus.read(&mut self.hud) {
            Ok(records) => {
                for damage in records {
                    if damage.event.target == self.target {
                        self.displayed_hp = damage.event.hp_after;
                        changes.push(self.displayed_hp);
                    }
                }
            }
            Err(ReadError::Lagged { .. }) => {
                self.bus.recover(&mut self.hud, Start::Now)?;
                self.displayed_hp = self.hp;
            }
            Err(error) => return Err(error.into()),
        }
        Ok((changes, self.bus.read(&mut self.vfx)?.count()))
    }
}
