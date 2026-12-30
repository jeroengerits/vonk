use vonk_serialization::{Decoder, Encoder, Error};
#[path = "../tests/support/record.rs"]
mod record;

#[test]
fn each_integer_consumes_exactly_its_little_endian_width() {
    macro_rules! check {
        ($ty:ident, $value:expr, $bytes:expr) => {{
            let bytes: &[u8] = &$bytes;
            let mut out = Encoder::new(8);
            out.$ty($value).unwrap();
            assert_eq!(out.finish(), bytes);
            let mut short = Encoder::new(bytes.len() - 1);
            assert_eq!(short.$ty($value), Err(Error::Limit));
            assert!(short.finish().is_empty());

            let mut input = Decoder::new(bytes);
            assert_eq!(input.$ty(), Ok($value));
            assert_eq!(input.finish(), Ok(()));
            let mut short = Decoder::new(&bytes[..bytes.len() - 1]);
            assert_eq!(short.$ty(), Err(Error::Truncated));
            for &byte in &bytes[..bytes.len() - 1] {
                assert_eq!(short.u8(), Ok(byte));
            }
            assert_eq!(short.finish(), Ok(()));
        }};
    }
    check!(u8, 0xa1, [0xa1]);
    check!(u16, 0x32a1, [0xa1, 0x32]);
    check!(u32, 0x7654_32a1, [0xa1, 0x32, 0x54, 0x76]);
    check!(
        u64,
        0xfedc_ba98_7654_32a1,
        [0xa1, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe]
    );
}

#[test]
fn length_prefix_counts_payload_but_encoder_limit_includes_prefix() {
    let record = record::record();
    let field = &record[8..140];
    let payload: Vec<u8> = (0..=127).collect();
    let mut raw = Decoder::new(&record[12..140]);
    assert_eq!(raw.u8(), Ok(0));
    assert_eq!(raw.u8(), Ok(1));
    assert_eq!(raw.finish(), Err(Error::Trailing));
    let mut input = Decoder::new(field);
    assert_eq!(input.bytes(127), Err(Error::Limit));
    let borrowed = input.bytes(128).unwrap();
    assert_eq!(borrowed, payload);
    assert!(std::ptr::eq(borrowed, &record[12..140]));
    assert_eq!(input.finish(), Ok(()));
    let mut truncated = Decoder::new(&field[..131]);
    assert_eq!(truncated.bytes(128), Err(Error::Truncated));
    assert_eq!(truncated.u32(), Ok(128));
    let mut trailing = Decoder::new(&record[8..141]);
    trailing.bytes(128).unwrap();
    assert_eq!(trailing.finish(), Err(Error::Trailing));

    for limit in [132, 256] {
        let mut out = Encoder::new(limit);
        out.bytes(&payload).unwrap();
        assert_eq!(out.finish(), field);
    }
    let mut short = Encoder::new(131);
    assert_eq!(short.bytes(&payload), Err(Error::Limit));
    assert!(short.finish().is_empty());
    let mut exact = Encoder::new(256);
    exact.bytes(&[9; 252]).unwrap();
    assert_eq!(exact.u8(1), Err(Error::Limit));
    assert_eq!(exact.finish().len(), 256);
}

#[test]
fn rejected_fields_leave_cursor_and_buffer_unchanged() {
    let mut out = Encoder::new(6);
    out.u8(7).unwrap();
    assert_eq!(out.bytes(b"ab"), Err(Error::Limit));
    out.bytes(b"x").unwrap();
    assert_eq!(out.u8(0), Err(Error::Limit));
    assert_eq!(out.finish(), [7, 1, 0, 0, 0, b'x']);
    let mut input = Decoder::new(&[2, 0, 0, 0, 1]);
    assert_eq!(input.bytes(1), Err(Error::Limit));
    assert_eq!(input.bytes(2), Err(Error::Truncated));
    assert_eq!(input.u32(), Ok(2));
    assert_eq!(input.u16(), Err(Error::Truncated));
    assert_eq!(input.finish(), Err(Error::Trailing));
}

#[test]
fn integer_extremes_and_arbitrary_fields_round_trip() -> Result<(), Error> {
    for len in 0..=255u8 {
        let value = u64::from(len) * 0x0101_0101_0101_0101;
        let field: Vec<_> = (0..len).collect();
        let mut out = Encoder::new(19 + field.len());
        out.u8(len)?;
        out.u16(0xabcd)?;
        out.u32(u32::MAX)?;
        out.u64(value)?;
        out.bytes(&field)?;
        let bytes = out.finish();
        assert_eq!(&bytes[1..3], &[0xcd, 0xab]);
        let mut input = Decoder::new(&bytes);
        assert_eq!(input.u8()?, len);
        assert_eq!(input.u16()?, 0xabcd);
        assert_eq!(input.u32()?, u32::MAX);
        assert_eq!(input.u64()?, value);
        assert_eq!(input.bytes(255)?, field);
        input.finish()?;
    }
    Ok(())
}
