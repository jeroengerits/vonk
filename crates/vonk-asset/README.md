# vonk-asset

Keep named byte resources under one payload budget. Names are case-sensitive.
The limit covers the bytes you store, excluding keys and map overhead.

## Load a palette and mask

```rust
use vonk_asset::Assets;

let mut assets = Assets::new(4);
assets.insert("palette", &[32, 96, 255]).unwrap();
assets.load("mask", &[128][..]).unwrap();
assert!(assets.insert("extra", &[0]).is_err());
assert_eq!(assets.get("mask"), Some(&[128][..]));
```

`insert` copies a slice. `load` reads from a reader within the remaining
budget. A duplicate name, oversized payload or read failure leaves the
existing resources and budget intact.

Decode the retrieved bytes with a format-specific reader such as
[`Font::decode`](../vonk-text/README.md) before drawing.
