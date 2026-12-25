use vonk_ecs::*;
#[test]
fn released_slots_restore_in_order() {
    let mut w = World::default();
    let a = w.spawn().unwrap();
    let b = w.spawn().unwrap();
    w.despawn(a).unwrap();
    assert_eq!(w.despawn(a), Err(Error::Stale));
    let mut copy = World::restore(w.snapshot()).unwrap();
    assert!(!copy.contains(b));
    assert!(copy.resolve(b.parts()).is_some());
    assert!(copy.resolve(a.parts()).is_none());
    let n = w.spawn().unwrap();
    assert_ne!(n, a);
    assert_eq!(n.parts(), copy.spawn().unwrap().parts());
}
