# vonk-ui

Use one `Menu` to track keyboard focus and pointer selection. Keep the
labels and actions in the same index order as the menu.

## Skip an unavailable save slot

```rust
use vonk_ui::Menu;

let mut menu = Menu::new(3);
menu.set_enabled(1, false);
menu.next_item();
assert_eq!(menu.activate(), Some(2));

let rows = [(0..80, 0..20), (0..80, 20..40), (0..80, 40..60)];
assert_eq!(menu.hit_test(10, 5, &rows), Some(0));
```

Use `selected` to draw focus and `activate` once per confirmation press.
Empty menus and menus with every item disabled return `None`. For a pointer
click, pass the index from `hit_test` to `select` before activating it.

Use [`vertical`](src/lib.rs) to generate row bounds for both drawing and
hit testing. Feed navigation from [vonk-input](../vonk-input/README.md).
