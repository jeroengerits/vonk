use std::collections::HashSet;
use vonk_id::{Id, IdGenerator};

struct Entity;

#[test]
fn raw_ids_reject_zero_and_preserve_order_without_marker_bounds() {
    assert_eq!(Id::<Entity>::new(0), None);
    let first = Id::<Entity>::new(1).unwrap();
    let last = Id::<Entity>::new(u64::MAX).unwrap();
    assert_eq!(last.get(), u64::MAX);
    assert!(first < last);
    assert_eq!(HashSet::from([first, last, first]).len(), 2);
}

#[test]
fn independent_domains_start_at_one() {
    let mut ids = IdGenerator::<Entity>::default();
    assert_eq!(ids.issue(), Id::new(1));
    assert_eq!(ids.issue(), Id::new(2));
    assert_eq!(IdGenerator::<Entity>::default().issue(), Id::new(1));
}

#[test]
fn last_id_is_issued_once_even_across_restore() {
    let mut ids = IdGenerator::<Entity>::from_snapshot(Some(u64::MAX - 1)).unwrap();
    assert_eq!(ids.issue(), Id::new(u64::MAX - 1));
    assert_eq!(ids.snapshot(), Some(u64::MAX));
    assert_eq!(ids.issue(), Id::new(u64::MAX));
    assert_eq!(ids.snapshot(), None);
    assert_eq!(ids.issue(), None);
    assert_eq!(ids.issue(), None);
    let mut restored = IdGenerator::<Entity>::from_snapshot(ids.snapshot()).unwrap();
    assert_eq!(restored.issue(), None);
}

#[test]
fn restore_rejects_zero_and_replays_the_same_suffix() {
    assert!(IdGenerator::<Entity>::from_snapshot(Some(0)).is_err());
    let mut ids = IdGenerator::<Entity>::default();
    assert_eq!(ids.issue(), Id::new(1));
    let mut restored = IdGenerator::<Entity>::from_snapshot(ids.snapshot()).unwrap();
    for expected in 2..100 {
        assert_eq!(ids.issue(), Id::new(expected));
        assert_eq!(restored.issue(), Id::new(expected));
    }
}
