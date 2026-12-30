pub mod host;
pub mod session;
pub mod view;
use host::{Host, STEP};
use vonk_core::input::{Button, Key};

fn tap(h: &mut Host, key: Key) {
    h.button(Button::Key(key), true);
    h.button(Button::Key(key), false);
}

#[test]
fn title_kiln_frost_and_pause_are_distinct_and_pause_freezes() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 7).unwrap();
    let mut v = view::View::new().unwrap();
    let title = v.draw(&h).to_vec();
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    let normal = v.draw(&h).to_vec();
    assert_eq!(normal.len(), 640 * 480 * 3);
    assert_ne!(title, normal);
    tap(&mut h, Key::W);
    h.frame(STEP).unwrap();
    assert_ne!(normal, v.draw(&h));
    assert_eq!(h.game().frost(), 239);
    tap(&mut h, Key::Escape);
    let paused = v.draw(&h).to_vec();
    assert_ne!(normal, paused);
    h.frame(80 * STEP).unwrap();
    assert_eq!(h.game().frost(), 239);
    assert_eq!(paused, v.draw(&h));
}

#[cfg(feature = "gpu")]
#[test]
#[ignore = "requires a graphics adapter"]
fn native_kiln_renders_falling_gems() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 7).unwrap();
    let mut v = view::View::new().unwrap();
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    tap(&mut h, Key::Space);
    h.frame(STEP).unwrap();
    let frame = v.draw(&h).to_vec();
    assert!(v.accelerated());
    assert!(
        frame
            .as_chunks::<{ 640 * 3 }>()
            .0
            .iter()
            .take(112)
            .skip(40)
            .flat_map(|r| r[213 * 3..427 * 3].as_chunks::<3>().0)
            .filter(|p| p.iter().any(|&v| v > 160))
            .count()
            > 200
    );
}
