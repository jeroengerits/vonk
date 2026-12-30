include!("main.rs");

#[test]
fn input_pause_and_retry() {
    let mut t = Town::new();
    let key = |t: &mut Town, k| t.event(Event::Button(Button::Key(k), true));
    t.update(MONTH).unwrap();
    assert_eq!(t.city.date, 0);
    key(&mut t, Key::Enter);
    t.event(Event::Pointer(900, 150));
    t.event(Event::Button(Button::Mouse(1), true));
    t.event(Event::Pointer(24 + 3 * 44, 94 + 4 * 44));
    t.event(Event::Button(Button::Mouse(1), true));
    assert_eq!(t.city.tiles[4][3], Tile::Home);
    t.event(Event::Focus(false));
    let frozen = t.city.clone();
    t.event(Event::Button(Button::Mouse(3), true));
    t.update(MONTH).unwrap();
    assert_eq!(t.city, frozen);
    key(&mut t, Key::P);
    key(&mut t, Key::S);
    t.update(MONTH / 4).unwrap();
    assert_eq!(t.city.date, 1);
    key(&mut t, Key::R);
    assert_eq!(t.city, City::new());
    assert!(!t.fast && !t.paused);
}

#[test]
fn smoke_launches() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_tidewick"))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("--smoke")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
