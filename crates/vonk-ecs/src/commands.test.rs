use vonk_ecs::*;

#[path = "../tests/support/scene.rs"]
mod scene;

#[test]
fn queued_edits_are_invisible_until_flush_and_stale_failures_do_not_stop_later_work() {
    let (mut world, target) = scene::scene();
    let mut queue = Commands::default();
    queue.insert(target, 20u32);
    assert_eq!(world.get::<u32>(target), Some(&10));
    assert!(queue.flush(&mut world).is_empty());
    assert_eq!(world.get::<u32>(target), Some(&20));
    queue.remove::<u32>(target);
    queue.remove::<u32>(target);
    assert_eq!(world.get::<u32>(target), Some(&20));
    assert!(queue.flush(&mut world).is_empty());
    assert_eq!(world.get::<u32>(target), None);
    assert_eq!(world.get::<u16>(target), Some(&2));

    let (mut world, target) = scene::scene();
    queue.despawn(target);
    queue.spawn(10u32);
    queue.insert(target, 20u32);
    queue.remove::<u32>(target);
    queue.spawn(12u32);
    assert!(world.contains(target));
    assert_eq!(world.resolve((4, 3)), None);
    assert_eq!(world.resolve((1, 2)), None);
    assert_eq!(queue.flush(&mut world), [Error::Stale, Error::Stale]);
    assert!(!world.contains(target));
    let replacement = world.resolve((4, 3)).unwrap();
    assert_eq!(world.get::<u32>(replacement), Some(&10));
    assert_eq!(world.get::<u16>(replacement), None);
    let last = world.resolve((1, 2)).unwrap();
    assert_eq!(world.get::<u32>(last), Some(&12));
    assert!(queue.flush(&mut world).is_empty());
    assert_eq!(world.query::<u32>().count(), 4);
}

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
