use vonk_recording::{snapshot::portable::load_snapshot_from, stream::Limits};

#[test]
fn reads_legacy_snapshot_only_with_valid_checksum() {
    let load = |bytes: &[u8]| load_snapshot_from(bytes, Limits::default(), |_| true);
    assert!(load(include_bytes!("../tests/fixtures/v1.vonksnap")).is_ok());
    assert!(load(include_bytes!("../tests/fixtures/bad-crc.vonksnap")).is_err());
}
