use std::collections::{BTreeSet, HashSet};
use vonk_id::{Handle, HandlePool, HandlePoolSnapshot, PoolSnapshotError, SlotState};

struct Entity;

#[test]
fn parts_round_trip_without_marker_bounds() {
    assert_eq!(Handle::<Entity>::from_parts(0, 0), None);
    let high = Handle::<Entity>::from_parts(u32::MAX, u32::MAX).unwrap();
    assert_eq!(high.slot(), u32::MAX);
    assert_eq!(high.generation(), u32::MAX);
    let low = Handle::from_parts(0, 1).unwrap();
    assert!(low < high);
    assert_eq!(HashSet::from([high, low, high]).len(), 2);
}

#[test]
fn reuse_follows_reverse_release_order_and_invalidates_old_handles() {
    let mut pool = HandlePool::<Entity>::default();
    let first = pool.allocate().unwrap();
    let second = pool.allocate().unwrap();
    assert_eq!(Some(first), Handle::from_parts(0, 1));
    assert_eq!(Some(second), Handle::from_parts(1, 1));
    assert!(pool.release(second));
    assert!(!pool.release(second));
    assert!(pool.contains(first));
    assert!(pool.release(first));
    assert!(!pool.contains(first));
    let replacement = pool.allocate().unwrap();
    assert_eq!(Some(replacement), Handle::from_parts(0, 2));
    assert!(!pool.contains(first));
    assert!(!pool.release(first));
    assert!(pool.contains(replacement));
    assert_eq!(pool.allocate(), Handle::from_parts(1, 2));
    assert_eq!(pool.allocate(), Handle::from_parts(2, 1));
}

#[test]
fn unknown_and_future_handles_cannot_release_an_occupant() {
    let mut pool = HandlePool::<Entity>::default();
    let live = pool.allocate().unwrap();
    for other in [Handle::from_parts(u32::MAX, 1), Handle::from_parts(0, 2)] {
        let other = other.unwrap();
        assert!(!pool.contains(other));
        assert!(!pool.release(other));
    }
    assert!(pool.contains(live));
}

#[test]
fn last_generation_retires_permanently() {
    let image = HandlePoolSnapshot {
        slots: vec![SlotState::Occupied(u32::MAX - 1)],
        free: vec![],
    };
    let mut pool = HandlePool::<Entity>::from_snapshot(image).unwrap();
    let old = Handle::from_parts(0, u32::MAX - 1).unwrap();
    assert!(pool.release(old));
    let last = pool.allocate().unwrap();
    assert_eq!(Some(last), Handle::from_parts(0, u32::MAX));
    assert!(pool.release(last));
    assert!(!pool.release(last));
    assert_eq!(pool.snapshot().slots, [SlotState::Retired]);
    let mut restored = HandlePool::<Entity>::from_snapshot(pool.snapshot()).unwrap();
    assert!(!restored.contains(last));
    assert_eq!(restored.allocate(), Handle::from_parts(1, 1));
}

#[test]
fn restore_preserves_non_sorted_free_stack_and_live_slots() {
    let mut pool = HandlePool::<Entity>::default();
    let handles = [(); 4].map(|()| pool.allocate().unwrap());
    for i in [2, 0, 3] {
        assert!(pool.release(handles[i]));
    }
    let image = pool.snapshot();
    assert_eq!(image.free, [2, 0, 3]);
    let mut restored = HandlePool::<Entity>::default();
    restored.restore(image).unwrap();
    assert!(restored.contains(handles[1]));
    for slot in [3, 0, 2] {
        let expected = Handle::from_parts(slot, 2);
        assert_eq!(pool.allocate(), expected);
        assert_eq!(restored.allocate(), expected);
    }
    assert_eq!(pool.snapshot(), restored.snapshot());
}

#[test]
fn invalid_images_leave_live_pool_and_reuse_order_untouched() {
    use PoolSnapshotError::{InvalidFreeList, InvalidGeneration};
    use SlotState::{Free, Occupied, Retired};

    let mut pool = HandlePool::<Entity>::default();
    let live = pool.allocate().unwrap();
    let spare = pool.allocate().unwrap();
    assert!(pool.release(spare));
    let before = pool.snapshot();
    for (slots, free, error) in [
        (vec![Occupied(0)], vec![], InvalidGeneration),
        (vec![Free(0)], vec![0], InvalidGeneration),
        (vec![Free(1)], vec![0], InvalidGeneration),
        (vec![Free(2)], vec![], InvalidFreeList),
        (vec![Free(2), Free(3)], vec![1, 1], InvalidFreeList),
        (vec![Free(2)], vec![u32::MAX], InvalidFreeList),
        (vec![Occupied(1), Free(2)], vec![0], InvalidFreeList),
        (vec![Retired, Free(2)], vec![0], InvalidFreeList),
        (vec![], vec![0], InvalidFreeList),
    ] {
        let image = HandlePoolSnapshot { slots, free };
        assert_eq!(pool.restore(image), Err(error));
        assert_eq!(pool.snapshot(), before);
        assert!(pool.contains(live));
    }
    assert_eq!(pool.allocate(), Handle::from_parts(1, 2));
}

#[test]
fn generated_operations_match_live_set_and_restored_suffix() {
    let mut pool = HandlePool::<Entity>::default();
    let mut live = BTreeSet::new();
    let mut history = Vec::new();
    let mut seen = HashSet::new();
    let mut seed = 0x564f_4e4b_u32;

    for _ in 0..32 {
        let mut replay = HandlePool::<Entity>::from_snapshot(pool.snapshot()).unwrap();
        for _ in 0..128 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let index = (seed >> 8) as usize;
            if live.is_empty() || seed % 5 < 2 {
                let handle = pool.allocate().unwrap();
                assert_eq!(replay.allocate(), Some(handle));
                assert!(seen.insert(handle));
                assert!(
                    live.iter()
                        .all(|other: &Handle<Entity>| other.slot() != handle.slot())
                );
                live.insert(handle);
                history.push(handle);
            } else {
                let handle = if seed % 5 == 2 {
                    history[index % history.len()]
                } else {
                    *live.iter().nth(index % live.len()).unwrap()
                };
                let expected = live.remove(&handle);
                assert_eq!(pool.release(handle), expected);
                assert_eq!(replay.release(handle), expected);
            }
            let probe = history[index % history.len()];
            assert_eq!(pool.contains(probe), live.contains(&probe));
            assert_eq!(replay.contains(probe), live.contains(&probe));
        }
        assert_eq!(pool.snapshot(), replay.snapshot());
        for &handle in &history {
            assert_eq!(pool.contains(handle), live.contains(&handle));
        }
    }
}
