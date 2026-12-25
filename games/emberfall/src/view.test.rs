pub mod host;
pub mod session;
pub mod view;

use host::Host;
use vonk_core::input::{Button, Key};

#[cfg(feature = "debug-tools")]
#[test]
fn timing_overlay_refreshes_and_restores_cached_scene() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = Host::new(dir.path(), 42).unwrap();
    let mut view = view::View::new().unwrap();
    let title = view.draw(&host).to_vec();
    host.button(Button::Mouse(2), true);
    assert_ne!(title, view.draw(&host));
    assert!(view.update(&host));
    host.button(Button::Mouse(2), true);
    assert_eq!(title, view.draw(&host));
    assert!(!view.update(&host));
}

#[test]
fn menu_navigation_and_title_animation_leave_simulation_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = Host::new(dir.path(), 144).unwrap();
    let mut view = view::View::new().unwrap();
    let game = host.game().clone();
    let title = view.draw(&host).to_vec();
    let mut updates = 0;
    for _ in 0..60 {
        host.frame(host::STEP).unwrap();
        updates += usize::from(view.update(&host));
    }
    assert_eq!(updates, 10);
    assert_ne!(title, view.pixels());
    host.button(Button::Key(Key::Down), true);
    assert!(view.update(&host));
    assert_eq!(host.game(), &game);
    host.focus(false);
    host.frame(200_000_000).unwrap();
    assert!(!view.update(&host));
}

#[test]
fn a_ready_row_is_marked_before_the_clear_and_the_award_expires() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 1).unwrap();
    let mut v = view::View::new().unwrap();
    let tap = |h: &mut Host, k| {
        h.button(Button::Key(k), true);
        h.button(Button::Key(k), false);
    };
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    for (turns, column) in [(3, 3_i32), (3, 5), (0, 1), (3, 4), (3, 1), (0, 7)] {
        for _ in 0..2 {
            tap(&mut h, Key::Down);
        }
        for _ in 0..turns {
            tap(&mut h, Key::Up);
        }
        for _ in 0..column.abs_diff(4) {
            tap(&mut h, if column < 4 { Key::Left } else { Key::Right });
        }
        h.frame(host::STEP).unwrap();
        if column == 7 {
            let frame = v.draw(&h);
            assert!((0..16).any(|row| {
                let i = ((24 + 26 * row) * 640 + 203) * 3;
                frame[i..i + 234 * 3]
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .all(|p| *p == [255, 190, 81])
            }));
        }
        tap(&mut h, Key::Space);
        h.frame(host::STEP).unwrap();
    }
    assert_eq!(h.impact().unwrap().rows, 1);
    assert_eq!(h.game().score(), 215);
    let clear = v.draw(&h).to_vec();
    for _ in 0..54 {
        h.frame(host::STEP).unwrap();
    }
    assert!(h.impact().is_none());
    assert_ne!(clear, v.draw(&h));
}

#[test]
fn idle_frames_reuse_the_image_until_gravity_or_an_input_changes_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 144).unwrap();
    let mut v = view::View::new().unwrap();
    h.button(Button::Key(Key::Enter), true);
    h.frame(0).unwrap();
    assert!(v.update(&h));
    for _ in 1..36 {
        h.frame(host::STEP).unwrap();
        assert!(!v.update(&h));
    }
    h.frame(host::STEP).unwrap();
    assert!(v.update(&h));
    h.button(Button::Key(Key::M), true);
    assert!(v.update(&h));
    h.button(Button::Key(Key::Space), true);
    h.frame(host::STEP).unwrap();
    assert!(v.update(&h));
    assert_eq!(v.draw(&h), view::View::new().unwrap().draw(&h));
}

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
    for range in [0..180 * 3, 203 * 3..437 * 3, 460 * 3..630 * 3] {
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
