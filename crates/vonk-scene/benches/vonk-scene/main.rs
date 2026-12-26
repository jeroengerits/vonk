use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
fn benches(c: &mut Criterion) {
    use vonk_scene::{SceneStack, Transition};
    let setup = || {
        let mut s = SceneStack::default();
        s.apply(Transition::Push(1), |_, _| {});
        s
    };
    c.bench_function("SceneStack/active", |b| {
        b.iter_batched_ref(setup, |s| s.active().copied(), BatchSize::SmallInput)
    });
    c.bench_function("SceneStack/apply", |b| {
        b.iter_batched_ref(
            setup,
            |s| s.apply(Transition::Pop, |_, _| {}),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
