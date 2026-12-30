include!("main.rs");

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
    for (scene, tick) in [("motion", "110"), ("waterfront", "159")] {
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
