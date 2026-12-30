include!("main.rs");

#[test]
fn course_and_peloton_use_every_surface_and_recycle_buffers() {
    let mut geometry = world::Geometry::default();
    let mut used = [false; 11];
    for (stage, distance) in [(0, 0.), (1, 1050.), (2, 1280.)] {
        let mut race = Race::new(SEED);
        race.stage = stage;
        for rider in &mut race.riders {
            rider.d += distance;
        }
        let scene = world::Scene::build(&race, false, Some(2), geometry);
        geometry = scene.geometry;
        let mut sea = false;
        for triangle in geometry.indices.as_chunks::<3>().0 {
            let id = geometry.vertices[triangle[0] as usize][3].to_le_bytes()[3];
            used[usize::from(id)] = true;
            sea |= id == 8;
        }
        assert_eq!(sea, stage == 2);
        assert!(geometry.painted().all(|(p, _)| p.is_finite()));
    }
    assert!(used.iter().all(|&active| active), "{used:?}");
}

#[test]
fn road_edges_follow_the_stage_at_two_metre_intervals() {
    let scene = world::Scene::build(&Race::new(SEED), false, None, Default::default());
    for z in [0., 2., 4.] {
        for side in [-1., 1.] {
            let x = race::center(0, z) + side * 3.3;
            let y = race::elevation(0, z);
            assert!(
                scene
                    .geometry
                    .painted()
                    .any(|(v, _)| v.z == z && (v.x - x).abs() < 0.0001 && (v.y - y).abs() < 0.0001)
            );
        }
    }
}

#[test]
fn cameras_keep_the_bike_in_front_on_all_three_courses() {
    for (stage, length) in race::LENGTH.into_iter().enumerate() {
        let mut race = Race::new(SEED);
        race.stage = stage;
        for d in [0., length * 0.55, length - 1.] {
            for rider in &mut race.riders {
                rider.d = d;
            }
            let scene = world::Scene::build(&race, false, None, Default::default());
            let wide = world::Scene::build(&race, true, None, Default::default());
            let rider = vonk_core::math::Vector3::new(
                race::center(stage, d),
                race::elevation(stage, d) + 1.,
                d,
            );
            let v = scene.camera()(rider);
            assert!(v.z < -3. && v.x.abs() < 1. && v.y.abs() < 1.);
            assert!(wide.camera()(rider).z < v.z);
            assert!(scene.geometry.painted().all(|(p, _)| p.is_finite()));
            assert!(
                scene
                    .geometry
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < scene.geometry.vertices.len())
            );
            assert_eq!(scene.rain > 0., stage == 1 && d == 1100.);
        }
    }
}
