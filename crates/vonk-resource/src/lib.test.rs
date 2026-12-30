use vonk_resource::{ResourceError, ResourceStore};

#[test]
fn stock_diagnostics_preserve_kind_and_constraint() {
    let _: ResourceStore<u8> = ResourceStore::default();
    for (error, reason) in [
        (ResourceError::DuplicateKind(7), "already declared"),
        (ResourceError::EmptyUnit(7), "empty base unit"),
        (ResourceError::UnknownKind(7), "undeclared kind"),
        (ResourceError::InsufficientSupply(7), "insufficient supply"),
        (ResourceError::CapacityExceeded(7), "capacity exceeded"),
        (ResourceError::Overflow(7), "quantity overflow"),
    ] {
        assert_eq!(error.to_string(), format!("resource 7: {reason}"));
    }
}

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
fn undeclared_stock_differs_from_an_empty_bin() {
    let mut store = ResourceStore::new();
    assert_eq!(store.available(Ore), None);
    assert_eq!(store.unit(Ore), None);
    assert_eq!(store.capacity(Ore), None);
    store.declare(Ore, "g", 10).unwrap();
    assert_eq!(store.available(Ore), Some(0));
    assert_eq!(store.unit(Ore), Some("g"));
    assert_eq!(store.capacity(Ore), Some(10));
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

#[path = "../tests/support/stock.rs"]
mod stock;

#[test]
fn numeric_kinds_distinguish_missing_empty_and_partly_filled_bins() {
    let empty = ResourceStore::<i32>::new();
    assert_eq!(empty.unit(0), None);
    assert_eq!(empty.capacity(0), None);
    assert_eq!(empty.available(0), None);

    let mut store = stock::store();
    assert_eq!(store.unit(0), Some("g"));
    assert_eq!(store.capacity(0), Some(100));
    assert_eq!(store.available(0), Some(50));
    assert_eq!(store.unit(1), Some("bar"));
    assert_eq!(store.capacity(1), Some(10));
    assert_eq!(store.available(1), Some(0));
    assert_eq!(store.declare(2, "  ", 100), Err(EmptyUnit(2)));
    assert_eq!(store.available(2), None);
    store.declare(2, "ml", 100).unwrap();
    assert_eq!(store.declare(2, "l", 1), Err(DuplicateKind(2)));
    assert_eq!(store.unit(2), Some("ml"));
    assert_eq!(store.capacity(2), Some(100));
    assert_eq!(store.available(2), Some(0));
}

#[test]
fn five_gram_changes_start_from_the_same_balance_and_fail_atomically() {
    let mut added = stock::store();
    added.produce(0, 5).unwrap();
    assert_eq!(added.available(0), Some(55));
    let before = added.clone();
    assert_eq!(added.produce(0, 46), Err(CapacityExceeded(0)));
    assert_eq!(added.produce(0, u64::MAX), Err(Overflow(0)));
    assert_eq!(added, before);

    let mut withdrawn = stock::store();
    withdrawn.consume(0, 5).unwrap();
    assert_eq!(withdrawn.available(0), Some(45));
    let before = withdrawn.clone();
    assert_eq!(withdrawn.consume(0, 46), Err(InsufficientSupply(0)));
    assert_eq!(withdrawn, before);
    withdrawn.consume(0, 45).unwrap();
    assert_eq!(withdrawn.available(0), Some(0));
}

#[test]
fn repeated_outputs_commit_at_capacity_and_roll_back_both_balances_above_it() {
    let original = stock::store();
    for (case, outputs) in stock::OUTPUTS {
        let expected = match case {
            "success" => Some(5),
            "exact_capacity" => Some(10),
            "rollback" => None,
            _ => panic!("missing expected balance for {case}"),
        };
        let mut store = original.clone();
        let result = store.convert(&stock::INPUTS, &outputs);
        if let Some(bars) = expected {
            assert_eq!(result, Ok(()), "{case}");
            assert_eq!(store.available(0), Some(25), "{case}");
            assert_eq!(store.available(1), Some(bars), "{case}");
        } else {
            assert_eq!(result, Err(CapacityExceeded(1)), "{case}");
            assert_eq!(store, original, "{case}");
        }
    }

    let mut full = original;
    full.produce(1, 10).unwrap();
    let before = full.clone();
    assert_eq!(
        full.convert(&stock::INPUTS, &[(1, 1)]),
        Err(CapacityExceeded(1))
    );
    assert_eq!(full, before);
}
