#[path = "main.rs"]
mod app;
use app::{
    Workshop,
    game::{Action, Phase},
    render::Screen,
};
use vonk_core::runtime::Application;

#[test]
fn watch_stops_then_moves_and_repeated_draws_are_identical() {
    let _entry = app::main;
    let mut w = Workshop::new().unwrap();
    let mut screen = Screen::new().unwrap();
    w.shop.act(Action::Enter);
    w.shop.act(Action::Enter);
    screen.draw(&w);
    let stopped = screen.canvas.pixels().to_vec();
    w.update(100_000_000).unwrap();
    screen.draw(&w);
    assert_eq!(screen.canvas.pixels(), stopped);
    w.shop.act(Action::Inspect);
    w.shop.act(Action::Repair);
    screen.draw(&w);
    let moving = screen.canvas.pixels().to_vec();
    w.update(100_000_000).unwrap();
    screen.draw(&w);
    assert!(screen.canvas.pixels() != moving);
    let frame = screen.canvas.pixels().to_vec();
    screen.draw(&w);
    assert_eq!(screen.canvas.pixels(), frame);
}

#[test]
fn case_notes_and_lifecycle_screens_fit() {
    let mut w = Workshop::new().unwrap();
    let mut screen = Screen::new().unwrap();
    for day in 0..5 {
        w.shop.day = day;
        w.shop.phase = Phase::Orders;
        screen.draw(&w);
        w.shop.act(Action::Enter);
        for _ in 0..4 {
            screen.draw(&w);
            w.shop.act(Action::Inspect);
            screen.draw(&w);
            w.shop.act(Action::Right);
            w.shop.act(Action::Tool);
        }
    }
    for phase in [Phase::Title, Phase::Receipt, Phase::Won, Phase::Lost] {
        w.shop.phase = phase;
        screen.draw(&w);
    }
}
