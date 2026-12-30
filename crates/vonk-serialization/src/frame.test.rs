use vonk_checksum::crc32c;
use vonk_serialization::{Error, decode, encode};
#[path = "../tests/support/record.rs"]
mod record;

#[test]
fn save_record_distinguishes_format_schema_and_checksum_coverage() {
    use vonk_serialization::encoded_size;
    let bytes = record::record();
    let payload: Vec<u8> = (0..=127).collect();
    assert_eq!(bytes.len(), 144);
    assert_eq!(encoded_size(128), Some(144));
    assert_eq!(encoded_size(0), Some(16));
    assert_eq!(encoded_size(usize::MAX), None);
    assert_eq!(encode(*b"SAVE", 0x0203, &payload, 128).unwrap(), bytes);
    assert_eq!(encode(*b"SAVE", 0x0203, &payload, 127), Err(Error::Limit));
    let frame = decode(&bytes, *b"SAVE", 128).unwrap();
    assert_eq!(frame.schema, 0x0203);
    assert_eq!(frame.payload, payload);
    assert!(std::ptr::eq(frame.payload, &bytes[12..140]));
    assert_eq!(decode(&bytes, *b"SAVE", 127), Err(Error::Limit));
    assert_eq!(decode(&bytes[..143], *b"SAVE", 128), Err(Error::Truncated));
    for i in [6, 12, 139, 143] {
        let mut corrupt = bytes.clone();
        corrupt[i] ^= 1;
        assert_eq!(decode(&corrupt, *b"SAVE", 128), Err(Error::Checksum));
    }
    let mut wrong_format = bytes;
    wrong_format[4] = 3;
    assert_eq!(decode(&wrong_format, *b"SAVE", 128), Err(Error::Format(3)));
}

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
