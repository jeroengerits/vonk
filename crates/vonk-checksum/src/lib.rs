#![forbid(unsafe_code)]
#![no_std]
#![doc = include_str!("../README.md")]

/// Extends a CRC-32C (Castagnoli) checksum. Start with zero for a fresh stream.
///
/// This detects accidental damage. It cannot authenticate the writer.
#[must_use]
pub fn crc32c(previous: u32, bytes: &[u8]) -> u32 {
    let mut crc = !previous;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0x82f6_3b78 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}
