use vonk_serialization::{Error, decode, encode};

#[test]
fn diagnostics_distinguish_repair_actions_and_include_version_numbers() {
    let errors = [
        Error::Limit,
        Error::Truncated,
        Error::Trailing,
        Error::Kind,
        Error::Format(7),
        Error::Schema(7),
        Error::Checksum,
        Error::Invalid,
    ];
    let messages = errors.map(|error| error.to_string());
    assert!(messages[4].contains("format 7"));
    assert!(messages[5].contains("schema 7"));
    let distinct = messages.iter().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(distinct.len(), errors.len());
}

#[test]
fn empty_replay_is_a_complete_versioned_record() {
    let bytes = encode(*b"PLAY", 1, &[], 0).unwrap();
    assert_eq!(bytes, b"PLAY\x01\0\x01\0\0\0\0\0\xf9\x8f\xb0\x67");
    let frame = decode(&bytes, *b"PLAY", 0).unwrap();
    assert_eq!(frame.schema, 1);
    assert!(frame.payload.is_empty());
}

#[test]
fn v1_snapshot_is_byte_stable() {
    let golden = b"SNAP\x01\0\x01\0\x01\0\0\0\x12\x37\xff\xab\xae";
    assert_eq!(encode(*b"SNAP", 1, &[18], 1).unwrap(), golden);
    assert_eq!(decode(golden, *b"SNAP", 1).unwrap().payload, &[18]);
}
