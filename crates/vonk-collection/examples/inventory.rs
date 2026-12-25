use vonk_collection::prelude::*;

/// Counts loot occurrences and distinguishes a unique quest key from repeated items.
fn main() {
    let loot = ["coin", "arrow", "arrow", "coin", "arrow", "key"];
    let counts = loot.into_iter().frequencies();
    assert_eq!(counts["arrow"], 3);
    assert_eq!(loot.into_iter().mode(), ["arrow"]);
    assert_eq!(
        loot.into_iter().sole_where(|name| *name == "key"),
        Ok("key")
    );
}
