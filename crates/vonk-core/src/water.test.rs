use vonk_core::{
    terrain::HeightMap,
    water::{Buoy, Water},
};

fn float() -> Buoy {
    Buoy {
        center: [4, 3],
        bottom: -1.,
        velocity: 0.,
        area: 3.,
        height: 2.,
        mass: 1500.,
    }
}

#[test]
fn moving_shore_wets_and_drains_a_shelf_without_crossing_a_ridge() {
    let mut bed = vec![-1.; 63];
    for row in bed.chunks_mut(9) {
        row[4] = 0.05;
        row[5] = 2.;
    }
    let mut water = Water::new(HeightMap::new(9, 7, bed).unwrap(), 0.).unwrap();
    let volume = water.volume();
    for _ in 0..10 {
        water.step_coupled(&mut [], 1000.).unwrap();
    }
    assert_eq!(water.surface(4., 3.), None);
    for z in 0..7 {
        water.disturb(3, z, 24.).unwrap();
    }
    let mut flooded = false;
    for _ in 0..1200 {
        water.step_coupled(&mut [], 1000.).unwrap();
        flooded |= water.surface(4., 3.).is_some();
        assert_eq!(water.surface(5., 3.), None);
        assert_eq!(water.surface(6., 3.), Some(0.));
        assert!((water.volume() - volume).abs() < 1e-9);
    }
    assert!(flooded);
    assert_eq!(water.surface(4., 3.), None);
}

#[test]
fn floating_body_displaces_water_settles_and_replays_after_removal() {
    let mut w = basin(3.);
    let mut bodies = [float()];
    let volume = w.volume();
    w.step_coupled(&mut bodies, 1000.).unwrap();
    assert!(bodies[0].velocity > 0.);
    assert!(w.surface(4., 3.).unwrap() > 0.);
    assert!(w.surface(2., 3.).unwrap() > 0.);
    let mut replay = (w.clone(), bodies);
    for tick in 1..1600 {
        if tick == 40 {
            w.disturb(1, 1, 6.).unwrap();
            replay.0.disturb(1, 1, 6.).unwrap();
        }
        w.step_coupled(&mut bodies, 1000.).unwrap();
        replay.0.step_coupled(&mut replay.1, 1000.).unwrap();
        assert_eq!(w, replay.0);
        assert_eq!(bodies, replay.1);
        assert!((w.volume() - volume).abs() < 1e-9);
        assert!(bodies[0].bottom.abs() < 2.);
    }
    let y = w.surface(4., 3.).unwrap();
    assert!((y - 1.5 / 63.).abs() < 1e-4, "{y}");
    assert!((y - bodies[0].bottom - 0.5).abs() < 1e-4);
    assert!(bodies[0].velocity.abs() < 1e-4);
    w.step_coupled(&mut [], 1000.).unwrap();
    assert!(w.surface(4., 3.).unwrap() < y);
    assert!((w.volume() - volume).abs() < 1e-9);
}

#[test]
fn light_prism_does_not_launch_and_a_heavy_one_rests_on_the_bed() {
    for mass in [1., 50000.] {
        let mut w = basin(3.);
        let mut bodies = [Buoy { mass, ..float() }];
        for _ in 0..900 {
            w.step_coupled(&mut bodies, 1000.).unwrap();
            assert!(
                (-3.0..=1.5).contains(&bodies[0].bottom),
                "{}",
                bodies[0].bottom
            );
        }
        if mass > 1000. {
            assert_eq!(bodies[0].bottom, -3.);
        } else {
            assert!(bodies[0].bottom.abs() < 0.01);
        }
    }
}

#[test]
fn invalid_coupling_preserves_water_and_every_body() {
    let mut w = basin(2.);
    let before = w.clone();
    for bad in [
        float(),
        Buoy {
            mass: 0.,
            ..float()
        },
        Buoy {
            center: [usize::MAX, 0],
            ..float()
        },
    ] {
        let mut b = [float(), bad];
        let original = b;
        assert!(w.step_coupled(&mut b, 1000.).is_err());
        assert_eq!(b, original);
        assert_eq!(w, before);
    }
    assert!(w.step_coupled(&mut [], f64::NAN).is_err());
    assert_eq!(w, before);
}

fn basin(depth: f32) -> Water {
    Water::new(HeightMap::new(9, 7, vec![-depth; 63]).unwrap(), 0.).unwrap()
}

#[test]
fn closed_edges_preserve_balanced_waves_and_damping_reduces_amplitude() {
    let mut w = basin(32.);
    w.disturb(0, 0, 6.).unwrap();
    w.disturb(8, 6, -6.).unwrap();
    let energy = |w: &Water| {
        let mut sum = 0.;
        let mut peaks = 0.;
        for z in 0..7 {
            for x in 0..9 {
                let y = w.surface(f64::from(x), f64::from(z)).unwrap();
                sum += y;
                peaks += y * y;
            }
        }
        assert!(sum.abs() < 1e-10);
        peaks
    };
    w.step();
    let first = energy(&w);
    for _ in 0..1200 {
        w.step();
    }
    assert!(energy(&w) < first * 0.001);
}

