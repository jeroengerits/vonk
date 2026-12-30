//! Sequence and replay contracts for the simulation generator.

use vonk_random::Random;

#[test]
fn previews_do_not_change_draws_across_refills() {
    let mut previewed = vonk_random::ShuffleBag::new(73, ["key", "torch", "coin"]);
    let mut uninterrupted = vonk_random::ShuffleBag::new(73, ["key", "torch", "coin"]);
    for _ in 0..10 {
        let expected = uninterrupted.draw();
        assert_eq!(previewed.peek(), expected);
        assert_eq!(previewed.peek(), expected);
        assert_eq!(previewed.draw(), expected);
    }
}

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

#[path = "../tests/support/deck.rs"]
mod deck;

const FIRST_ROUND: [usize; 52] = [
    6, 28, 12, 39, 40, 0, 26, 25, 22, 4, 46, 36, 27, 42, 31, 17, 14, 43, 18, 13, 19, 1, 33, 7, 16,
    32, 51, 48, 29, 15, 35, 49, 3, 44, 45, 41, 20, 24, 47, 38, 30, 5, 50, 21, 23, 11, 2, 34, 37, 8,
    10, 9,
];

#[test]
fn deck_seed_and_first_bounded_draw_preserve_the_stream_position() {
    let mut rng = Random::new(deck::SEED);
    assert_eq!(rng.state(), 42);
    assert_eq!(rng.state(), 42);
    assert_eq!(rng.next_u64(), 0xbdd7_3226_2feb_6e95);
    assert_eq!(rng.state(), 0x9e37_79b9_7f4a_7c3f);

    let mut bounded = Random::new(deck::SEED);
    assert_eq!(bounded.below(52), Some(9));
    assert_eq!(bounded.state(), rng.state());
    assert_eq!(Random::new(rng.state()).next_u64(), rng.next_u64());
}

#[test]
fn first_shuffle_and_bag_round_match_the_seeded_deck() {
    let mut rng = Random::new(deck::SEED);
    let mut cards = deck::cards();
    rng.shuffle(&mut cards);
    assert_eq!(cards, FIRST_ROUND);
    assert_eq!(rng.state(), 0x850d_3ff4_5bd6_b859);

    let mut bag = vonk_random::ShuffleBag::new(deck::SEED, deck::cards());
    for card in FIRST_ROUND {
        assert_eq!(bag.peek(), card);
        assert_eq!(bag.peek(), card);
        assert_eq!(bag.draw(), card);
    }
    assert_eq!(bag.peek(), 23);
}

#[test]
fn last_card_refills_from_the_original_deck_without_reseeding() {
    let mut bag = deck::last_card();
    assert_eq!(bag.peek(), 9);
    assert_eq!(bag.draw(), 9);
    assert_eq!(bag.peek(), 23);
    let mut expected = deck::cards();
    Random::new(0x850d_3ff4_5bd6_b859).shuffle(&mut expected);
    let second: [usize; 52] = std::array::from_fn(|_| bag.draw());
    assert_eq!(second, expected);
    assert_eq!(&second[..4], &[23, 35, 1, 28]);
}
