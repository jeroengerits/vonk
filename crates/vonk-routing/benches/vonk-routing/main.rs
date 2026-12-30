use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_routing::{RouteCache, route};

fn routing(c: &mut Criterion) {
    let mut graph = vec![vec![]; 256];
    for (source, row) in graph.iter_mut().enumerate().take(255) {
        row.extend([(source + 1, 1), (255, 300)]);
    }
    c.bench_function("Route/route", |b| {
        b.iter(|| route(black_box(&graph), 0, 255, &[]))
    });
    let blocked = &[(128, 0)];
    c.bench_function("Route/route/blocked", |b| {
        b.iter(|| route(black_box(&graph), 0, 255, blocked))
    });
    c.bench_function("RouteCache/default", |b| b.iter(RouteCache::default));
    c.bench_function("RouteCache/route/miss", |b| {
        b.iter_batched_ref(
            RouteCache::default,
            |cache| cache.route(black_box(&graph), 1, 0, 255, &[]),
            BatchSize::SmallInput,
        )
    });
    let mut cache = RouteCache::default();
    cache.route(&graph, 1, 0, 255, &[]).unwrap();
    cache.route(&graph, 1, 255, 0, &[]).unwrap();
    c.bench_function("RouteCache/route/hit", |b| {
        b.iter(|| cache.route(black_box(&graph), 1, 0, 255, &[]))
    });
    c.bench_function("RouteCache/route/unreachable_hit", |b| {
        b.iter(|| cache.route(black_box(&graph), 1, 255, 0, &[]))
    });
}

criterion_group!(benches, routing);
criterion_main!(benches);
