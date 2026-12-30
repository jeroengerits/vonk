use criterion::{BatchSize, Criterion};
use vonk_core::{
    ability::{Ability, AbilityState, Effect, activate, advance},
    ecs::World,
};

pub fn benches(c: &mut Criterion) {
    let mut state = AbilityState::default();
    state.define("mana", 100, 100).unwrap();
    let skill = Ability {
        name: "dash".into(),
        costs: [("mana".into(), 5)].into(),
        cooldown: 5,
        effect: Some(Effect {
            duration: 1,
            tags: ["state.fast".into()].into(),
            modifiers: [("mana".into(), 1)].into(),
        }),
        ..Default::default()
    };
    let setup = || {
        let mut world = World::default();
        let id = world.spawn().unwrap();
        world.insert(id, state.clone()).unwrap();
        (world, id)
    };
    c.bench_function("AbilityState/define", |b| {
        b.iter_batched_ref(
            AbilityState::default,
            |s| s.define("mana", 10, 10),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Ability/activate", |b| {
        b.iter_batched_ref(
            setup,
            |(w, e)| activate(w, *e, *e, &skill),
            BatchSize::SmallInput,
        )
    });
    let active = || {
        let (mut w, e) = setup();
        activate(&mut w, e, e, &skill).unwrap();
        (w, e)
    };
    c.bench_function("Ability/advance", |b| {
        b.iter_batched_ref(active, |(w, _)| advance(w), BatchSize::SmallInput)
    });
    let (w, e) = active();
    let player = w.get::<AbilityState>(e).unwrap();
    c.bench_function("AbilityState/base", |b| b.iter(|| player.base("mana")));
    c.bench_function("AbilityState/value", |b| b.iter(|| player.value("mana")));
    c.bench_function("AbilityState/has_tag", |b| {
        b.iter(|| player.has_tag("state"))
    });
    c.bench_function("AbilityState/remaining", |b| {
        b.iter(|| player.remaining("dash"))
    });
}
