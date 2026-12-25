use criterion::BatchSize;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_ecs::*;
fn fixture() -> (World, Entity) {
    let mut w = World::default();
    let e = w.spawn().unwrap();
    w.insert(e, 1u32).unwrap();
    (w, e)
}
fn measure(c: &mut Criterion) {
    let (mut w, e) = fixture();
    for i in 1..1024u32 {
        let id = w.spawn().unwrap();
        w.insert(id, i).unwrap();
        if i % 32 == 0 {
            w.insert(id, 1u8).unwrap();
        }
    }
    macro_rules! read {
        ($name:literal,$expr:expr) => {
            c.bench_function($name, |b| b.iter(|| black_box($expr)));
        };
    }
    read!("World/default", World::default());
    read!("Entity/parts", black_box(e).parts());
    read!("World/contains", w.contains(black_box(e)));
    read!("World/get", w.get::<u32>(black_box(e)));
    read!("World/get_mut", w.get_mut::<u32>(black_box(e)).map(|v| *v));
    read!(
        "World/query/dense",
        w.query::<u32>().fold(0, |s, (_, v)| s + v)
    );
    read!("World/query/sparse", w.query::<u8>().count());
    read!("World/join", w.join::<u32, u8>().count());
    read!(
        "World/each_mut",
        w.each_mut::<u32, u8>(|_, x, y| {
            black_box((x, y));
        })
    );
    read!("World/snapshot", w.snapshot());
    read!("World/resolve", w.resolve(black_box(e.parts())));
    c.bench_function("World/restore", |b| {
        b.iter_batched(|| w.snapshot(), World::restore, BatchSize::SmallInput)
    });
    macro_rules! change {
        ($name:literal,$op:expr) => {
            c.bench_function($name, |b| {
                b.iter_batched_ref(fixture, $op, BatchSize::SmallInput)
            });
        };
    }
    change!("World/spawn", |(w, _)| w.spawn());
    change!("World/despawn", |(w, e)| w.despawn(*e));
    change!("World/insert", |(w, e)| w.insert(*e, 2u32));
    change!("World/remove", |(w, e)| w.remove::<u32>(*e));
    change!("World/spawn/churn", |(w, e)| {
        w.despawn(*e).unwrap();
        w.spawn()
    });
    macro_rules! enqueue {
        ($name:literal,$op:expr) => {
            c.bench_function($name, |b| {
                b.iter_batched_ref(Commands::default, $op, BatchSize::SmallInput)
            });
        };
    }
    enqueue!("Commands/spawn", |q| q.spawn(1u8));
    enqueue!("Commands/despawn", |q| q.despawn(e));
    enqueue!("Commands/insert", |q| q.insert(e, 1u8));
    enqueue!("Commands/remove", |q| q.remove::<u32>(e));
    c.bench_function("Commands/flush", |b| {
        b.iter_batched_ref(
            || {
                let mut q = Commands::default();
                q.spawn(1u8);
                (q, World::default())
            },
            |(q, w)| q.flush(w),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Schedule/add", |b| {
        b.iter_batched_ref(
            Schedule::<()>::default,
            |s| s.add(Phase::Input, |_, _, _| {}),
            BatchSize::SmallInput,
        )
    });
    let mut s = Schedule::default();
    s.add(Phase::Input, |_, _, q| q.spawn(1u8));
    c.bench_function("Schedule/run", |b| {
        b.iter_batched_ref(World::default, |w| s.run(w, &mut ()), BatchSize::SmallInput)
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
