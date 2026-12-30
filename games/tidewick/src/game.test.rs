#[path = "game.rs"]
mod game;
use game::*;

#[test]
fn growth_requires_a_connected_road_and_recovers_after_repair() {
    let mut city = City::new();
    let before = city.stats();
    city.build(3, 5, Tile::Clear).unwrap();
    assert!(city.stats().capacity < before.capacity);
    city.build(3, 5, Tile::Road).unwrap();
    assert_eq!(city.stats(), before);
    assert!(city.build(0, 5, Tile::Clear).is_err());
}

#[test]
fn bridge_cost_and_denials_are_atomic() {
    assert_eq!(TOOLS[0], Tile::Road);
    let mut city = City::new();
    city.cash = 39;
    let old = city.clone();
    assert!(city.build(10, 5, Tile::Road).is_err());
    assert!(city.build(10, 5, Tile::Home).is_err());
    assert_eq!(city, old);
    city.cash = 40;
    city.build(10, 5, Tile::Road).unwrap();
    assert_eq!(city.cash, 0);
    assert!(city.build(10, 5, Tile::Road).is_err());
}

#[test]
fn a_profitable_town_can_win_and_debt_ends_a_run() {
    let mut city = City::new();
    city.demo().unwrap();
    assert_eq!(city.outcome, Outcome::Won);
    assert!(city.stats().balance >= 0);
    let won = city.clone();
    city.month();
    assert_eq!(city, won);
    city.outcome = Outcome::Playing;
    city.month();
    assert_eq!(city.outcome, Outcome::Playing);
    let mut broke = City::new();
    broke.build(1, 5, Tile::Clear).unwrap();
    broke.cash = 0;
    for _ in 0..12 {
        broke.month();
    }
    assert_eq!(broke.outcome, Outcome::Lost);
    assert!(broke.build(1, 5, Tile::Road).is_err());
}

#[test]
fn power_and_parks_limit_occupied_housing() {
    let mut city = City::new();
    city.demo().unwrap();
    city.outcome = Outcome::Playing;
    city.build(11, 6, Tile::Clear).unwrap();
    assert_eq!(city.stats().capacity, 160);
    city.build(11, 6, Tile::Power).unwrap();
    assert_eq!(city.stats().capacity, 240);
    city.build(5, 3, Tile::Clear).unwrap();
    assert_eq!(city.stats().capacity, 160);
    city.month();
    assert_eq!(city.population, 228);
}
