include!("game.rs");

#[test]
fn starting_a_match_replaces_the_menu_with_a_full_rgb_frame() -> Result<()> {
    let mut game = Game::new(None)?;
    let mut screen = screen::Screen::new()?;
    assert!(screen.update(&game));
    let menu = screen.pixels().to_vec();
    assert_eq!(menu.len(), 800 * 480 * 3);
    game.event(Event::Button(Button::Key(Key::Enter), true));
    assert!(screen.update(&game));
    assert_eq!(screen.pixels().len(), menu.len());
    assert_ne!(screen.pixels(), menu);
    Ok(())
}
