#[path = "main.rs"]
mod app;
use app::{Cup, game::Race, render::Screen};

#[test]
fn courses_have_distinct_repeatable_frames() {
    let _entry = app::main;
    let mut c = Cup::new().unwrap();
    let mut screen = Screen::new().unwrap();
    screen.draw(&c);
    let mut previous = screen.canvas.pixels().to_vec();
    c.game.start();
    for race in [Race::Bike, Race::Tub, Race::Glider] {
        c.game.race = race;
        screen.draw(&c);
        assert!(screen.canvas.pixels() != previous);
        previous.copy_from_slice(screen.canvas.pixels());
        screen.draw(&c);
        assert!(screen.canvas.pixels() == previous);
    }
}
