use vonk_checksum::crc32c;
use vonk_serialization::{Error, decode, encode};

#[test]
fn public_checksum_covers_metadata_and_payload() {
    let frame = encode(*b"SNAP", 1, &[18], 1).unwrap();
    let (data, trailer) = frame.split_at(13);
    assert_eq!(crc32c(0, data).to_le_bytes(), trailer);
}

#[test]
fn all_truncations_and_single_bit_changes_are_rejected() {
    let bytes = encode(*b"SNAP", 1, b"state", 5).unwrap();
    for i in 0..bytes.len() {
        assert!(decode(&bytes[..i], *b"SNAP", 5).is_err());
        for bit in 0..8 {
            let mut corrupted = bytes.clone();
            corrupted[i] ^= 1 << bit;
            assert!(decode(&corrupted, *b"SNAP", 5).is_err());
        }
    }
    assert_eq!(decode(&bytes, *b"PLAY", 5), Err(Error::Kind));
    assert_eq!(decode(&bytes, *b"SNAP", 4), Err(Error::Limit));
    assert_eq!(encode(*b"SNAP", 1, b"state", 4), Err(Error::Limit));
    assert_eq!(encode(*b"SNAP", 0, b"", 0), Err(Error::Schema(0)));
    let mut bad = bytes;
    bad.push(0);
    assert_eq!(decode(&bad, *b"SNAP", 5), Err(Error::Trailing));
    bad[4] = 2;
    assert_eq!(decode(&bad, *b"SNAP", 5), Err(Error::Format(2)));
}
#[test]
fn wire_size_includes_framing_and_rejects_overflow() {
    assert_eq!(vonk_serialization::encoded_size(8), Some(24));
    assert_eq!(vonk_serialization::encoded_size(usize::MAX), None);
}
