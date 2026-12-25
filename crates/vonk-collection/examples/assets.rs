use vonk_collection::prelude::*;

/// Finds duplicate asset keys and reports requested assets missing from the catalog.
fn main() {
    let assets = [
        ("hero", "hero.png"),
        ("sky", "sky.png"),
        ("hero", "hero_alt.png"),
    ];
    let conflicts = assets.iter().duplicates_by(|asset| asset.0);
    assert_eq!(conflicts.sole(), Ok(&assets[2]));
    assert_eq!(assets.iter().try_key_by(|asset| asset.0), Err("hero"));
    let missing = ["hero", "ground"]
        .into_iter()
        .difference(assets.iter().map(|asset| asset.0));
    assert_eq!(missing.collect::<Vec<_>>(), ["ground"]);
}
