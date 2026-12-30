use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_ecs::{Commands, Phase, World};
#[path = "../../tests/support/phases.rs"]
mod phases;
#[path = "../../tests/support/scene.rs"]
mod scene;
use scene::scene;
#[cfg(feature = "tasks")]
mod tasks;

fn benches(c: &mut Criterion) {
    #[cfg(feature = "tasks")]
    tasks::benches(c);
    c.bench_function("Schedule/register", |b| {
        b.iter_batched_ref(
            phases::model,
            |s| s.register("view", &["model"], phases::view),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Schedule/add", |b| {
        b.iter_batched_ref(
            phases::model,
            |schedule| schedule.add(Phase::Simulation, phases::observe),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Schedule/run", |b| {
        b.iter_batched_ref(
            || {
                let mut schedule = phases::model();
                schedule.register("view", &["model"], phases::view).unwrap();
                (schedule, World::default(), Vec::new())
            },
            |(schedule, world, log)| schedule.run(world, log),
            criterion::BatchSize::SmallInput,
        )
    });
    let (world, entity) = scene();
    c.bench_function("Entity/parts", |b| b.iter(|| black_box(entity).parts()));
    c.bench_function("Commands/spawn", |b| {
        b.iter_batched_ref(
            Commands::default,
            |cmd| cmd.spawn(10u32),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Commands/despawn", |b| {
        b.iter_batched_ref(
            Commands::default,
            |cmd| cmd.despawn(entity),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Commands/insert", |b| {
        b.iter_batched_ref(
            Commands::default,
            |cmd| cmd.insert(entity, 20u32),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Commands/remove", |b| {
        b.iter_batched_ref(
            Commands::default,
            |cmd| cmd.remove::<u32>(entity),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("World/spawn", |b| {
        b.iter_batched_ref(
            World::default,
            |w| w.spawn(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("World/contains", |b| {
        b.iter(|| world.contains(black_box(entity)))
    });
    c.bench_function("World/insert", |b| {
        b.iter_batched_ref(
            scene,
            |(w, e)| w.insert(*e, 20u32),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("World/remove", |b| {
        b.iter_batched_ref(
            scene,
            |(w, e)| w.remove::<u32>(*e),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("World/despawn", |b| {
        b.iter_batched_ref(
            scene,
            |(w, e)| w.despawn(*e),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("World/get", |b| {
        b.iter(|| world.get::<u32>(black_box(entity)))
    });
    c.bench_function("World/get_mut", |b| {
        b.iter_batched_ref(
            scene,
            |(w, e)| w.get_mut::<u32>(*e).copied(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("World/query", |b| {
        b.iter(|| {
            for (entity, value) in black_box(&world).query::<u32>() {
                black_box((entity, *value));
            }
        })
    });
    c.bench_function("World/join", |b| {
        b.iter(|| {
            for (entity, left, right) in black_box(&world).join::<u32, u16>() {
                black_box((entity, *left, *right));
            }
        })
    });
    c.bench_function("World/each_mut", |b| {
        b.iter_batched_ref(
            scene,
            |(w, _)| w.each_mut::<u32, u16>(|_, x, y| *x += u32::from(*y)),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("World/snapshot", |b| {
        b.iter(|| black_box(&world).snapshot())
    });
    c.bench_function("World/restore", |b| {
        b.iter_batched(
            || world.snapshot(),
            World::restore,
            criterion::BatchSize::SmallInput,
        )
    });
    let parts = entity.parts();
    c.bench_function("World/resolve", |b| {
        b.iter(|| world.resolve(black_box(parts)))
    });
    c.bench_function("Commands/flush", |b| {
        b.iter_batched_ref(
            || {
                let mut list = Commands::default();
                let (world, target) = scene();
                list.despawn(target);
                list.spawn(10u32);
                list.insert(target, 20u32);
                list.remove::<u32>(target);
                list.spawn(12u32);
                (list, world)
            },
            |(list, w)| list.flush(w),
            criterion::BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
