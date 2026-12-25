//! A complete tick ends after the damage reader drains and cleanup flushes.
use vonk_ecs::{Entity, Phase, Schedule, World};
use vonk_event::{ChannelConfig, EventBus, Start, Step};
use vonk_id::{HandlePoolSnapshot, SlotState};
use vonk_random::Random;
use vonk_session::{Session, Simulation};

#[derive(Debug)]
struct Position(i32);
struct Velocity(i32);
struct Health(u8);
struct Appearance(u8);
#[derive(Debug)]
struct Damage(Entity, u8);
struct Arena {
    world: World,
    tick: u64,
    rng: Random,
}
struct Resources {
    tick: u64,
    damage: u8,
    events: Vec<(u32, u32)>,
}
struct Rules;
impl Simulation for Rules {
    type Game = Arena;
    type Command = u8;
    type Outcome = Vec<(u32, u32)>;
    const GAME: u64 = 77;
    const SCHEMA: u64 = 1;
    fn encode(c: &u8) -> u8 {
        *c
    }
    fn decode(code: u8) -> Option<u8> {
        Some(code)
    }
    fn start(seed: u64) -> Arena {
        let mut world = World::default();
        for i in 0..3 {
            let e = world.spawn().unwrap();
            world.insert(e, Position(i)).unwrap();
            world.insert(e, Velocity(1)).unwrap();
            world
                .insert(e, Health(2 + u8::try_from(i).unwrap()))
                .unwrap();
            if i != 0 {
                world.insert(e, Appearance(7)).unwrap();
            }
        }
        Arena {
            world,
            tick: 0,
            rng: Random::new(seed),
        }
    }
    fn tick(game: &mut Arena, commands: &[u8]) -> Self::Outcome {
        game.tick += 1;
        let mut r = Resources {
            tick: game.tick,
            damage: commands.iter().copied().fold(0, u8::saturating_add),
            events: vec![],
        };
        let speed = (game.rng.next_u64() % 3) as i32;
        let mut schedule = Schedule::<Resources>::default();
        schedule.add(Phase::Simulation, move |w, r, _| {
            w.each_mut::<Position, Velocity>(|_, x, v| x.0 += v.0 + speed)
                .unwrap();
            let mut bus = EventBus::new();
            bus.register::<Damage>(ChannelConfig {
                max_pending: 64,
                history: 64,
            })
            .unwrap();
            let mut reader = bus.subscribe::<Damage>(Start::Now).unwrap();
            for (e, _) in w.query::<Health>() {
                bus.try_publish(Damage(e, r.damage)).unwrap();
            }
            bus.commit(Step::new(r.tick, 1)).unwrap();
            for hit in bus.read(&mut reader).unwrap() {
                let Damage(e, n) = *hit.event;
                r.events.push(e.parts());
                let h = w.get_mut::<Health>(e).unwrap();
                h.0 = h.0.saturating_sub(n);
            }
        });
        schedule.add(Phase::Cleanup, |w, _, q| {
            for (e, h) in w.query::<Health>() {
                if h.0 == 0 {
                    q.despawn(e);
                }
            }
        });
        assert!(schedule.run(&mut game.world, &mut r).is_empty());
        r.events
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Snapshot {
    version: u8,
    tick: u64,
    rng: u64,
    pool: HandlePoolSnapshot,
    records: Vec<((u32, u32), u8, i32)>,
}
impl Arena {
    fn snapshot(&self) -> Snapshot {
        let mut records = vec![];
        for (e, p) in self.world.query::<Position>() {
            let id = e.parts();
            records.push((id, 1, p.0));
            records.push((id, 2, self.world.get::<Velocity>(e).unwrap().0));
            records.push((id, 3, i32::from(self.world.get::<Health>(e).unwrap().0)));
            if let Some(a) = self.world.get::<Appearance>(e) {
                records.push((id, 4, i32::from(a.0)));
            }
        }
        Snapshot {
            version: 1,
            tick: self.tick,
            rng: self.rng.state(),
            pool: self.world.snapshot(),
            records,
        }
    }
    fn restore(&mut self, s: Snapshot) -> Option<()> {
        if s.version != 1
            || s.tick > Rules::TICKS as u64
            || s.pool.slots.len() > 3
            || s.pool.free.len() > 3
            || s.records.len() > 12
        {
            return None;
        }
        let count = s
            .pool
            .slots
            .iter()
            .filter(|x| matches!(x, SlotState::Occupied(_)))
            .count();
        let mut w = World::restore(s.pool).ok()?;
        for (id, tag, value) in s.records {
            let e = w.resolve(id)?;
            let duplicate = match tag {
                1 if (0..=2 + 3 * Rules::TICKS as i32).contains(&value) => {
                    w.insert(e, Position(value)).ok()?.is_some()
                }
                2 if value == 1 => w.insert(e, Velocity(value)).ok()?.is_some(),
                3 if (1..=4).contains(&value) => w
                    .insert(e, Health(u8::try_from(value).ok()?))
                    .ok()?
                    .is_some(),
                4 if value == 7 => w.insert(e, Appearance(7)).ok()?.is_some(),
                _ => return None,
            };
            if duplicate {
                return None;
            }
        }
        if w.join::<Position, Velocity>().count() != count || w.query::<Health>().count() != count {
            return None;
        }
        *self = Arena {
            world: w,
            tick: s.tick,
            rng: Random::new(s.rng),
        };
        Some(())
    }
}

pub fn main() {
    let mut live = Session::<Rules>::new(17).unwrap();
    let mut original = Rules::start(17);
    let mut expected = vec![];
    let mut events = vec![];
    for slots in [vec![0, 1, 2], vec![0, 1, 2], vec![1, 2], vec![2]] {
        let hits = slots.into_iter().map(|slot| (slot, 1)).collect::<Vec<_>>();
        assert_eq!(live.tick(&[1]).unwrap(), hits);
        assert_eq!(Rules::tick(&mut original, &[1]), hits);
        assert_eq!(original.snapshot(), live.game().snapshot());
        events.push(hits);
        expected.push(live.game().snapshot());
    }
    let mut playback = live.replay().unwrap();
    for state in &expected {
        assert!(playback.step());
        assert_eq!(playback.game().snapshot(), *state);
    }
    let mut resumed = Rules::start(99);
    let before = resumed.snapshot();
    for n in 0..5 {
        let mut bad = expected[1].clone();
        match n {
            0 => bad.version = 2,
            1 => bad.records.push(bad.records[0]),
            2 => bad.records[0].0.1 += 1,
            3 => bad.records[0].2 = -1,
            _ => bad.pool.free.push(999),
        }
        assert!(resumed.restore(bad).is_none());
        assert_eq!(resumed.snapshot(), before);
    }
    let mut view = vonk_debug::Inspector::new(live.replay().unwrap(), None, |g| g.tick);
    view.seek(2);
    view.advance(2);
    assert_eq!(
        view.game()
            .world
            .query::<Position>()
            .map(|(e, _)| e.parts().0)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    resumed.restore(expected[1].clone()).unwrap();
    assert_eq!(resumed.snapshot(), expected[1]);
    for (state, hits) in expected[2..].iter().zip(&events[2..]) {
        assert_eq!(Rules::tick(&mut resumed, &[1]), *hits);
        assert_eq!(resumed.snapshot(), *state);
    }
    assert_eq!(
        original.world.spawn().unwrap().parts(),
        resumed.world.spawn().unwrap().parts()
    );
    println!("4 ticks matched, including cleanup and next allocation");
}
