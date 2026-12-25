pub mod host;
pub mod session;
pub mod view;

use host::Host;
use vonk_core::input::{Button, Key};

#[test]
fn a_drop_changes_the_board_and_the_hud() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = Host::new(dir.path(), 144).unwrap();
    let mut view = view::View::new().unwrap();
    let title = view.draw(&host).to_vec();
    assert_eq!(title.len(), 640 * 480 * 3);
    assert!(title.windows(2).any(|p| p[0] != p[1]));
    host.button(Button::Key(Key::Enter), true);
    host.frame(0).unwrap();
    let before = view.draw(&host).to_vec();
    assert_ne!(title, before);
    host.button(Button::Key(Key::Space), true);
    host.frame(20_000_000).unwrap();
    let after = view.draw(&host);
    for range in [0..310 * 3, 340 * 3..590 * 3] {
        assert!(
            before
                .as_chunks::<{ 640 * 3 }>()
                .0
                .iter()
                .zip(after.as_chunks::<{ 640 * 3 }>().0)
                .any(|(a, b)| a[range.clone()] != b[range.clone()])
        );
    }
}
