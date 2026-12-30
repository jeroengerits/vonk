pub mod host;
pub mod session;

use host::{Host, Screen};
use vonk_core::input::{Button, Key};

#[cfg(feature = "debug-tools")]
#[test]
fn debugger_advances_one_replay_tick_without_changing_live_state() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 42).unwrap();
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    tap(&mut h, Key::Space);
    h.frame(4 * host::STEP).unwrap();
    let live = h.game().clone();
    tap(&mut h, Key::P);
    h.frame(0).unwrap();
    h.button(Button::Mouse(3), true);
    h.frame(10 * host::STEP).unwrap();
    assert_eq!(h.replay_progress(), Some(0));
    h.button(Button::Mouse(1), true);
    h.frame(0).unwrap();
    assert_eq!(h.replay_progress(), Some(25));
    h.button(Button::Mouse(3), true);
    h.frame(10 * host::STEP).unwrap();
    assert_eq!(h.replay_progress(), Some(25));
    tap(&mut h, Key::P);
    assert_eq!(h.game(), &live);
}

fn tap(host: &mut Host, key: Key) {
    host.button(Button::Key(key), true);
    host.button(Button::Key(key), false);
}

#[test]
fn pointer_activation_requires_a_focused_menu_hit() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 42).unwrap();
    let click = |h: &mut Host| h.button(Button::Mouse(1), true);
    h.pointer(320, Screen::Title.menu_top() + 40);
    click(&mut h);
    assert_eq!(h.selected(), Some(0));
    h.pointer(320, Screen::Title.menu_top() + 80);
    assert_eq!(h.selected(), Some(2));
    h.pointer(-1, -1);
    click(&mut h);
    assert!(h.message().is_empty());
    h.pointer(320, Screen::Title.menu_top() + 10);
    h.focus(false);
    h.focus(true);
    click(&mut h);
    assert_eq!(h.screen(), Screen::Title);
    h.pointer(320, Screen::Title.menu_top() + 10);
    click(&mut h);
    assert_eq!(h.screen(), Screen::Playing);
    tap(&mut h, Key::Escape);
    click(&mut h);
    assert_eq!(h.screen(), Screen::Paused);
    h.pointer(320, Screen::Paused.menu_top() + 10);
    click(&mut h);
    assert_eq!(h.screen(), Screen::Playing);
}

#[test]
fn menu_feedback_is_audible_and_mute_cancels_the_tail() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 42).unwrap();
    let mut samples = [0.; 512];
    tap(&mut h, Key::Down);
    h.mix(&mut samples);
    assert!(samples.iter().any(|v| v.abs() > 0.01));
    tap(&mut h, Key::M);
    tap(&mut h, Key::Up);
    h.mix(&mut samples);
    assert_eq!(samples, [0.; 512]);
}

#[test]
fn paused_save_unlocks_load_and_confirmation_expires_without_ticks() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 42).unwrap();
    tap(&mut h, Key::Enter);
    tap(&mut h, Key::Escape);
    let paused = h.game().clone();
    tap(&mut h, Key::Down);
    tap(&mut h, Key::Enter);
    assert!(h.has_save());
    assert_eq!(h.message(), "GAME SAVED");
    h.frame(3_000_000_000).unwrap();
    assert!(h.message().is_empty());
    assert_eq!(h.game(), &paused);
    tap(&mut h, Key::Down);
    assert_eq!(h.selected(), Some(2));
    tap(&mut h, Key::Enter);
    assert_eq!(h.screen(), Screen::Playing);
    assert_eq!(h.game(), &paused);
}

#[test]
fn controls_have_distinct_bounded_effects_and_replay_stays_silent() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 1).unwrap();
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    let mut previous = [0.; 800];
    for key in [Key::Left, Key::Up, Key::Space] {
        tap(&mut h, key);
        h.frame(host::STEP).unwrap();
        let mut current = [0.; 800];
        h.mix(&mut current);
        assert!(current.iter().all(|v| v.abs() <= 1.));
        assert!(current.iter().any(|v| v.abs() > 0.01));
        assert_ne!(current, previous);
        previous = current;
    }
    assert_eq!(h.impact().unwrap().points, h.game().score());
    tap(&mut h, Key::P);
    h.frame(0).unwrap();
    for percent in [0, 33, 66, 100] {
        assert_eq!(h.replay_progress(), Some(percent));
        assert_eq!(h.impact(), None);
        h.mix(&mut previous);
        assert_eq!(previous, [0.; 800]);
        h.frame(host::STEP).unwrap();
    }
    assert_eq!(h.screen(), Screen::Playing);
}

