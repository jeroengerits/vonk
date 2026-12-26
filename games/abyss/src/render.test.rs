#[path = "main.rs"]
mod app;
use app::{Pilot, game::START, render};
use vonk_core::{
    input::{Button, Key},
    runtime::{Application, Event},
};

#[test]
fn pause_focus_and_reset_clear_input_and_sound() {
    let mut p = Pilot::new(42, None).unwrap();
    let key = |k| Event::Button(Button::Key(k), true);
    p.event(key(Key::Enter));
    p.update(0).unwrap();
    let mut samples = [0.; 512];
    p.mix(&mut samples);
    assert!(samples.iter().any(|v| *v != 0.));
    assert!(samples.iter().all(|v| v.abs() <= 1.));
    p.event(key(Key::Down));
    p.event(Event::Focus(false));
    p.update(100_000_000).unwrap();
    assert_eq!(p.run.game().ticks, 0);
    p.event(key(Key::P));
    p.update(16_666_667).unwrap();
    assert_eq!(p.run.game().vy, 0);
    p.event(key(Key::M));
    p.event(key(Key::R));
    p.update(0).unwrap();
    assert_eq!(*p.run.game(), app::game::Dive::new(42));
    p.step(START).unwrap();
    p.mix(&mut samples);
    assert!(samples.iter().all(|v| *v == 0.));
}

#[test]
fn record_round_trip_and_foreign_record_rejection() {
    let path = std::env::temp_dir().join(format!(
        "{}-record-{}",
        env!("CARGO_PKG_NAME"),
        std::process::id()
    ));
    std::fs::create_dir(&path).unwrap();
    let file = path.join("best");
    let mut p = Pilot::new(8, Some(file.clone())).unwrap();
    p.step(START).unwrap();
    for _ in 0..100 {
        p.step(app::game::DOWN).unwrap();
    }
    while p.run.game().phase == app::game::Phase::Diving {
        p.step(app::game::UP).unwrap();
    }
    assert_eq!(vonk_core::score::load(&file, *b"ABYS").unwrap(), Some(1));
    assert!(Pilot::new(8, Some(file.clone())).is_ok());
    std::fs::write(&file, b"broken").unwrap();
    assert!(Pilot::new(8, Some(file.clone())).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), b"broken");
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn draw_is_repeatable_and_does_not_change_the_dive() {
    let _entry = app::main;
    let mut p = Pilot::new(42, None).unwrap();
    p.step(START).unwrap();
    let mut s = render::Screen::new().unwrap();
    s.draw(&p);
    assert_eq!(p.run.game().ticks, 0);
    #[cfg(feature = "desktop")]
    {
        use vonk_core::runtime::View;
        let frame = s.pixels().to_vec();
        assert_eq!(frame.len(), 640 * 420 * 3);
        assert_eq!(&frame[0..3], &[4, 12, 30]);
        s.draw(&p);
        assert_eq!(frame, s.pixels());
        p.controls.lifecycle.set_paused(true);
        s.draw(&p);
        assert_ne!(frame, s.pixels());
    }
}
