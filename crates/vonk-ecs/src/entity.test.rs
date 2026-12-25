use vonk_ecs::*;
#[test]
fn identity_is_world_local() {
    let mut a = World::default();
    let mut b = World::default();
    let e = a.spawn().unwrap();
    let f = b.spawn().unwrap();
    assert_eq!(e.parts(), f.parts());
    assert_ne!(e, f);
    assert!(!b.contains(e));
    assert_eq!(b.insert(e, 4), Err(Error::Stale));
}
