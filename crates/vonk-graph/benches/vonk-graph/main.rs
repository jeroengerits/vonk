use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_graph::Graph;

#[path = "../../tests/support/roads.rs"]
mod roads;

fn graph(c: &mut Criterion) {
    let roads = roads::with_bridge(4, 5);

    let mut group = c.benchmark_group("Graph");
    group.bench_function("new", |b| b.iter(|| Graph::new(black_box(256))));
    group.bench_function("node_count", |b| b.iter(|| black_box(&roads).node_count()));
    group.bench_function("add_directed", |b| {
        b.iter_batched_ref(
            || roads::diamond(5),
            |graph| graph.add_directed(0, 3, 9),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("add_bidirectional", |b| {
        b.iter_batched_ref(
            || roads::diamond(5),
            |graph| graph.add_bidirectional(0, 3, 5),
            BatchSize::SmallInput,
        );
    });
    group.bench_function("outgoing", |b| b.iter(|| roads.outgoing(black_box(0))));
    group.bench_function("reachable", |b| {
        b.iter(|| roads.reachable(0, black_box(255)))
    });
    group.bench_function("weak_components", |b| {
        b.iter(|| black_box(&roads).weak_components())
    });
}

criterion_group!(benches, graph);
criterion_main!(benches);
