use vonk_recording::{replay::portable::load_replay_from, stream::Limits};

#[test]
fn legacy_replay_retains_its_checkpoint() {
    let bytes = include_bytes!("../tests/fixtures/embedded.vonkreplay");
    let loaded = load_replay_from(&bytes[..], Limits::default(), |_| true).unwrap();
    assert!(loaded.embedded_snapshot().is_some());
}
