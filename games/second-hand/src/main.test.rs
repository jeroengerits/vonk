#[path = "main.rs"]
mod app;
use app::{Workshop, game::Phase};
use vonk_core::{
    input::{Button, Key},
    runtime::{Application, Event},
};

#[test]
fn smoke_delivers_first_watch() {
    let _entry = app::main;
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_second-hand"))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("--smoke")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("$58"));
}

#[test]
fn ordered_taps_focus_pause_mute_and_reset() {
    let mut w = Workshop::new().unwrap();
    let tap = |key| Event::Button(Button::Key(key), true);
    for k in [Key::Enter, Key::Enter, Key::Space, Key::S] {
        w.event(tap(k));
    }
    w.update(0).unwrap();
    assert!(w.shop.running());
    let mut samples = [0.; 512];
    w.mix(&mut samples);
    assert!(samples.iter().any(|s| *s != 0.));
    assert!(samples.iter().all(|s| s.abs() <= 1.));
    w.event(Event::Focus(false));
    w.event(tap(Key::Down));
    w.update(100_000_000).unwrap();
    w.mix(&mut samples);
    assert_eq!(samples, [0.; 512]);
    assert_eq!((w.tick, w.shop.rate), (0, 5));
    for k in [Key::P, Key::M, Key::Down, Key::Enter] {
        w.event(tap(k));
    }
    w.mix(&mut samples);
    assert_eq!(samples, [0.; 512]);
    assert_eq!(w.shop.phase, Phase::Receipt);
    w.event(tap(Key::R));
    assert_eq!((w.shop.phase, w.shop.cash), (Phase::Title, 40));
    assert!(w.muted());
    w.event(tap(Key::Q));
    assert!(w.quitting());
}
