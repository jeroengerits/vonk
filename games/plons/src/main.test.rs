#[path = "main.rs"]
mod app;
use app::{Cup, STEP, game::Phase};
use vonk_core::{
    input::{Button, Key},
    runtime::{Application, Event},
};

fn tap(c: &mut Cup, key: Key) {
    for pressed in [true, false] {
        c.event(Event::Button(Button::Key(key), pressed));
    }
}

#[test]
fn short_tap_survives_zero_steps_and_focus_clears_steering() {
    let _entry = app::main;
    let mut c = Cup::new().unwrap();
    tap(&mut c, Key::Enter);
    tap(&mut c, Key::Down);
    c.update(0).unwrap();
    c.update(STEP).unwrap();
    assert!(c.game.y > 290.);
    c.event(Event::Button(Button::Key(Key::Up), true));
    c.event(Event::Focus(false));
    c.update(STEP * 8).unwrap();
    assert_eq!(c.game.time, 1);
    tap(&mut c, Key::P);
    c.update(STEP).unwrap();
    assert!(c.game.speed > 0.);
    tap(&mut c, Key::R);
    assert_eq!(c.game.time, 0);
    c.update(STEP * 30).unwrap();
    assert_eq!(c.game.time, 8);
    assert_eq!(c.game.phase, Phase::Running);
}

#[test]
fn smoke_launch() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_plons"))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("--smoke")
        .status()
        .unwrap();
    assert!(status.success());
}
