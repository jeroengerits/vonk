//! Sequence and replay contracts for the simulation generator.

use vonk_random::Random;

#[test]
fn bag_restarts_from_canonical_order() {
    let mut random = Random::new(73);
    let mut bag = vonk_random::ShuffleBag::new(73, [1, 2, 3, 4]);
    for _ in 0..10 {
        let mut expected = [1, 2, 3, 4];
        random.shuffle(&mut expected);
        assert_eq!(std::array::from_fn(|_| bag.draw()), expected);
    }
}

#[test]
fn zero_seed_matches_splitmix64() {
    let mut random = Random::new(0);
    assert_eq!(random.state(), 0);
    assert_eq!(random.next_u64(), 0xe220_a839_7b1d_cdaf);
    assert_eq!(random.state(), 0x9e37_79b9_7f4a_7c15);
    assert_eq!(random.next_u64(), 0x6e78_9e6a_a1b9_65f4);
    assert_eq!(random.next_u64(), 0x06c4_5d18_8009_454f);
    assert_eq!(random.next_u64(), 0xf88b_b8a8_724c_81ec);
}

#[test]
fn zero_bound_preserves_state_and_unit_bound_consumes_one_draw() {
    let mut random = Random::new(0);
    assert_eq!(random.below(0), None);
    assert_eq!(random.state(), 0);
    assert_eq!(random.below(1), Some(0));
    assert_eq!(random.next_u64(), 0x6e78_9e6a_a1b9_65f4);
}

#[test]
fn large_bound_rejects_the_incomplete_interval() {
    let mut random = Random::new(0);
    assert_eq!(random.below(u64::MAX), Some(0xe220_a839_7b1d_cdaf));
    assert_eq!(random.below((1 << 63) + 1), Some(0x788b_b8a8_724c_81eb));
    assert_eq!(random.next_u64(), 0x1b39_896a_51a8_749b);
}

#[test]
fn empty_and_singleton_shuffles_preserve_state() {
    let mut random = Random::new(27);
    let mut singleton = [42];
    random.shuffle::<u8>(&mut []);
    random.shuffle(&mut singleton);
    assert_eq!(singleton, [42]);
    assert_eq!(random.state(), 27);
}

#[test]
fn zero_seed_pins_successive_shuffles() {
    let mut random = Random::new(0);
    let mut first = [0, 1, 2, 3, 4, 5];
    let mut second = first;
    random.shuffle(&mut first);
    random.shuffle(&mut second);
    assert_eq!(first, [4, 2, 5, 3, 0, 1]);
    assert_eq!(second, [1, 4, 2, 5, 3, 0]);
}

#[test]
fn restoring_after_a_shuffle_reproduces_the_suffix_and_preserves_multiplicity() {
    let mut random = Random::new(u64::MAX);
    let sorted = [0, 1, 1, 2, 2, 2, 3, 4, 4];
    let mut values = sorted;
    random.shuffle(&mut values);
    let mut restored = Random::new(random.state());
    for bound in [2, 3, 7, 96, 1 << 32, (1 << 63) + 1, u64::MAX] {
        let draw = random.below(bound).unwrap();
        assert!(draw < bound);
        assert_eq!(restored.below(bound), Some(draw));
        let mut replay = values;
        random.shuffle(&mut values);
        restored.shuffle(&mut replay);
        assert_eq!(values, replay);
        replay.sort_unstable();
        assert_eq!(replay, sorted);
    }
    assert_eq!(random, restored);
}
