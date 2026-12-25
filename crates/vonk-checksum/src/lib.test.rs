use vonk_checksum::crc32c;

#[test]
fn castagnoli_vectors_match_at_every_split() {
    for (bytes, expected) in [
        (&b"123456789"[..], 0xe306_9283),
        (&[0; 32], 0x8a91_36aa),
        (&[0xff; 32], 0x62a8_ab43),
    ] {
        for split in 0..=bytes.len() {
            let (left, right) = bytes.split_at(split);
            assert_eq!(crc32c(crc32c(0, left), right), expected);
        }
    }
}

#[test]
fn arbitrary_prefixes_survive_chunking_and_empty_sections() {
    let bytes: Vec<_> = (0..=255).collect();
    for prefix in [0, 1, 0x8fb2_fb52, u32::MAX] {
        assert_eq!(crc32c(prefix, &[]), prefix);
        for width in 1..=bytes.len() {
            assert_eq!(
                bytes.chunks(width).fold(prefix, crc32c),
                crc32c(prefix, &bytes)
            );
        }
    }
}
