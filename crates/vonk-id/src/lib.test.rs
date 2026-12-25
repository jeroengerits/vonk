use std::collections::BTreeMap;
use vonk_id::{
    Handle, HandlePool, HandlePoolSnapshot, Id, IdGenerator, PoolSnapshotError, SlotState,
};

struct Body;

#[test]
fn snapshot_diagnostics_identify_which_invariant_failed() {
    for (error, field) in [
        (PoolSnapshotError::InvalidGeneration, "generation"),
        (PoolSnapshotError::InvalidFreeList, "free slot"),
        (PoolSnapshotError::TooManySlots, "slot index"),
    ] {
        assert!(error.to_string().contains(field));
    }
}

#[test]
fn spatial_keys_resolve_only_current_contacts() {
    let mut ids = IdGenerator::<Body>::default();
    let mut pool = HandlePool::<Body>::default();
    let mut by_key = BTreeMap::<u64, Handle<Body>>::new();
    let old: Id<Body> = ids.issue().unwrap();
    let contact = pool.allocate().unwrap();
    by_key.insert(old.get(), contact);
    assert!(pool.release(contact));
    let new = ids.issue().unwrap();
    let current = pool.allocate().unwrap();
    by_key.insert(new.get(), current);
    assert_eq!(contact.slot(), current.slot());
    let resolve = |key| by_key.get(&key).copied().filter(|h| pool.contains(*h));
    assert_eq!(resolve(old.get()), None);
    assert_eq!(resolve(new.get()), Some(current));
}

#[test]
fn rollback_can_reissue_the_same_handle_in_a_new_domain() -> Result<(), PoolSnapshotError> {
    let mut pool = HandlePool::<Body>::default();
    let checkpoint: HandlePoolSnapshot = pool.snapshot();
    let discarded = pool.allocate().unwrap();
    pool.restore(checkpoint)?;
    assert!(!pool.contains(discarded));
    let replayed = pool.allocate().unwrap();
    assert_eq!(discarded, replayed);
    assert_eq!(pool.snapshot().slots, [SlotState::Occupied(1)]);
    Ok(())
}
