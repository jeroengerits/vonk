# vonk-string

Use `vonk_string` to work with UTF-8 text, format display labels and search
asset names. The crate has no runtime dependencies.

## Character ranges

Character positions count Unicode scalar values. Combining marks and parts
of a compound emoji each count separately, so a cut can split a visible glyph.
`slice_chars` borrows a range with an exclusive end and returns `None` for
reversed or out-of-bounds ranges. `truncate_chars` borrows the entire input
when it fits. `reverse_chars` returns a new string in reverse scalar order.

```rust
use vonk_string::{slice_chars, to_snake_case, truncate_chars};

let label = "🔥 Fire Shield";
assert_eq!(truncate_chars(label, 1), "🔥");
assert_eq!(slice_chars(label, 2..6), Some("Fire"));
assert_eq!(to_snake_case(label), "fire_shield");
```

## Display labels

`collapse_whitespace` trims and joins runs of whitespace while preserving
punctuation and case. `to_snake_case` and `to_kebab_case` lowercase runs of
letters and numbers. A change in capitalization keeps the word together.

```rust
use vonk_string::{collapse_whitespace, ellipsize, format_named, to_kebab_case};

let name = collapse_whitespace("  FireShield   II ");
assert_eq!(to_kebab_case(&name), "fireshield-ii");
let label = format_named("Item: {name}", &[("name", &name)]);
assert_eq!(ellipsize(&label, 10), "Item: Fir…");
```

`format_named` uses the first matching binding, treats inserted values as
literal text and leaves unknown fields visible. Use `{{` and `}}` for literal
braces. `ellipsize` counts `…` toward the character limit only when shortening
the text. A zero limit produces an empty string.

## Asset names

Match a whole key with `matches_wildcard`. Matching is case-sensitive:
`?` consumes one Unicode scalar and `*` consumes any number, including path
separators. Sort numbered frames with `natural_cmp` to put frame 2 before
frame 10. For equal numeric values, the shorter digit run comes first.

```rust
use vonk_string::{matches_wildcard, natural_cmp, split_numeric_suffix};

let mut frames = ["run10", "run02", "idle1", "run2"];
frames.sort_by(|a, b| natural_cmp(a, b));
let runs: Vec<_> = frames.into_iter().filter(|key| matches_wildcard(key, "run*")).collect();
assert_eq!(runs, ["run2", "run02", "run10"]);
assert_eq!(split_numeric_suffix(runs[1]), ("run", "02"));
```

`split_numeric_suffix` borrows both parts and preserves leading zeros.
Only trailing ASCII digits count, so `run02.png` has an empty suffix.

## Verification

From the workspace root:

```sh
cargo test --locked -p vonk-string
cargo test --locked -p vonk-string --test assets --test labels
cargo doc --locked -p vonk-string --no-deps
```

## Animation frames

Filter complete keys with `*` and `?`, then sort by frame number. Numeric
suffixes retain their padding so you can reuse the original frame names.

```rust
use vonk_string::{matches_wildcard, natural_cmp, split_numeric_suffix};

let mut frames = vec!["run10", "idle01", "run02"];
frames.retain(|key| matches_wildcard(key, "run*"));
frames.sort_by(|a, b| natural_cmp(a, b));
assert_eq!(frames, ["run02", "run10"]);
assert_eq!(split_numeric_suffix(frames[0]), ("run", "02"));
```

## HUD labels

```rust
use vonk_string::{ellipsize, format_named};

let name = ellipsize("Moonwalker", 5);
let label = format_named("{player}: {hp} HP", &[("player", &name), ("hp", "42")]);
assert_eq!(label, "Moon…: 42 HP");
```
