use std::f32::consts::{FRAC_PI_2, PI};
use vonk_camera::{OrbitCamera, Projection};
use vonk_math::{Matrix4, Point3, Radians, Vector3, Vector4};

const TOLERANCE: f32 = 1e-5;
const PERSPECTIVE: Projection = Projection::Perspective(Radians::new(FRAC_PI_2));

fn camera() -> OrbitCamera {
    OrbitCamera::new(Point3::ORIGIN, 4., 1., 8.).unwrap()
}

fn check(matrix: Matrix4, point: Point3, expected: [f32; 4]) {
    let Vector4 { x, y, z, w } = matrix * point.to_vector().extend(1.);
    for (actual, wanted) in [x, y, z, w].into_iter().zip(expected) {
        assert!((actual - wanted).abs() <= TOLERANCE, "{actual} != {wanted}");
    }
}

#[test]
fn accumulated_orbit_pan_and_zoom_move_the_eye_in_world_space() {
    let target = Point3::new(1., 2., 3.);
    let mut c = OrbitCamera::new(target, 10., 1., 40.).unwrap();
    assert_eq!(c.target(), target);
    assert_eq!(c.distance(), 10.);
    check(
        c.view().unwrap(),
        Point3::new(1., 2., 13.),
        [0., 0., 0., 1.],
    );

    c.orbit(Radians::from_degrees(45.), Radians::from_degrees(30.))
        .unwrap();
    check(
        c.view().unwrap(),
        Point3::new(1., 4., 3.),
        [0., 3_f32.sqrt(), -9., 1.],
    );
    c.orbit(Radians::from_degrees(45.), Radians::from_degrees(-30.))
        .unwrap();
    check(
        c.view().unwrap(),
        Point3::new(11., 2., 3.),
        [0., 0., 0., 1.],
    );
    c.pan(Vector3::new(3., -3., 2.)).unwrap();
    assert_eq!(c.target(), Point3::new(4., -1., 5.));
    assert_eq!(c.distance(), 10.);
    check(
        c.view().unwrap(),
        Point3::new(14., -1., 5.),
        [0., 0., 0., 1.],
    );
    c.zoom(-2.).unwrap();
    assert_eq!(c.distance(), 8.);
    assert_eq!(c.target(), Point3::new(4., -1., 5.));
    let view = c.view().unwrap();
    check(view, Point3::new(12., -1., 5.), [0., 0., 0., 1.]);
    check(view, c.target(), [0., 0., -8., 1.]);
    check(view, Point3::new(4., 1., 1.), [4., 2., -8., 1.]);
    c.zoom(-20.).unwrap();
    assert_eq!(c.distance(), 1.);
    c.zoom(50.).unwrap();
    assert_eq!(c.distance(), 40.);
}

#[test]
fn fixed_map_point_tracks_pan_and_zoom_in_both_projections() {
    let point = Point3::new(4., 1., 1.);
    let mut c = OrbitCamera::new(Point3::new(1., 2., 3.), 10., 1., 40.).unwrap();
    c.orbit(Radians::new(FRAC_PI_2), Radians::ZERO).unwrap();
    let project = |camera: &OrbitCamera, mode| {
        camera.projection(mode, 4., 2., 14.).unwrap() * camera.view().unwrap()
    };
    check(
        project(&c, Projection::Orthographic),
        point,
        [0.1, -0.2, 5. / 12., 1.],
    );
    check(project(&c, PERSPECTIVE), point, [0.5, -1., 35. / 6., 7.]);
    c.pan(Vector3::new(3., -3., 2.)).unwrap();
    check(
        project(&c, Projection::Orthographic),
        point,
        [0.2, 0.4, 2. / 3., 1.],
    );
    check(project(&c, PERSPECTIVE), point, [1., 2., 28. / 3., 10.]);
    c.zoom(-2.).unwrap();
    let ortho = project(&c, Projection::Orthographic);
    let perspective = project(&c, PERSPECTIVE);
    check(ortho, point, [0.25, 0.5, 0.5, 1.]);
    check(perspective, point, [1., 2., 7., 8.]);
    let near = Point3::new(10., 1., 1.);
    let far = Point3::new(-2., 1., 1.);
    check(ortho, near, [0.25, 0.5, 0., 1.]);
    check(ortho, far, [0.25, 0.5, 1., 1.]);
    check(perspective, near, [1., 2., 0., 2.]);
    check(perspective, far, [1., 2., 14., 14.]);
}

