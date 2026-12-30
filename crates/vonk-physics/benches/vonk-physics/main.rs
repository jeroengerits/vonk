use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_math::{Point2, Point3, Vector2, Vector3};
use vonk_physics::{Body, Body3, Collider, Collider3, step, step3};

#[path = "../../tests/support/motion.rs"]
mod motion;

fn benches(c: &mut Criterion) {
    use vonk_physics::{Character3, CharacterConfig, CharacterInput};
    let ground = [Body3::new(
        Point3::new(0., -1., 0.),
        Collider3::Box(Vector3::new(5., 1., 5.)),
        0.,
    )];
    let command = CharacterInput {
        velocity: Vector3::X,
        jump: false,
    };
    c.bench_function("Character3/step", |b| {
        b.iter_batched_ref(
            Character3::default,
            |c| c.step(&ground, CharacterConfig::default(), command, 1. / 60.),
            BatchSize::SmallInput,
        )
    });
    use vonk_physics::{Joint3, JointKind, step3_with_joints};
    let joints = [Joint3 {
        bodies: [0, 1],
        anchors: [Vector3::ZERO; 2],
        kind: JointKind::Distance { length: 2. },
    }];
    c.bench_function("Physics/step3_with_joints", |b| {
        b.iter_batched_ref(
            || {
                [
                    Body3::new(Point3::ORIGIN, Collider3::Sphere(0.5), 0.),
                    Body3::new(Point3::new(2., 0., 0.), Collider3::Sphere(0.5), 1.),
                ]
            },
            |pair| step3_with_joints(pair, -Vector3::Y, 0.01, &joints),
            BatchSize::SmallInput,
        )
    });
    let cube = || Body3::new(Point3::ORIGIN, Collider3::Box(Vector3::ONE), 1.);
    c.bench_function("Body3/new", |b| b.iter(cube));
    c.bench_function("Body3/impulse_at", |b| {
        b.iter_batched_ref(
            cube,
            |body| body.impulse_at(Vector3::X, Point3::new(0., 1., 0.)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Physics/step3", |b| {
        b.iter_batched_ref(
            || {
                let mut floor = cube();
                floor.mass = 0.;
                floor.position.y = -2.;
                [floor, cube()]
            },
            |pair| step3(pair, -Vector3::Y, 0.01),
            BatchSize::SmallInput,
        )
    });
    let position = Point2::new(-3., 5.);
    let shape = Collider::Circle(1.5);
    c.bench_function("Body/new", |b| {
        b.iter(|| Body::new(position, shape, std::hint::black_box(2.)))
    });
    let impulse = Vector2::new(6., -4.);
    c.bench_function("Body/impulse", |b| {
        b.iter_batched_ref(
            motion::moving_body,
            |body| body.impulse(impulse),
            BatchSize::SmallInput,
        )
    });
    let gravity = Vector2::new(0., 2.);
    c.bench_function("Physics/step", |b| {
        b.iter_batched_ref(
            motion::approaching_pair,
            |bodies| step(bodies, gravity, 0.5),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
