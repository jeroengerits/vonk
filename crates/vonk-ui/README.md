# vonk-ui

## Widget trees

Use `widgets::Ui` to retain values, scroll offsets, pointer capture and focus.
Each interactive leaf has a unique numeric ID. Layout uses logical pixels.

```rust
use vonk_ui::widgets::{Change, Input, Theme, Ui, Widget::*};
let mut form = Ui::new(Footer(40, vec![
    Scroll(52, vec![
        Responsive(320, vec![Label("Name".into()), Text(1, "Pilot".into(), 24)]),
        Slider(2, "Volume".into(), 0, 100, 70),
    ]),
    Row(vec![Button(3, "Cancel".into()), Button(4, "Apply".into())]),
])).unwrap();
form.layout(420, 180);
form.input(Input::Next);
form.input(Input::Insert(" 2"));
assert_eq!(form.input(Input::Activate), Some(Change::Submit(1)));
assert!(!form.paint(&Theme::default()).is_empty());
```

Call `layout` again on resize. Rows and columns divide space equally;
`Responsive` stacks children below its width threshold. `Footer` keeps
actions visible while `Scroll` clips its children. Pass wheel deltas in
pixels and deliver releases even outside the viewport. Send `Blur` when
focus is lost. Tab traversal reveals the focused item automatically.

Render `Paint::Fill` and `Paint::Text` in order, using a 12×14 monospace
cell. Set `Theme` colors for each paint pass. Read edited values with
`widget(id)`; the host decides when to commit or discard the draft.
Text editing works on Unicode scalar values. Glyph coverage, text shaping,
IME composition previews and clipboard support belong to the host.
See the [editor form](../vonk-core/examples/editor/properties.rs).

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

## Integration and checks

For `vonk_core::ui`, enable `platform` on `vonk-core`.

```sh
cargo test --locked -p vonk-ui
```
