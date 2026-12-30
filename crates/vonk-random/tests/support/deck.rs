use vonk_random::ShuffleBag;

pub const SEED: u64 = 42;

pub fn cards() -> [usize; 52] {
    std::array::from_fn(|i| i)
}

pub fn last_card() -> ShuffleBag<usize, 52> {
    let mut bag = ShuffleBag::new(SEED, cards());
    for _ in 0..51 {
        bag.draw();
    }
    bag
}
