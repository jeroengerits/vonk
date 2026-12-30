use vonk_ecs::*;

#[test]
fn world_errors_distinguish_capacity_handles_and_borrows() {
    assert_eq!(Error::Exhausted.to_string(), "entity slots exhausted");
    assert_eq!(Error::Stale.to_string(), "foreign or stale entity");
    assert_eq!(Error::Aliased.to_string(), "conflicting component access");
}

#[path = "../tests/support/scene.rs"]
mod scene;

#[test]
fn recycled_parts_resolve_only_in_the_current_world_and_generation() {
    let (mut world, target) = scene::scene();
    let (_, foreign) = scene::scene();
    assert_eq!(target.parts(), (4, 2));
    assert_eq!(foreign.parts(), target.parts());
    assert_ne!(target, foreign);
    assert!(world.contains(target));
    assert!(!world.contains(foreign));
    assert_eq!(world.resolve((4, 2)), Some(target));
    for parts in [(4, 1), (4, 0), (1, 2), (6, 1)] {
        assert_eq!(world.resolve(parts), None);
    }
    assert_eq!(world.get::<u32>(foreign), None);
    assert_eq!(world.get_mut::<u32>(foreign), None);
    assert_eq!(world.get::<u32>(target), Some(&10));
    let value = world.get_mut::<u32>(target).unwrap();
    assert_eq!(*value, 10);
    *value = 11;
    assert_eq!(world.get::<u32>(target), Some(&11));
    assert_eq!(world.get::<u16>(target), Some(&2));
    world.despawn(target).unwrap();
    assert!(!world.contains(target));
    let first = world.resolve((0, 1)).unwrap();
    assert_eq!(world.get::<u32>(first), Some(&40));
    assert_eq!(world.get::<u16>(first), Some(&3));
    assert_eq!(world.resolve((4, 2)), None);
    assert_eq!(world.despawn(target), Err(Error::Stale));
    let next = world.spawn().unwrap();
    assert_eq!(next.parts(), (4, 3));
    assert_eq!(world.get::<u32>(next), None);
    assert_eq!(world.get::<u16>(next), None);
    assert_eq!(world.query::<u32>().count(), 2);
    assert_eq!(world.query::<u16>().count(), 2);
    world.insert(next, 99u32).unwrap();
    assert_eq!(world.get_mut::<u32>(target), None);
    assert_eq!(world.get::<u32>(target), None);
    assert_eq!(world.get::<u32>(next), Some(&99));
}

#[test]
fn replacing_then_removing_a_component_preserves_the_moved_row() {
    let (mut world, target) = scene::scene();
    let first = world.resolve((0, 1)).unwrap();
    assert_eq!(world.insert(target, 20u32), Ok(Some(10)));
    assert_eq!(world.get::<u32>(target), Some(&20));
    assert_eq!(world.remove::<u32>(target), Ok(Some(20)));
    assert_eq!(world.remove::<u32>(target), Ok(None));
    assert_eq!(world.get::<u32>(target), None);
    assert_eq!(world.get::<u16>(target), Some(&2));
    assert_eq!(world.get::<u32>(first), Some(&40));
    assert_eq!(world.insert(target, 10u32), Ok(None));
    assert_eq!(world.remove::<u32>(target), Ok(Some(10)));
    world.despawn(target).unwrap();
    assert_eq!(world.remove::<u32>(target), Err(Error::Stale));
    assert_eq!(world.insert(target, 20u32), Err(Error::Stale));
}

#[test]
fn allocator_checkpoint_preserves_reuse_order_but_excludes_components() {
    use vonk_id::SlotState::{Free, Occupied};
    let mut empty = World::default();
    let first = empty.spawn().unwrap();
    assert_eq!(first.parts(), (0, 1));
    assert_eq!(empty.get::<u32>(first), None);

    let (mut world, target) = scene::scene();
    let mut image = world.snapshot();
    assert_eq!(
        image.slots,
        [
            Occupied(1),
            Free(2),
            Occupied(1),
            Occupied(1),
            Occupied(2),
            Free(2)
        ]
    );
    assert_eq!(image.free, [5, 1]);
    let mut copy = World::restore(image.clone()).unwrap();
    assert_eq!(copy.snapshot(), image);
    assert!(!copy.contains(target));
    for slot in [0, 2, 3, 4] {
        let parts = (slot, if slot == 4 { 2 } else { 1 });
        let live = copy.resolve(parts).unwrap();
        assert_eq!(live.parts(), parts);
        assert_eq!(copy.get::<u32>(live), None);
        assert_eq!(copy.get::<u16>(live), None);
        copy.insert(live, slot).unwrap();
    }
    assert_eq!(
        copy.query::<u32>().map(|(_, x)| *x).collect::<Vec<_>>(),
        [0, 2, 3, 4]
    );
    assert_eq!(world.get::<u32>(target), Some(&10));
    for parts in [(1, 2), (5, 2), (6, 1)] {
        assert_eq!(world.spawn().unwrap().parts(), parts);
        assert_eq!(copy.spawn().unwrap().parts(), parts);
    }
    image.free = vec![1, 1];
    assert!(matches!(
        World::restore(image),
        Err(vonk_id::PoolSnapshotError::InvalidFreeList)
    ));
}

#[test]
fn stale_mutable_lookup_cannot_edit_the_replacement() -> Result<(), Error> {
    let mut world = World::default();
    let old = world.spawn()?;
    world.insert(old, 42u16)?;
    world.despawn(old)?;
    let new = world.spawn()?;
    assert_eq!(old.parts().0, new.parts().0);
    world.insert(new, 10u16)?;
    assert!(world.get_mut::<u16>(old).is_none());
    *world.get_mut::<u16>(new).unwrap() += 1;
    assert_eq!(world.get::<u16>(new), Some(&11));
    Ok(())
}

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