#[test]
fn pan_translates_eye_and_target_in_world_space_after_yaw() {
    let mut c = camera();
    c.orbit(Radians::new(FRAC_PI_2), Radians::ZERO).unwrap();
    c.pan(Vector3::new(1., 2., 3.)).unwrap();
    assert_eq!(c.target(), Point3::new(1., 2., 3.));
    let view = c.view().unwrap();
    check(view, c.target(), [0., 0., -4., 1.]);
    check(view, Point3::new(5., 2., 3.), [0., 0., 0., 1.]);
    check(view, Point3::new(1., 3., 2.), [1., 1., -4., 1.]);
}

#[test]
fn pitch_stops_before_both_poles_and_can_reverse() {
    for sign in [-1., 1.] {
        let mut c = camera();
        c.orbit(Radians::ZERO, Radians::new(sign * PI)).unwrap();
        let view = c.view().unwrap();
        check(view, Point3::ORIGIN, [0., 0., -4., 1.]);
        let up = view * Vector4::new(0., 1., 0., 0.);
        assert!(up.y > 0. && up.z * sign > 0.99);
        c.orbit(Radians::ZERO, Radians::new(sign * FRAC_PI_2))
            .unwrap();
        assert_eq!(c.view(), Some(view));
        c.orbit(Radians::ZERO, Radians::from_degrees(-89. * sign))
            .unwrap();
        assert_eq!(c.view(), camera().view());
    }
}

#[test]
fn zoom_clamps_distance_and_rescales_orthographic_frame() {
    let mut c = camera();
    c.zoom(-10.).unwrap();
    assert_eq!(c.distance(), 1.);
    c.zoom(20.).unwrap();
    assert_eq!(c.distance(), 8.);
    let clip = c.projection(Projection::Orthographic, 2., 0., 16.).unwrap() * c.view().unwrap();
    check(clip, Point3::new(8., 4., 0.), [1., 1., 0.5, 1.]);
    c.zoom(-4.).unwrap();
    assert_eq!(c.distance(), 4.);
}

#[test]
fn perspective_maps_near_and_far_to_zero_and_w() {
    let c = camera();
    let clip = c.projection(PERSPECTIVE, 2., 2., 8.).unwrap() * c.view().unwrap();
    check(clip, Point3::new(4., 2., 2.), [2., 2., 0., 2.]);
    check(clip, Point3::new(4., 2., -4.), [2., 2., 8., 8.]);
}

#[test]
fn combined_orbit_centers_an_offset_target() {
    let target = Point3::new(2., -3., 5.);
    let mut c = OrbitCamera::new(target, 4., 4., 4.).unwrap();
    c.orbit(Radians::new(0.7), Radians::new(0.4)).unwrap();
    c.zoom(1.).unwrap();
    check(c.view().unwrap(), target, [0., 0., -4., 1.]);
}

#[test]
fn nonfinite_targets_and_unrepresentable_matrices_fail() {
    assert!(OrbitCamera::new(Point3::new(0., f32::NAN, 0.), 4., 1., 8.).is_none());
    let c = OrbitCamera::new(Point3::new(0., 0., f32::MAX), f32::MAX, 1., f32::MAX).unwrap();
    assert!(c.view().is_none());
    assert!(c.projection(Projection::Orthographic, 4., 1., 8.).is_none());
}

#[test]
fn invalid_projections_fail() {
    let c = camera();
    for mode in [PERSPECTIVE, Projection::Orthographic] {
        for bad in [0., -1., f32::NAN, f32::INFINITY] {
            assert!(c.projection(mode, bad, 1., 8.).is_none());
            assert!(c.projection(mode, 1., 1., bad).is_none());
        }
        for near in [-1., 8., 9., f32::NAN] {
            assert!(c.projection(mode, 1., near, 8.).is_none());
        }
    }
    assert!(c.projection(PERSPECTIVE, 1., 0., 8.).is_none());
    for angle in [0., -1., PI, f32::NAN, f32::INFINITY] {
        assert!(
            c.projection(Projection::Perspective(Radians::new(angle)), 1., 1., 8.)
                .is_none()
        );
    }
}

#[test]
fn invalid_limits_and_nonfinite_changes_are_rejected_atomically() {
    for (distance, min, max) in [
        (0., 1., 8.),
        (9., 1., 8.),
        (4., 0., 8.),
        (4., 5., 3.),
        (f32::NAN, 1., 8.),
        (4., 1., f32::INFINITY),
    ] {
        assert!(OrbitCamera::new(Point3::ORIGIN, distance, min, max).is_none());
    }
    let mut c = camera();
    c.pan(Vector3::new(f32::MAX, 0., 0.)).unwrap();
    let before = c;
    assert!(c.pan(Vector3::new(f32::MAX, 0., 0.)).is_none());
    assert!(c.zoom(f32::INFINITY).is_none());
    assert!(c.orbit(Radians::new(1.), Radians::new(f32::NAN)).is_none());
    assert_eq!(c, before);
}
