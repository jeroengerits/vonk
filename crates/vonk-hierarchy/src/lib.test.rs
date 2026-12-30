use vonk_ecs::World;
use vonk_hierarchy::{children, parent, reparent, world_transform};
use vonk_math::{Affine2, Matrix2, Vector2};

#[path = "../tests/support/rig.rs"]
mod rig;

#[test]
fn moving_the_lamp_preserves_its_local_transform_and_updates_both_branches() {
    let rig::Rig {
        mut world,
        root,
        arm,
        mount,
        lamp,
    } = rig::rig();
    let local = Affine2::new(Matrix2::IDENTITY, Vector2::new(2., 4.));
    let on_arm = Affine2::new(
        Matrix2::new(Vector2::new(0., -1.), Vector2::new(1., 1.)),
        Vector2::new(5., 7.),
    );
    assert_eq!(parent(&world, lamp), Some(arm));
    assert_eq!(children(&world, root).collect::<Vec<_>>(), [arm, mount]);
    assert_eq!(world_transform(&world, lamp), Some(on_arm));

    assert!(!reparent(&mut world, arm, Some(lamp)));
    assert_eq!(parent(&world, arm), Some(root));
    assert_eq!(parent(&world, lamp), Some(arm));
    assert_eq!(children(&world, root).collect::<Vec<_>>(), [arm, mount]);
    assert_eq!(children(&world, arm).collect::<Vec<_>>(), [lamp]);
    assert_eq!(children(&world, lamp).next(), None);
    assert_eq!(world_transform(&world, lamp), Some(on_arm));

    assert!(reparent(&mut world, lamp, Some(mount)));
    assert_eq!(parent(&world, lamp), Some(mount));
    assert_eq!(children(&world, arm).next(), None);
    assert_eq!(children(&world, mount).collect::<Vec<_>>(), [lamp]);
    assert_eq!(world.get::<Affine2>(lamp), Some(&local));
    assert_eq!(
        world_transform(&world, lamp),
        Some(Affine2::new(
            Matrix2::new(Vector2::new(0., -1.), Vector2::X),
            Vector2::new(6., 0.),
        ))
    );
    assert!(reparent(&mut world, lamp, None));
    assert_eq!(parent(&world, lamp), None);
    assert_eq!(world_transform(&world, lamp), Some(local));
}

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
    assert_ne!(a, replacement);
    assert_eq!(parent(&w, b), Some(a));
    assert_eq!(children(&w, a).next(), None);
    assert_eq!(children(&w, replacement).next(), None);
    assert_eq!(world_transform(&w, b), None);
    assert!(!reparent(&mut w, c, Some(b)));
    assert_eq!(parent(&w, c), None);
    assert!(!reparent(&mut w, a, None));
    assert!(reparent(&mut w, b, None));
    assert_eq!(world_transform(&w, b), Some(Affine2::IDENTITY));
}
