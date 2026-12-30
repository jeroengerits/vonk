use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_math::Point2;
use vonk_network::Network;

fn network(c: &mut Criterion) {
    let mut net = Network::new();
    let a = net.add_junction(Point2::new(0., 0.)).unwrap();
    let b = net.add_junction(Point2::new(4., 2.)).unwrap();
    let edge = net.add_segment(b, a).unwrap();
    let low = net.add_junction(Point2::new(1., -2.)).unwrap();
    let high = net.add_junction(Point2::new(1., 3.)).unwrap();
    net.add_segment(low, high).unwrap();
    net.add_segment(high, low).unwrap();
    let west = net.add_junction(Point2::new(20., 8.)).unwrap();
    let east = net.add_junction(Point2::new(24., 8.)).unwrap();
    net.add_segment(west, east).unwrap();
    let point = Point2::new(1., 0.5);
    net.add_junction(point).unwrap();
    let mut split = net.clone();
    let (mid, _) = split.split(edge, point).unwrap();

    c.bench_function("Network/new", |b| b.iter(Network::new));
    c.bench_function("Network/default", |b| b.iter(Network::default));
    c.bench_function("Network/junctions", |b| {
        b.iter(|| {
            black_box(&split).junctions().for_each(|item| {
                let _ = black_box(item);
            })
        })
    });
    c.bench_function("Network/segments", |b| {
        b.iter(|| {
            black_box(&split).segments().for_each(|item| {
                let _ = black_box(item);
            })
        })
    });
    c.bench_function("Network/position", |b| {
        b.iter(|| split.position(black_box(mid)))
    });
    c.bench_function("Network/endpoints", |b| {
        b.iter(|| net.endpoints(black_box(edge)))
    });
    c.bench_function("Network/incident", |b| {
        b.iter(|| split.incident(black_box(mid)))
    });
    c.bench_function("Network/connected", |bencher| {
        bencher.iter(|| split.connected(black_box(a), black_box(b)))
    });
    c.bench_function("Network/add_junction", |b| {
        b.iter_batched_ref(
            || net.clone(),
            |n| n.add_junction(black_box(point)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Network/add_segment", |bencher| {
        bencher.iter_batched_ref(
            || net.clone(),
            |n| n.add_segment(black_box(a), black_box(b)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Network/split", |b| {
        b.iter_batched_ref(
            || net.clone(),
            |n| n.split(black_box(edge), black_box(point)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Network/merge", |b| {
        b.iter_batched_ref(
            || split.clone(),
            |n| n.merge(black_box(mid)),
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(benches, network);
criterion_main!(benches);
