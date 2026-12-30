use vonk_core::{
    ecs::{Entity, World},
    id::{HandlePoolSnapshot, SlotState},
    random::Random,
    session::{Checkpoint, Checkpointed, Rollback, RollbackError, Simulation},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Agent {
    position: i64,
    energy: u32,
}

struct Arena {
    world: World,
    actors: [Entity; 2],
    rng: Random,
    tick: usize,
    pending: u32,
    finished: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Image {
    tick: usize,
    pool: HandlePoolSnapshot,
    actors: [((u32, u32), Agent); 2],
    rng: u64,
    pending: u32,
    finished: bool,
}

const REPLACE: u8 = 1;
const FIRE: u8 = 2;
const END: u8 = 3;

impl Simulation for Arena {
    type Game = Self;
    type Command = u8;
    type Outcome = (u32, u32);
    const GAME: u64 = 1003;
    const SCHEMA: u64 = 1;
    fn encode(command: &u8) -> u8 {
        *command
    }
    fn decode(code: u8) -> Option<u8> {
        Some(code)
    }
    fn start(seed: u64) -> Self {
        let mut world = World::default();
        let actors = std::array::from_fn(|_| {
            let e = world.spawn().unwrap();
            world
                .insert(
                    e,
                    Agent {
                        position: 0,
                        energy: 100,
                    },
                )
                .unwrap();
            e
        });
        Self {
            world,
            actors,
            rng: Random::new(seed),
            tick: 0,
            pending: 0,
            finished: false,
        }
    }
    fn finished(game: &Self) -> bool {
        game.finished
    }
    fn tick(game: &mut Self, commands: &[u8]) -> Self::Outcome {
        let target = game.world.get_mut::<Agent>(game.actors[1]).unwrap();
        let applied = std::mem::take(&mut game.pending);
        target.energy = target.energy.saturating_sub(applied);
        for &command in commands {
            match command {
                REPLACE => {
                    game.world.despawn(game.actors[1]).unwrap();
                    let e = game.world.spawn().unwrap();
                    game.world
                        .insert(
                            e,
                            Agent {
                                position: 0,
                                energy: 100,
                            },
                        )
                        .unwrap();
                    game.actors[1] = e;
                }
                FIRE => {
                    let attacker = game.world.get_mut::<Agent>(game.actors[0]).unwrap();
                    if attacker.energy >= 5 {
                        attacker.energy -= 5;
                        game.pending += 1 + game.rng.below(8).unwrap() as u32;
                    }
                }
                END => game.finished = true,
                _ => {}
            }
        }
        for e in game.actors {
            let agent = game.world.get_mut::<Agent>(e).unwrap();
            agent.position += game.rng.below(7).unwrap() as i64 - 3;
        }
        game.tick += 1;
        (applied, game.pending)
    }
}

impl Checkpointed for Arena {
    type Image = Image;
    fn capture(g: &Self) -> Image {
        Image {
            tick: g.tick,
            pool: g.world.snapshot(),
            actors: g
                .actors
                .map(|e| (e.parts(), *g.world.get::<Agent>(e).unwrap())),
            rng: g.rng.state(),
            pending: g.pending,
            finished: g.finished,
        }
    }
    fn restore(tick: usize, s: &Image) -> Option<Self> {
        if s.tick != tick
            || s.pool.slots.len() != 2
            || !s.pool.free.is_empty()
            || s.pending > 160
            || !s
                .pool
                .slots
                .iter()
                .all(|slot| matches!(slot, SlotState::Occupied(_)))
        {
            return None;
        }
        let mut world = World::restore(s.pool.clone()).ok()?;
        let mut attach = |(id, agent): ((u32, u32), Agent)| {
            let e = world.resolve(id)?;
            if agent.energy > 100
                || agent.position.unsigned_abs() > 3 * (tick as u64)
                || world.insert(e, agent).ok()?.is_some()
            {
                return None;
            }
            Some(e)
        };
        let actors = [attach(s.actors[0])?, attach(s.actors[1])?];
        Some(Self {
            world,
            actors,
            tick,
            rng: Random::new(s.rng),
            pending: s.pending,
            finished: s.finished,
        })
    }
}

pub fn main() -> Result<(), RollbackError> {
    let tape: &[&[u8]] = &[
        &[FIRE],
        &[],
        &[REPLACE, FIRE],
        &[],
        &[FIRE, FIRE],
        &[REPLACE],
        &[],
        &[FIRE],
    ];
    let mut reference = Arena::start(47);
    let mut images = vec![Arena::capture(&reference)];
    let mut effects = Vec::new();
    let mut predicted = Rollback::<Arena>::new(47, tape.len());
    for (i, &commands) in tape.iter().enumerate() {
        effects.push(Arena::tick(&mut reference, commands));
        images.push(Arena::capture(&reference));
        predicted.tick(if i == 2 { &[] } else { commands })?;
    }
    assert_ne!(predicted.current().image, images[tape.len()]);
    let wrong = predicted.current().clone();
    let old_handle = predicted.game().actors[1];
    assert_eq!(predicted.correct(3, &[END]), Err(RollbackError::Finished));
    assert_eq!(predicted.current(), &wrong);
    assert!(predicted.game().world.contains(old_handle));
    assert_eq!(predicted.correct(3, tape[2])?, effects[2..]);
    assert!(!predicted.game().world.contains(old_handle));
    for (tick, image) in images.iter().enumerate() {
        assert_eq!(
            &predicted.checkpoint(tick).unwrap().image,
            image,
            "command correction at {tick}"
        );
    }
    println!(
        "corrected batch 3: all {} boundaries and {} replacement outcomes matched",
        images.len(),
        effects.len() - 2
    );
    let authority = Checkpoint {
        seed: 47,
        tick: 5,
        image: images[5].clone(),
    };
    predicted.correct(1, &[])?;
    assert_ne!(predicted.current().image, images[tape.len()]);
    let mut invalid = authority.clone();
    invalid.image.actors[1] = invalid.image.actors[0];
    assert_eq!(
        predicted.reconcile(&invalid),
        Err(RollbackError::InvalidImage)
    );
    assert_eq!(predicted.reconcile(&authority)?, effects[5..]);
    for (tick, image) in images.iter().enumerate().skip(5) {
        assert_eq!(
            &predicted.checkpoint(tick).unwrap().image,
            image,
            "authoritative correction at {tick}"
        );
    }
    predicted.restore(5)?;
    for (i, &commands) in tape.iter().enumerate().skip(5) {
        assert_eq!(predicted.tick(commands)?, effects[i]);
        assert_eq!(predicted.current().image, images[i + 1]);
    }
    assert_eq!(Arena::capture(predicted.game()), Arena::capture(&reference));
    println!(
        "authority at 5: replay and restored branch matched ticks 6..=8; final actors {:?}, pending {}, RNG {}",
        predicted.current().image.actors,
        reference.pending,
        reference.rng.state()
    );
    Ok(())
}
