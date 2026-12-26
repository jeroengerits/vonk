use vonk_resource::{ResourceError, ResourceStore};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Kind {
    Ore,
    Metal,
    Slag,
    Water,
}

use Kind::{Metal, Ore, Slag, Water};
use ResourceError::*;

fn furnace() -> ResourceStore<Kind> {
    let mut store = ResourceStore::new();
    store.declare(Ore, "g", 10).unwrap();
    store.declare(Metal, "bar", 3).unwrap();
    store.declare(Slag, "g", 2).unwrap();
    store.produce(Ore, 10).unwrap();
    store
}

#[test]
fn declarations_preserve_units_limits_and_existing_stock() {
    let mut store = furnace();
    assert_eq!(store.declare(Ore, "kg", 1), Err(DuplicateKind(Ore)));
    assert_eq!(store.unit(Ore), Some("g"));
    assert_eq!(store.capacity(Ore), Some(10));
    assert_eq!(store.available(Ore), Some(10));
    assert_eq!(store.declare(Water, "  ", 1), Err(EmptyUnit(Water)));
    assert_eq!(store.unit(Water), None);
    assert_eq!(store.capacity(Water), None);
    assert_eq!(store.available(Water), None);
}

#[test]
fn exact_exhaustion_and_full_capacity_are_valid() {
    let mut store = furnace();
    assert_eq!(store.produce(Ore, 1), Err(CapacityExceeded(Ore)));
    store.consume(Ore, 10).unwrap();
    assert_eq!(store.consume(Ore, 1), Err(InsufficientSupply(Ore)));
    assert_eq!(store.available(Ore), Some(0));
    store.produce(Ore, 10).unwrap();
    assert_eq!(store.available(Ore), Some(10));
}

#[test]
fn zero_amounts_require_declared_kinds_even_with_zero_capacity() {
    let mut store = furnace();
    assert_eq!(store.produce(Water, 0), Err(UnknownKind(Water)));
    assert_eq!(store.consume(Water, 0), Err(UnknownKind(Water)));
    store.declare(Water, "ml", 0).unwrap();
    store.convert(&[(Water, 0)], &[(Water, 0)]).unwrap();
    store.convert(&[], &[]).unwrap();
    assert_eq!(store.produce(Water, 1), Err(CapacityExceeded(Water)));
    assert_eq!(store.available(Water), Some(0));
}

#[test]
fn repeated_entries_share_balances_and_consumption_frees_space() {
    let mut store = furnace();
    store
        .convert(&[(Ore, 3), (Ore, 2)], &[(Metal, 1), (Ore, 4), (Metal, 2)])
        .unwrap();
    assert_eq!(store.available(Ore), Some(9));
    assert_eq!(store.available(Metal), Some(3));
    assert_eq!(store.available(Slag), Some(0));
}

#[test]
fn inputs_must_be_available_before_any_outputs() {
    let mut store = furnace();
    let before = store.clone();
    assert_eq!(
        store.convert(&[(Ore, 6), (Ore, 5)], &[(Ore, 1)]),
        Err(InsufficientSupply(Ore))
    );
    assert_eq!(store, before);
}

#[test]
fn first_error_follows_slice_order() {
    let mut store = furnace();
    assert_eq!(
        store.convert(&[(Water, 1), (Metal, 1)], &[(Ore, 1)]),
        Err(UnknownKind(Water))
    );
    assert_eq!(
        store.convert(&[(Metal, 1), (Water, 1)], &[(Ore, 1)]),
        Err(InsufficientSupply(Metal))
    );
}

#[test]
fn last_output_failure_rolls_back_every_kind() {
    let mut store = furnace();
    let before = store.clone();
    assert_eq!(
        store.convert(&[(Ore, 10)], &[(Slag, 2), (Metal, 3), (Slag, 1)]),
        Err(CapacityExceeded(Slag))
    );
    assert_eq!(store, before);
}

#[test]
fn overflow_preserves_stock_for_single_and_repeated_outputs() {
    let mut store = furnace();
    store.declare(Water, "ml", u64::MAX).unwrap();
    store.produce(Water, u64::MAX).unwrap();
    assert_eq!(store.produce(Water, 1), Err(Overflow(Water)));
    store.consume(Water, u64::MAX).unwrap();
    let before = store.clone();
    assert_eq!(
        store.convert(&[(Ore, 1)], &[(Water, u64::MAX), (Water, 1)]),
        Err(Overflow(Water))
    );
    assert_eq!(store, before);
}
