use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_flow::{FlowEdge, max_flow};

fn reroute(c: &mut Criterion) {
    let edges = [(0, 2), (0, 3), (1, 2)].map(|(from, to)| FlowEdge {
        from,
        to,
        capacity: 1,
    });
    let supply = [1, 1, 0, 0];
    let demand = [0, 0, 1, 1];
    c.bench_function("Flow/max_flow/reroute", |b| {
        b.iter(|| max_flow(black_box(&edges), black_box(&supply), black_box(&demand)))
    });
}

criterion_group!(benches, reroute);
criterion_main!(benches);
