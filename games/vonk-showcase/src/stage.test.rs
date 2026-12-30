include!("main.rs");

#[cfg(feature = "accelerated")]
#[test]
fn weather_replays_within_budget_and_tracks_water_and_wind() -> Result<()> {
    let v = options(["--scene", "waterfront", "--tick", "150"])?.view;
    let mut coast = labs::coast(v.seed, v.tick)?;
    let rain = stage::weather(v, &coast);
    assert_eq!(rain.len(), 96);
    assert_eq!(rain, stage::weather(v, &labs::coast(v.seed, v.tick)?));
    let count: u32 = rain.iter().map(|e| e.frame(v.tick).unwrap().count).sum();
    assert!((1..=624).contains(&count));
    assert!(rain.iter().all(|e| e.max_pixels <= 6));
    coast.wind += 1.;
    coast.shore = Some(0.75);
    let changed = stage::weather(v, &coast);
    assert_ne!(changed[0].velocity, rain[0].velocity);
    assert!(changed[1].origin[1] > -0.25);
    coast.rain = 0.;
    assert!(stage::weather(v, &coast).is_empty());
    Ok(())
}

#[test]
fn crossing_and_reset_restore_the_same_shore() -> Result<()> {
    let mut stage = stage::Stage::default();
    let launch = options(["--scene", "waterfront", "--tick", "159"])?.view;
    let mut v = launch;
    let initial = stage.build(v)?;
    assert!(initial.iter().any(|piece| piece.0 == 4));
    let sky = stage.sky;
    v.apply(Action::Step, launch);
    assert!(stage.build(v)? != initial);
    v.tick = 860;
    stage.build(v)?;
    v.apply(Action::Reset, launch);
    assert!(stage.build(v)? == initial);
    assert_eq!(stage.sky, sky);
    let mut canvas = Canvas3::new(W, H)?;
    assert!(software_frame(&mut canvas, v, &mut stage)?.contains(&srgb(sky.unwrap()[0])));
    Ok(())
}

#[cfg(feature = "accelerated")]
#[test]
#[ignore = "requires a graphics adapter"]
fn motion_and_waterfront_resume_and_rewind() -> Result<()> {
    let mut draw = accelerated(None)?;
    for (scene, tick) in [("motion", "110"), ("waterfront", "159"), ("drive", "150")] {
        let launch = options(["--scene", scene, "--tick", tick])?.view;
        let mut v = launch;
        let initial = draw(v)?;
        assert!(initial == draw(v)?);
        v.apply(Action::Step, launch);
        assert!(initial != draw(v)?);
        v.apply(Action::Reset, launch);
        assert!(initial == draw(v)?);
    }
    Ok(())
}

#[test]
fn drive_replays_across_quality_and_brakes_on_the_pier() -> Result<()> {
    let launch = options(["--scene", "drive"])?.view;
    let mut v = launch;
    let mut canvas = Canvas3::new(W, H)?;
    let mut stage = stage::Stage::default();
    let start = software_frame(&mut canvas, v, &mut stage)?;
    v.apply(Action::Quality, launch);
    v.advance(150);
    assert_eq!(
        v.drive,
        options(["--scene", "drive", "--tick", "150"])?.view.drive
    );
    assert!(v.drive.distance > 12.);
    assert!(software_frame(&mut canvas, v, &mut stage)? != start);
    v.drive.steer = 0.4;
    v.drive.brake = true;
    v.advance(150);
    assert!(v.drive.lane > 0. && v.drive.speed == 0.);
    v.apply(Action::Reset, launch);
    assert_eq!(v.drive, launch.drive);
    assert!(software_frame(&mut canvas, v, &mut stage)? == start);
    Ok(())
}

#[cfg(feature = "accelerated")]
#[test]
fn blended_hand_tracks_the_ground_on_resume() -> Result<()> {
    let rig = vonk_core::render::Skin::from_cooked(include_bytes!("../mechanic.vskn"))?;
    for tick in [0, 30, 60, 90, 119, 120] {
        let pose = stage::mechanic_pose(&rig, tick)?;
        assert_eq!(pose, stage::mechanic_pose(&rig, tick)?);
        let tip = pose[2].transform_point3(Vector3::X * 0.6);
        assert!((tip.y - 0.08).abs() < 0.001, "{tick} {tip:?}");
    }
    Ok(())
}
