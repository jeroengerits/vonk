use vonk_core::environment::{Environment, Weather};

#[test]
fn clock_wraps_and_sun_crosses_the_horizon_twice() {
    assert!(Environment::new(0).is_none());
    let mut sky = Environment::new(2400).unwrap();
    let midnight = sky.sample();
    sky.advance(600);
    let dawn = sky.sample();
    sky.advance(600);
    let noon = sky.sample();
    sky.advance(600);
    let dusk = sky.sample();
    sky.advance(600);
    assert_eq!(sky.sample(), midnight);
    assert!(dawn.to_light[0] > 0.9 && dusk.to_light[0] < -0.9);
    assert!(noon.to_light[1] > 0.9 && midnight.to_light[1] < -0.9);
    assert!(
        noon.directional[0] > dawn.directional[0] && dawn.directional[0] > midnight.directional[0]
    );
    assert!(noon.ambient[2] > midnight.ambient[2]);
    assert!(dawn.sky[0] > dawn.sky[2]);
    sky.advance(u64::MAX);
    assert_eq!(sky.tick(), u64::MAX % 2400);
}

#[test]
fn weather_retargets_continuously_and_replays_across_midnight() {
    let mut sky = Environment::new(24).unwrap();
    sky.advance(22);
    let clear = sky.sample();
    sky.transition(Weather::Storm, 8);
    assert_eq!(sky.sample(), clear);
    let mut replay = sky.clone();
    sky.advance(4);
    for _ in 0..4 {
        replay.advance(1);
    }
    assert_eq!(sky.sample(), replay.sample());
    let mid = sky.sample();
    assert!((mid.rain - 0.5).abs() < 0.0001);
    sky.transition(Weather::Mist, 6);
    assert_eq!(sky.sample(), mid);
    let mut restored = sky.clone();
    sky.advance(6);
    restored.advance(3);
    restored.advance(3);
    assert_eq!(sky.sample(), restored.sample());
    let mist = sky.sample();
    assert!(mist.density > mid.density && mist.rain == 0.);
    sky.transition(Weather::Clear, 0);
    assert!(sky.sample().density < mist.density);
    assert!(sky.sample().directional[0] > mist.directional[0]);
    sky.transition(Weather::Storm, 1);
    sky.advance(u64::MAX);
    assert_eq!(sky.sample().rain, 1.);
}
