use vonk_render::*;
#[test]
fn quarter_turn_and_inverse() {
    let v = Rect::new(1, 2, 4, 4);
    for z in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(Camera::new(v, [0.; 2], z, 0.).is_none());
    }
    let c = Camera::new(v, [0.; 2], 0.5, std::f64::consts::FRAC_PI_2).unwrap();
    assert_eq!(c.viewport().parts(), (1, 2, 4, 4));
    assert_eq!(c.screen([2., 0.]), [3., 5.]);
    let [x, y] = c.world(c.screen([3., 7.]));
    assert!((x - 3.).abs() < 1e-10 && (y - 7.).abs() < 1e-10);
}
