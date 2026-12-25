use vonk_runtime::*;
#[derive(Default)]
struct Game {
    elapsed: u64,
    closed: bool,
    events: usize,
}
impl Application for Game {
    fn update(&mut self, delta: u64) -> Result<()> {
        self.elapsed += delta;
        Ok(())
    }
    fn event(&mut self, _: Event) {
        self.events += 1;
    }
    fn shutdown(&mut self) {
        self.closed = true;
    }
}
#[test]
fn focus_invalidates_audio_and_quit_skips_update() {
    let mut game = Game::default();
    let f = advance(&mut game, [Event::Focus(false)], 9).unwrap();
    assert!(f.refresh && f.clear_audio);
    assert!(
        advance(&mut game, [Event::Quit, Event::Focus(true)], 90)
            .unwrap()
            .quit
    );
    assert!(game.closed);
    assert_eq!((game.events, game.elapsed), (1, 9));
}
