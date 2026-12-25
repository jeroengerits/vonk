use vonk_collision::{CollisionPair, Query};
use vonk_geometry::Aabb2;
use vonk_math::Point2;
use vonk_spatial::SweepAndPrune;

/// Uses broad-phase candidate pairs to drive exact contact queries.
fn main() -> Result<(), vonk_collision::CollisionError> {
    let q = Query::default();
    let a = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let b = Aabb2::try_new(Point2::new(1.5, 0.), Point2::new(3., 2.)).unwrap();
    let patch = q.manifold(&a, &b)?.expect("boxes overlap");
    let p = q.penetration(&a, &b)?.expect("boxes overlap");
    println!("{} contacts, depth {}", patch.contacts.len(), p.depth);
    let offset = p.try_translation_vector()?;
    let moved = Aabb2::try_new(b.min() + offset, b.max() + offset).unwrap();
    assert_eq!(q.penetration(&a, &moved)?.expect("boxes touch").depth, 0.);

    let objects = [
        (a, [0.; 2]),
        (
            Aabb2::try_new(Point2::new(5., 0.), Point2::new(6., 1.)).unwrap(),
            [-6., 0.],
        ),
    ];
    let mut sweep = SweepAndPrune::<2>::default();
    for (i, (shape, d)) in objects.iter().enumerate() {
        sweep.insert(i as u64, q.swept_bounds2(shape, *d)?).unwrap();
    }
    let candidates = sweep.overlapping_pairs().into_iter().map(|(a, b)| {
        let (x, dx) = objects[a as usize];
        let (y, dy) = objects[b as usize];
        (CollisionPair { a, b }, q.time_of_impact(&x, dx, &y, dy))
    });
    let (pair, hit) = q.first_impact(candidates)?.expect("boxes collide");
    assert_eq!(hit.time, 0.5);
    println!("{pair:?} first touches at {}", hit.time);
    Ok(())
}
