include!("game.rs");

#[test]
fn gates_crystals_and_ship_render_in_a_repeatable_frame() -> Result<()> {
    let mut game = Game::new(None)?;
    let mut screen = screen::Screen::new()?;
    game.press(Key::Enter);
    screen.update(&game);
    let initial = screen.pixels().to_vec();
    let scene = &initial[34 * 640 * 3..370 * 640 * 3];
    for rgb in [[255, 52, 136], [255, 204, 62], [64, 246, 255]] {
        assert!(scene.as_chunks::<3>().0.contains(&rgb), "{rgb:?}");
    }
    game.update(STEP * 8)?;
    screen.update(&game);
    assert_ne!(initial.as_slice(), screen.pixels());
    game.flight = Flight::default();
    screen.update(&game);
    assert_eq!(initial, screen.pixels());
    Ok(())
}
