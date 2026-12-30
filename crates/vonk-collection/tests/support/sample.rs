pub fn values() -> [usize; 256] {
    std::array::from_fn(|i| (i * 37) % 71)
}

pub fn keyed_right() -> std::ops::Range<usize> {
    32..64
}