#[cfg(feature = "gpu3d")]
#[test]
#[ignore = "requires a graphics adapter"]
fn gpu_wave_changes_wet_pixels_only_and_restore_matches() {
    use vonk_core::{
        math::Matrix4,
        render::{Gpu3, Lighting, PbrMaterial, PbrView},
    };
    let gpu = Gpu3::new(128, 96).unwrap();
    assert!(basin(-1.).mesh().unwrap().is_none());
    let mut bed = vec![-4.; 63];
    for row in bed.chunks_mut(9) {
        row[4..].fill(2.);
    }
    let mut water = Water::new(HeightMap::new(9, 7, bed).unwrap(), 0.).unwrap();
    let mut transform = Matrix4::IDENTITY;
    transform.rows.swap(1, 2);
    transform.rows[0].x = 0.25;
    transform.rows[0].w = -1.;
    transform.rows[1].z = 1. / 3.;
    transform.rows[1].w = -1.;
    transform.rows[2].y = -0.1;
    transform.rows[2].w = 0.5;
    let view = PbrView {
        transform,
        eye: [4., 8., 3.],
        light: Lighting {
            ambient: [0.6; 3],
            directional: [1.; 3],
            to_light: [1., 1., 0.],
        },
        shadow: None,
    };
    let draw = |w: &Water| {
        gpu.render_pbr(&w.mesh().unwrap().unwrap(), &PbrMaterial::default(), view)
            .unwrap()
    };
    let still = draw(&water);
    water.disturb(2, 3, 9.).unwrap();
    let mut checkpoint = water.clone();
    water.step();
    let wave = draw(&water);
    assert_ne!(still, wave);
    for row in wave.as_chunks::<512>().0 {
        assert!(
            row[256..]
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[..3] == [0; 3])
        );
    }
    checkpoint.step();
    assert_eq!(draw(&checkpoint), wave);
    let mut bed = vec![-1.; 63];
    for row in bed.chunks_mut(9) {
        row[4] = 0.05;
        row[5..].fill(2.);
    }
    let mut dynamic = Water::new(HeightMap::new(9, 7, bed).unwrap(), 0.).unwrap();
    for z in 0..7 {
        dynamic.disturb(3, z, 24.).unwrap();
    }
    let mut replay = dynamic.clone();
    let visible = |water: &Water| {
        draw(water)
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[..3] != [0; 3])
            .count()
    };
    let original = visible(&dynamic);
    for _ in 0..20 {
        dynamic.step_coupled(&mut [], 1000.).unwrap();
        replay.step_coupled(&mut [], 1000.).unwrap();
        if dynamic.surface(4., 3.).is_some() {
            break;
        }
    }
    assert!(visible(&dynamic) > original);
    assert_eq!(draw(&dynamic), draw(&replay));
    for _ in 0..1200 {
        dynamic.step();
    }
    assert_eq!(visible(&dynamic), original);
}

#[test]
fn finite_speed_depth_and_dry_ridge_control_propagation() {
    let mut deep = basin(8.);
    let mut shallow = basin(2.);
    for w in [&mut deep, &mut shallow] {
        w.disturb(4, 3, 3.).unwrap();
        w.step();
        assert!(w.surface(4., 3.).unwrap() > 0.);
        assert_eq!(w.surface(5., 3.), Some(0.));
        w.step();
        assert_eq!(w.surface(5., 3.), w.surface(3., 3.));
        assert_eq!(w.surface(5., 3.), w.surface(4., 2.));
        assert_eq!(w.surface(6., 3.), Some(0.));
    }
    let wave = deep.surface(5., 3.).unwrap();
    assert!(wave > 0.);
    assert_eq!(wave, 4. * shallow.surface(5., 3.).unwrap());
    let mut bed = vec![-4.; 63];
    for row in bed.chunks_mut(9) {
        row[4] = 1.;
    }
    let mut w = Water::new(HeightMap::new(9, 7, bed).unwrap(), 0.).unwrap();
    assert_eq!(w.surface(4., 2.), None);
    assert!(w.disturb(4, 3, 1.).is_err());
    w.disturb(2, 3, 5.).unwrap();
    for _ in 0..300 {
        w.step();
        assert_eq!(w.surface(5., 3.), Some(0.));
    }
    assert_ne!(w.surface(3., 3.), Some(0.));
}

#[test]
fn lift_uses_only_displaced_water_and_tracks_a_moving_surface() {
    let mut w = basin(2.);
    let lift = |w: &Water, bottom| w.buoyancy([2., bottom, 3.], 2., 1., 1000.).unwrap();
    assert_eq!(lift(&w, 0.1), 0.);
    assert_eq!(lift(&w, -0.5), 9810.);
    assert_eq!(lift(&w, -1.), 19620.);
    assert_eq!(lift(&w, -2.5), 9810.);
    assert_eq!(lift(&w, -3.), 0.);
    w.disturb(2, 3, 6.).unwrap();
    w.step();
    assert!(lift(&w, -0.5) > 9810.);
    assert!(w.buoyancy([0.; 3], -1., 1., 1000.).is_err());
    assert_eq!(w.surface(-1., 0.), None);
    assert_eq!(w.surface(8., 6.), Some(0.));
}

#[test]
fn checkpoint_replays_disturbances_and_invalid_input_preserves_state() {
    let mut w = basin(5.);
    let before = w.clone();
    assert!(w.disturb(9, 3, 1.).is_err());
    assert!(w.disturb(4, 3, f64::NAN).is_err());
    assert_eq!(w, before);
    w.disturb(2, 3, 5.).unwrap();
    for _ in 0..17 {
        w.step();
    }
    let mut replay = w.clone();
    for tick in 17..900 {
        for state in [&mut w, &mut replay] {
            if tick == 45 {
                state.disturb(6, 1, -3.).unwrap();
            }
            state.step();
        }
        assert_eq!(w, replay);
        assert!(w.surface(3.2, 1.7).unwrap().is_finite());
    }
}
