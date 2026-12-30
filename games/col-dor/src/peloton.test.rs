include!("main.rs");

#[test]
fn articulated_kit_keeps_frame_fixed_while_riding() {
    let mut r = Race::new(SEED).riders[0];
    let sample = |r: &race::Rider| peloton::pose(r, [255, 190, 20], [178, 112, 86], 1);
    let a = sample(&r);
    r.phase = 1.6;
    r.d += 0.7;
    r.watts = 810.;
    let b = sample(&r);
    assert_eq!(a.len(), b.len());
    assert!(a.len() > 3000);
    assert!(
        a.iter()
            .chain(&b)
            .all(|(p, _)| p.is_finite() && p.z >= -0.01 && p.z < 1.85)
    );
    let moved = a.iter().zip(&b).filter(|(p, q)| p.0 != q.0).count();
    assert!(moved > 1000 && a.len() - moved > 400);
    assert!(peloton::triangles().all(|face| face.into_iter().all(|i| i < a.len())));
}

#[test]
fn team_colors_change_without_rebuilding_the_bike() {
    let r = Race::new(SEED).riders[0];
    let a = peloton::pose(&r, [255, 200, 30], [160; 3], 1);
    let b = peloton::pose(&r, [34, 80, 224], [160; 3], 1);
    assert!(a.iter().zip(&b).all(|(a, b)| a.0 == b.0));
    assert!(a.iter().zip(&b).filter(|(a, b)| a.1 != b.1).count() > 150);
}
