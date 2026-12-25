use vonk_ecs::*;
#[test]
fn stale_writes_do_not_affect_recycled_entities() {
    let mut w = World::default();
    let a = w.spawn().unwrap();
    let mut q = Commands::default();
    q.despawn(a);
    q.spawn(12);
    q.insert(a, 99);
    q.remove::<i32>(a);
    assert_eq!(q.flush(&mut w), [Error::Stale, Error::Stale]);
    assert_eq!(w.query::<i32>().next().unwrap().1, &12);
}
