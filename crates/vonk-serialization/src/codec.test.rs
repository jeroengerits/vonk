use vonk_serialization::{Decoder, Encoder, Error};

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
