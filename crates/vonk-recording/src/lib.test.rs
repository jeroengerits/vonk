use vonk_recording::{
    store::{InMemoryEventStore, Limits},
    stream::{StoreError, StreamId, StreamReader},
};

#[test]
fn fresh_store_has_no_timeline() {
    let store = InMemoryEventStore::new(Limits::default());
    assert!(matches!(
        store.head(StreamId(1)),
        Err(StoreError::StreamNotFound(StreamId(1)))
    ));
}
