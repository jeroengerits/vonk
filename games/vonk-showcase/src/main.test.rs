include!("main.rs");

fn software(canvas: &mut Canvas3, view: View) -> Result<Vec<u8>> {
    software_frame(canvas, view, &mut stage::Stage::default())
}

#[test]
fn camera_paths_loop_and_leave_time_unchanged() -> Result<()> {
    let launch = options(["--tick", "23"])?.view;
    let mut v = launch;
    v.apply(Action::Camera, launch);
    v.apply(Action::Path, launch);
    let arc = v.eye();
    assert!((arc - launch.eye()).length() > 0.1);
    assert!((arc.length() - 7.).abs() < 0.00001);
    v.tick += 480;
    assert_eq!(v.eye(), arc);
    v.apply(Action::Path, launch);
    assert!(v.eye().length() > 7.);
    v.apply(Action::Path, launch);
    assert_eq!(v.eye(), launch.eye());
    v.apply(Action::Camera, launch);
    assert!(v.shot.is_none() && !v.free);
    assert_eq!(v.tick, 503);
    Ok(())
}

#[cfg(feature = "accelerated")]
#[test]
#[ignore = "requires a graphics adapter"]
fn shot_controls_and_rewind_reproduce_pixels() -> Result<()> {
    let launch = options([
        "--scene", "material", "--shot", "arc", "--tick", "23", "--glass",
    ])?
    .view;
    let mut draw = accelerated(None)?;
    let mut v = launch;
    v.moving_light = false;
    let still_light = draw(v)?;
    v.apply(Action::Step, launch);
    assert!(draw(v)? != still_light);
    let initial = draw(launch)?;
    for action in [
        Action::Exposure(1),
        Action::Aa,
        Action::Focus(6),
        Action::Path,
    ] {
        v = launch;
        v.apply(action, launch);
        assert!(draw(v)? != initial);
        assert_eq!(v.tick, launch.tick);
    }
    v.apply(Action::Step, launch);
    v.apply(Action::Reset, launch);
    assert!(draw(v)? == initial);
    Ok(())
}

#[cfg(feature = "accelerated")]
#[test]
#[ignore = "requires a graphics adapter"]
fn material_controls_change_pixels_and_reset() -> Result<()> {
    let launch = options(["--scene", "material", "--tick", "23"])?.view;
    let mut draw = accelerated(None)?;
    let initial = draw(launch)?;
    let mut showroom = launch;
    showroom.apply(Action::Environment, launch);
    let opaque = draw(showroom)?;
    assert!(opaque != initial);
    showroom.apply(Action::Environment, launch);
    assert!(draw(showroom)? != opaque);
    showroom.apply(Action::Environment, launch);
    assert!(draw(showroom)? == initial);
    for action in [
        Action::Roughness,
        Action::Coat,
        Action::Shadows,
        Action::Light,
    ] {
        let mut v = launch;
        v.apply(action, launch);
        assert!(draw(v)? != initial);
        v.apply(Action::Reset, launch);
        assert!(draw(v)? == initial);
    }
    Ok(())
}

#[test]
fn free_turn_keeps_eye_and_quality_preserves_timeline() -> Result<()> {
    let launch = options(["--tick", "59"])?.view;
    let mut v = launch;
    v.apply(Action::Travel(-1.), launch);
    let eye = v.eye();
    v.apply(Action::Orbit(30), launch);
    assert!((v.eye() - eye).length() < 0.00001);
    v.apply(Action::Camera, launch);
    assert!(!v.free);
    v.apply(Action::Light, launch);
    let light = v.light();
    v.apply(Action::Step, launch);
    assert_eq!(light, v.light());
    v.apply(Action::Quality, launch);
    assert!(v.reduced);
    assert_eq!(v.tick, 60);
    let mut cpu = renderer(true, None);
    let (a, preset) = cpu(v)?;
    assert_eq!(preset, "LOW CPU");
    v.apply(Action::Quality, launch);
    let (b, preset) = cpu(v)?;
    assert_eq!(preset, "CPU FALLBACK");
    assert!(a == b);
    Ok(())
}

#[cfg(feature = "accelerated")]
#[test]
fn cooked_panel_preserves_maps_scale_and_last_valid_reload() -> Result<()> {
    let original = cook_prop(1.)?;
    let scaled = cook_prop(0.75)?;
    assert_ne!(original, scaled);
    let panel = load_prop(Some(scaled.clone()))?;
    assert!(panel.material.normal.is_some() && panel.material.base.texture.is_some());
    assert!(panel.material.metallic_roughness.is_some());
    assert_eq!(panel.cook()?, scaled);
    assert_eq!(load_prop(Some(vec![0; 20]))?.cook()?, original);
    Ok(())
}

#[cfg(feature = "desktop")]
#[test]
fn focus_and_pause_freeze_time_and_overlay_stays_in_header() -> Result<()> {
    let mut v = options(["--tick", "17"])?.view;
    let mut play = Playback {
        focused: false,
        playing: true,
        remainder: 0,
    };
    let second = std::time::Duration::from_secs(1);
    assert!(!play.advance(&mut v, second));
    play.focused = true;
    assert!(play.advance(&mut v, second));
    play.playing = false;
    assert!(!play.advance(&mut v, second));
    assert_eq!(v.tick, 77);
    let mut frame = (vec![99; (W * H * 3) as usize], "HIGH PBR");
    overlay(&mut frame, v, false)?;
    let (bar, scene) = frame.0.split_at(24 * W as usize * 3);
    assert!(bar.contains(&240));
    assert!(scene.iter().all(|&b| b == 99));
    Ok(())
}

#[test]
fn reset_restores_launch_frame_after_scene_camera_and_time_changes() -> Result<()> {
    let launch = options([
        "--scene", "ring", "--seed", "73", "--tick", "92", "--yaw", "30",
    ])?
    .view;
    let mut canvas = Canvas3::new(W, H)?;
    let mut view = launch;
    let original = software(&mut canvas, view)?;
    assert_eq!(original.len(), (W * H * 3) as usize);
    assert!(
        original
            .as_chunks::<3>()
            .0
            .iter()
            .any(|p| p != &original[..3])
    );
    for action in [Action::Orbit(15), Action::Step, Action::Switch] {
        let before = software(&mut canvas, view)?;
        view.apply(action, launch);
        assert!(software(&mut canvas, view)? != before);
    }
    view.apply(Action::Reset, launch);
    assert!(software(&mut canvas, view)? == original);
    view.seed += 1;
    assert!(software(&mut canvas, view)? != original);
    Ok(())
}

#[test]
fn display_encodes_linear_midtones() {
    assert_eq!([0., 0.003, 0.18, 0.5, 1.].map(srgb), [0, 10, 118, 188, 255]);
}

#[test]
fn rejects_unknown_or_incomplete_arguments() {
    for args in [
        ["--scene", "missing"],
        ["--shot", "random"],
        ["--exposure", "-4"],
        ["--aa", "unknown"],
        ["--focus", "13"],
        ["--tick", "-1"],
        ["--yaw", "NaN"],
        ["--unknown", "1"],
    ] {
        assert!(options(args).is_err());
    }
    assert!(options(["--capture"]).is_err());
}
