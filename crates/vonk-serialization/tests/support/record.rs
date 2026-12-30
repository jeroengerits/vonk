pub fn record() -> Vec<u8> {
    let mut bytes = b"SAVE\x01\x00\x03\x02\x80\x00\x00\x00".to_vec();
    bytes.extend(0..=127);
    bytes.extend([0x17, 0x0f, 0x1f, 0x62]);
    bytes
}
