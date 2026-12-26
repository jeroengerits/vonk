use vonk_ecs::World;
use vonk_hierarchy::{children, parent, reparent, world_transform};
use vonk_math::{Affine2, Matrix2, Vector2};

#[test]
fn composes_parent_first_and_rejects_cycles_atomically() {
    let mut w = World::default();
    let [a, b, c] = std::array::from_fn(|_| w.spawn().unwrap());
    w.insert(
        a,
        Affine2::new(Matrix2::IDENTITY * 2., Vector2::new(1., 0.)),
    )
    .unwrap();
    w.insert(c, Affine2::new(Matrix2::IDENTITY, Vector2::new(3., 1.)))
        .unwrap();
    assert!(reparent(&mut w, b, Some(a)));
    assert!(reparent(&mut w, c, Some(b)));
    assert!(!reparent(&mut w, a, Some(c)));
    assert!(!reparent(&mut w, b, Some(b)));
    assert_eq!(parent(&w, b), Some(a));
    assert_eq!(children(&w, b).collect::<Vec<_>>(), [c]);
    assert_eq!(
        world_transform(&w, c).unwrap().translation,
        Vector2::new(7., 2.)
    );
}

#[test]
fn stale_links_never_follow_reused_slots() {
    let mut w = World::default();
    let [a, b, c] = std::array::from_fn(|_| w.spawn().unwrap());
    assert!(reparent(&mut w, b, Some(a)));
    w.despawn(a).unwrap();
    let replacement = w.spawn().unwrap();
    assert_eq!(a.parts().0, replacement.parts().0);
    assert_eq!(world_transform(&w, b), None);
    assert!(!reparent(&mut w, c, Some(b)));
    assert!(!reparent(&mut w, a, None));
    assert!(reparent(&mut w, b, None));
    assert_eq!(world_transform(&w, b), Some(Affine2::IDENTITY));
}
