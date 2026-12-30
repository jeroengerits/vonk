use vonk_core::{
    ability::{Ability, AbilityState, Effect, Rejection, activate, advance},
    ecs::{Entity, World},
    session::{Session, Simulation},
};

struct Duel;
struct Battle {
    world: World,
    caster: Entity,
    target: Entity,
    frost: Ability,
    outcomes: Vec<Result<(), Rejection>>,
    expired: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct Frame {
    caster: AbilityState,
    target: AbilityState,
    outcomes: Vec<Result<(), Rejection>>,
    expired: Vec<String>,
}

impl Battle {
    fn frame(&self) -> Frame {
        let state = |entity| {
            self.world
                .get::<AbilityState>(entity)
                .expect("duel participant")
                .clone()
        };
        Frame {
            caster: state(self.caster),
            target: state(self.target),
            outcomes: self.outcomes.clone(),
            expired: self.expired.clone(),
        }
    }
}

impl Simulation for Duel {
    type Game = Battle;
    type Command = ();
    type Outcome = ();
    const GAME: u64 = 0x4455_454c;
    const SCHEMA: u64 = 1;

    fn start(_: u64) -> Battle {
        let mut world = World::default();
        let mut participant = || {
            let id = world.spawn().expect("two participants fit");
            let mut state = AbilityState::default();
            for (name, amount) in [("mana", 6), ("health", 20), ("speed", 8)] {
                state
                    .define(name, amount, amount)
                    .expect("unique attributes");
            }
            state.tags.insert("class.mage.frost".into());
            world.insert(id, state).expect("new participant");
            id
        };
        let caster = participant();
        let target = participant();
        let frost = Ability {
            name: "ice".into(),
            costs: [("mana".into(), 3)].into(),
            cooldown: 2,
            required: ["class.mage".into()].into(),
            instant: [("health".into(), -4)].into(),
            effect: Some(Effect {
                duration: 3,
                modifiers: [("speed".into(), -3)].into(),
                tags: ["status.slow.ice".into()].into(),
            }),
            ..Default::default()
        };
        Battle {
            world,
            caster,
            target,
            frost,
            outcomes: vec![],
            expired: vec![],
        }
    }
    fn encode((): &()) -> u8 {
        1
    }
    fn decode(code: u8) -> Option<()> {
        (code == 1).then_some(())
    }
    fn tick(game: &mut Battle, commands: &[()]) {
        game.expired = advance(&mut game.world)
            .into_iter()
            .map(|event| event.ability)
            .collect();
        game.outcomes = commands
            .iter()
            .map(|()| activate(&mut game.world, game.caster, game.target, &game.frost))
            .collect();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut session = Session::<Duel>::new(42)?;
    let mut frames = Vec::new();
    for (tick, count) in [1, 1, 1, 0, 1, 0].into_iter().enumerate() {
        session.tick(&[(); 1][..count])?;
        let f = session.game().frame();
        let mana = f.caster.value("mana").ok_or("missing mana")?;
        let health = f.target.value("health").ok_or("missing health")?;
        let speed = f.target.value("speed").ok_or("missing speed")?;
        println!(
            "tick {tick}: {:?} mana={mana} health={health} speed={speed} expired={:?}",
            f.outcomes, f.expired
        );
        assert_eq!(speed, [5, 5, 2, 5, 5, 8][tick]);
        assert_eq!(f.target.has_tag("status.slow"), tick < 5);
        frames.push(f);
    }
    assert_eq!(frames[1].outcomes, [Err(Rejection::Cooldown(1))]);
    assert_eq!(frames[4].outcomes, [Err(Rejection::Insufficient)]);
    let mut playback = session.replay()?;
    for expected in &frames {
        assert!(playback.step());
        assert_eq!(&playback.game().frame(), expected);
    }
    assert!(!playback.step());
    println!(
        "Replay matched all {} ticks, including cooldowns, effects and rejections.",
        frames.len()
    );
    Ok(())
}
