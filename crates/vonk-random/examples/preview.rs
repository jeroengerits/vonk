use vonk_random::ShuffleBag;

fn main() {
    let mut bag = ShuffleBag::new(42, ["key", "torch", "coin"]);
    for round in 1..=2 {
        let mut inventory = Vec::new();
        for _ in 0..3 {
            let preview = bag.peek();
            let reward = bag.draw();
            assert_eq!(preview, reward);
            inventory.push(reward);
        }
        println!("Round {round}: {inventory:?}; next: {}", bag.peek());
        inventory.sort_unstable();
        assert_eq!(inventory, ["coin", "key", "torch"]);
    }
}
