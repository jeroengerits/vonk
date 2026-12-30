include!("labs.rs");

#[test]
fn driving_uses_the_same_grip_as_the_shore() -> LabResult<()> {
    for tick in [0, 100, 160, 300, 490] {
        let mut drive = Drive {
            speed: 10.,
            brake: true,
            ..Drive::default()
        };
        drive.step(tick);
        let grip = 1. - 0.5 * coast(7, tick)?.wetness;
        assert_eq!(drive.speed, 10. - 9.81 * grip / 60.);
    }
    Ok(())
}

#[test]
fn suspension_and_steering_are_sampled_at_display_ticks() -> LabResult<()> {
    let track = wheel_track(0.)?;
    assert!(track[55].lift > 0.07);
    assert!(track[110].steer > 0.);
    assert!(track[111].roll > track[110].roll);
    assert_eq!(track, wheel_track(0.)?);
    Ok(())
}

#[test]
fn weather_restores_buoy_and_wet_shore() -> LabResult<()> {
    let storm = coast(72, 150)?;
    assert!(storm.wetness > 0.5 && storm.rain > 0.9);
    let clear = coast(72, 360)?;
    assert!(clear.wetness < storm.wetness);
    assert_ne!(storm.buoy, clear.buoy);
    assert_ne!(storm.shore, clear.shore);
    assert_eq!(storm, coast(72, 150)?);
    assert_ne!(storm, coast(73, 150)?);
    Ok(())
}

#[test]
fn wet_braking_replays_and_needs_more_road() -> LabResult<()> {
    let dry = brake(0.)?;
    let wet = brake(1.)?;
    assert!(dry.lateral > 0. && dry.suspension_travel >= 0.07);
    assert!((11. ..12.).contains(&dry.distance));
    assert!(wet.distance > dry.distance * 1.9);
    assert_eq!(dry, brake(0.)?);
    assert_eq!(wet, brake(1.)?);
    Ok(())
}

#[test]
fn moving_listener_reverses_dominant_channel() -> LabResult<()> {
    let storm = coast(72, 150)?;
    for x in [-2., 2.] {
        let frames = sound(&storm, x, 72)?;
        let balance: f32 = frames.iter().map(|[l, r]| l * l - r * r).sum();
        assert!(balance * x > 0.);
        assert!(frames[8000..].iter().any(|[l, r]| l.abs() + r.abs() > 0.01));
    }
    Ok(())
}