#[test]
fn menus_run_without_ticks_and_resume_discards_elapsed_time() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = Host::new(dir.path(), 42).unwrap();
    assert_eq!(host.screen(), Screen::Title);
    tap(&mut host, Key::Enter);
    host.frame(0).unwrap();
    assert_eq!(host.screen(), Screen::Playing);
    host.frame(8_000_000_000).unwrap();
    let before = host.game().clone();
    tap(&mut host, Key::Escape);
    assert_eq!(host.screen(), Screen::Paused);
    tap(&mut host, Key::Space);
    tap(&mut host, Key::Escape);
    host.frame(u64::MAX).unwrap();
    host.frame(0).unwrap();
    assert_eq!(host.game(), &before);
    tap(&mut host, Key::Space);
    host.frame(17_000_000).unwrap();
    assert_ne!(host.game(), &before);
    host.focus(false);
    tap(&mut host, Key::Escape);
    assert_eq!(host.screen(), Screen::Paused);
    host.focus(true);
    tap(&mut host, Key::Q);
    assert_eq!(host.screen(), Screen::Quit);
}

#[test]
fn playback_keeps_live_state_and_a_bad_load_is_recoverable() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 7).unwrap();
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    tap(&mut h, Key::Space);
    h.frame(100_000_000).unwrap();
    let before = h.game().clone();
    tap(&mut h, Key::L);
    assert!(h.message().contains("LOAD"));
    assert_eq!(h.game(), &before);
    tap(&mut h, Key::S);
    tap(&mut h, Key::P);
    assert_eq!(h.screen(), Screen::Replay);
    h.frame(0).unwrap();
    h.frame(17_000_000).unwrap();
    tap(&mut h, Key::Escape);
    h.frame(4_000_000_000).unwrap();
    assert_eq!(h.game(), &before);
    tap(&mut h, Key::Space);
    h.frame(20_000_000).unwrap();
    assert_ne!(h.game(), &before);
    tap(&mut h, Key::L);
    assert_eq!(h.game(), &before);
}

#[test]
fn loss_restart_and_navigation_are_separate_from_simulation() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 8).unwrap();
    tap(&mut h, Key::Down);
    tap(&mut h, Key::Up);
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    for _ in 0..32 {
        if h.screen() == Screen::Over {
            break;
        }
        tap(&mut h, Key::Space);
        h.frame(17_000_000).unwrap();
    }
    assert_eq!(h.screen(), Screen::Over);
    let best = h.best();
    tap(&mut h, Key::M);
    assert!(h.muted());
    tap(&mut h, Key::Enter);
    assert_eq!(h.screen(), Screen::Playing);
    assert!(!h.game().is_over());
    assert_eq!(h.best(), best);
}

#[test]
fn a_busy_best_score_can_be_retried_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 42).unwrap();
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    tap(&mut h, Key::Space);
    h.frame(host::STEP).unwrap();
    let best = h.best();
    assert!(best > 0);
    let lock = std::fs::File::create(dir.path().join("best.bin.lock")).unwrap();
    lock.try_lock().unwrap();
    tap(&mut h, Key::Escape);
    tap(&mut h, Key::R);
    assert_eq!(h.game().score(), 0);
    assert_eq!(h.best(), best);
    assert_eq!(h.message(), "BEST SCORE NOT SAVED");
    drop(lock);
    h.record_best();
    assert_eq!(Host::new(dir.path(), 99).unwrap().best(), best);
}

#[test]
fn replay_finishes_silently_without_advancing_the_live_clock() {
    let dir = tempfile::tempdir().unwrap();
    let mut h = Host::new(dir.path(), 1).unwrap();
    tap(&mut h, Key::Enter);
    h.frame(0).unwrap();
    tap(&mut h, Key::Space);
    h.frame(host::STEP).unwrap();
    let live = h.game().clone();
    let mut samples = [0.; 800];
    h.mix(&mut samples);
    assert!(samples.iter().any(|&v| v != 0.));
    tap(&mut h, Key::P);
    h.frame(0).unwrap();
    tap(&mut h, Key::Space);
    h.frame(host::STEP).unwrap();
    assert_eq!(h.game(), &live);
    h.mix(&mut samples);
    assert_eq!(samples, [0.; 800]);
    h.frame(8_000_000_000).unwrap();
    assert_eq!(h.screen(), Screen::Playing);
    h.frame(8_000_000_000).unwrap();
    h.frame(0).unwrap();
    assert_eq!(h.game(), &live);
    assert!(!dir.path().join("best.bin").exists());
}
