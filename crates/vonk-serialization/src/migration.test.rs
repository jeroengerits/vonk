use std::borrow::Cow;
use vonk_serialization::{Error, Migration, decode, encode};

#[test]
fn widening_unsigned_field_requires_eight_bytes_and_preserves_source() {
    let steps = [Migration {
        from: 1,
        apply: |input, output| output.u64(u64::from(input.u32()?)),
    }];
    let original = [0xa1, 0x32, 0x54, 0xf6];
    let record = encode(*b"SAVE", 1, &original, 256).unwrap();
    let frame = decode(&record, *b"SAVE", 256).unwrap();
    assert_eq!(frame.upgrade(2, &steps, 7), Err(Error::Limit));
    assert_eq!(frame.upgrade(2, &[], 8), Err(Error::Schema(1)));
    let upgraded = frame.upgrade(2, &steps, 8).unwrap();
    assert!(matches!(upgraded, Cow::Owned(_)));
    assert_eq!(upgraded.as_ref(), [0xa1, 0x32, 0x54, 0xf6, 0, 0, 0, 0]);
    assert_eq!(frame.schema, 1);
    assert_eq!(frame.payload, original);
    assert!(matches!(
        frame.upgrade(1, &[], 4).unwrap(),
        Cow::Borrowed(_)
    ));
    for (payload, error) in [
        (&original[..3], Error::Truncated),
        (&[1, 2, 3, 4, 5][..], Error::Trailing),
    ] {
        let data = encode(*b"SAVE", 1, payload, 8).unwrap();
        let source = decode(&data, *b"SAVE", 8).unwrap();
        assert_eq!(source.upgrade(2, &steps, 8), Err(error));
        assert_eq!(source.payload, payload);
        assert_eq!(source.schema, 1);
    }
}

const STEPS: [Migration; 2] = [
    Migration {
        from: 1,
        apply: |input, out| out.u16(input.u8()?.into()),
    },
    Migration {
        from: 2,
        apply: |input, out| out.u32(input.u16()?.into()),
    },
];

#[test]
fn upgrades_are_contiguous_bounded_and_transactional() -> Result<(), Error> {
    let bytes = encode(*b"PLAY", 1, &[42], 4)?;
    let frame = decode(&bytes, *b"PLAY", 4)?;
    assert!(matches!(frame.upgrade(1, &[], 4)?, Cow::Borrowed([42])));
    assert_eq!(frame.upgrade(3, &STEPS, 4)?.as_ref(), 42u32.to_le_bytes());
    assert_eq!(frame.upgrade(3, &STEPS[1..], 4), Err(Error::Schema(1)));
    assert_eq!(frame.upgrade(3, &STEPS[..1], 4), Err(Error::Schema(2)));
    assert_eq!(frame.upgrade(3, &STEPS, 1), Err(Error::Limit));
    assert_eq!(frame.upgrade(1, &[], 0), Err(Error::Limit));
    assert_eq!(
        frame.upgrade(2, &[STEPS[0], STEPS[0]], 4),
        Err(Error::Schema(1))
    );
    assert_eq!(frame.payload, &[42]);
    let newer = encode(*b"PLAY", 3, b"", 0)?;
    assert_eq!(
        decode(&newer, *b"PLAY", 0)?.upgrade(2, &[], 0),
        Err(Error::Schema(3))
    );
    Ok(())
}

#[test]
fn malformed_migration_sources_fail_without_advancing() {
    fn upgrade(payload: &[u8]) -> Result<(), Error> {
        let bytes = encode(*b"TEST", 1, payload, 4)?;
        decode(&bytes, *b"TEST", 4)?.upgrade(2, &STEPS, 4)?;
        Ok(())
    }
    assert_eq!(upgrade(&[]), Err(Error::Truncated));
    assert_eq!(upgrade(&[1, 2]), Err(Error::Trailing));
}
