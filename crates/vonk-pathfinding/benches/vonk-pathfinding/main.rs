use criterion::{Criterion, criterion_group, criterion_main};
fn benches(c: &mut Criterion) {
    #[cfg(feature = "ai")]
    navigation(c);
    let mut map = [[0u8; 16]; 16];
    for row in &mut map[..15] {
        row[8] = 1;
    }
    c.bench_function("Pathfinding/next_step", |b| {
        b.iter(|| {
            vonk_pathfinding::next_step(std::hint::black_box(&map), (0, 0), (15, 0), |cell| {
                *cell == 0
            })
        })
    });
    c.bench_function("Pathfinding/next_step_by", |b| {
        b.iter(|| {
            vonk_pathfinding::next_step_by(0u8, 63, |i| [i.wrapping_sub(1), i.wrapping_add(1)])
        })
    });
}
#[cfg(feature = "ai")]
fn navigation(c: &mut Criterion) {
    use criterion::BatchSize;
    use vonk_geometry::Triangle3;
    use vonk_math::{Point3 as P, Vector3 as V};
    use vonk_pathfinding::{Agent, Behavior, NavMesh, Status, visible};
    let a = P::ORIGIN;
    let b = a + V::X;
    let d = a + V::Z;
    let end = b + V::Z;
    let faces = vec![
        Triangle3::try_new(a, b, d).unwrap(),
        Triangle3::try_new(b, d, end).unwrap(),
    ];
    c.bench_function("NavMesh/new", |b| {
        b.iter_batched(|| faces.clone(), NavMesh::new, BatchSize::SmallInput)
    });
    let mesh = NavMesh::new(faces).unwrap();
    c.bench_function("NavMesh/route", |b| b.iter(|| mesh.route(a, end, 0.1, &[])));
    let spawn = || Agent::new(std::hint::black_box(a), 1., 0.1).unwrap();
    c.bench_function("Agent/new", |b| b.iter(spawn));
    let mut agent = spawn();
    c.bench_function("Agent/plan", |b| {
        b.iter_batched_ref(
            spawn,
            |agent| agent.plan(&mesh, end, &[]),
            BatchSize::SmallInput,
        )
    });
    agent.plan(&mesh, end, &[]);
    c.bench_function("Agent/position", |b| {
        b.iter(|| std::hint::black_box(&agent).position())
    });
    c.bench_function("Agent/advance", |b| {
        b.iter_batched_ref(
            || agent.clone(),
            |agent| agent.advance(0.1, &[], &[]),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Perception/visible", |b| {
        b.iter(|| visible(a, V::X, end, 2., 0.5, &[]))
    });
    let tree = Behavior::Sequence(vec![
        Behavior::Leaf(Status::Success),
        Behavior::Leaf(Status::Running),
    ]);
    c.bench_function("Behavior/tick", |b| b.iter(|| tree.tick(&mut |s| *s)));
}
criterion_group!(group, benches);
criterion_main!(group);
