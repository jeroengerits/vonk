use vonk_serialization::{Decoder, Error, Migration, decode, encode};

fn main() -> Result<(), Error> {
    let old = encode(*b"STAT", 1, &[18], 2)?;
    let widen = Migration {
        from: 1,
        apply: |input, out| out.u16(input.u8()?.into()),
    };
    let payload = decode(&old, *b"STAT", 2)?.upgrade(2, &[widen], 2)?;
    let mut state = Decoder::new(&payload);
    assert_eq!(state.u16()?, 18);
    state.finish()?;
    let current = encode(*b"STAT", 2, &payload, 2)?;
    assert_eq!(decode(&current, *b"STAT", 2)?.schema, 2);
    Ok(())
}
