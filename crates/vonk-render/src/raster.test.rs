use vonk_math::{Matrix4, Point3, Projection3, Radians};
use vonk_render::{Canvas3, Color, Rect, Texture, Vertex3};

const WHITE: Color = Color::rgb(255, 255, 255);
const RED: Color = Color::rgb(230, 0, 0);

fn face(z: f32) -> [Vertex3; 3] {
    [(-1., 1.), (-1., -1.), (1., 1.)].map(|(x, y)| Vertex3 {
        position: Point3::new(x, y, z),
        uv: [0., 0.],
    })
}

#[test]
fn half_frame_includes_diagonal_and_clear_resets_depth() {
    let mut frame = Canvas3::new(64, 64).unwrap();
    assert_eq!(frame.canvas().size(), (64, 64));
    assert!(frame.canvas().pixels().iter().all(|&b| b == 0));
    frame.triangle(Matrix4::IDENTITY, face(0.5), WHITE, None);
    for (i, &rgb) in frame
        .canvas()
        .pixels()
        .as_chunks::<3>()
        .0
        .iter()
        .enumerate()
    {
        assert_eq!(
            rgb,
            if i % 64 + i / 64 <= 63 {
                [255; 3]
            } else {
                [0; 3]
            }
        );
    }
    frame.overlay().rect(0, 0, 1, 1, RED);
    assert_eq!(&frame.canvas().pixels()[..6], [230, 0, 0, 255, 255, 255]);
    frame.clear(WHITE);
    assert!(frame.canvas().pixels().iter().all(|&b| b == 255));
    frame.triangle(Matrix4::IDENTITY, face(0.75), RED, None);
    assert_eq!(&frame.canvas().pixels()[..3], [230, 0, 0]);
}

#[test]
fn depth_is_order_independent_and_overlay_is_last() {
    assert!(Canvas3::new(0, 1).is_err());
    let mut frame = Canvas3::new(5, 3).unwrap();
    for order in [[0., 1.], [1., 0.]] {
        frame.clear(Color::rgb(1, 2, 3));
        for z in order {
            let mut tri = face(z);
            if z == 0. {
                tri.reverse();
            }
            frame.triangle(
                Matrix4::IDENTITY,
                tri,
                if z == 0. { RED } else { WHITE },
                None,
            );
        }
        frame.triangle(Matrix4::IDENTITY, face(0.), WHITE, None);
        let pixels = frame.canvas().pixels();
        assert_eq!(&pixels[..3], &[230, 0, 0]);
        assert_eq!(&pixels[42..], &[1, 2, 3]);
        frame.overlay().fill(Rect::new(0, 0, 1, 1), WHITE);
        assert_eq!(&frame.canvas().pixels()[..3], &[255; 3]);
    }
}

#[test]
fn clips_crossing_faces_and_rejects_invalid_input() {
    let mut frame = Canvas3::new(8, 8).unwrap();
    let p = Projection3::perspective(Radians::from_degrees(90.), 1., 1., 8.)
        .unwrap()
        .to_matrix4();
    for z in [-9., -0.1, 1., f32::NAN] {
        frame.triangle(p, face(z), WHITE, None);
    }
    frame.triangle(p, [face(-2.)[0]; 3], WHITE, None);
    assert!(frame.canvas().pixels().iter().all(|&x| x == 0));
    let mut tri = face(-2.);
    tri[0].position = Point3::new(-2., 2., 0.5);
    frame.triangle(p, tri, WHITE, None);
    assert!(frame.canvas().pixels().contains(&255));
    assert_eq!(&frame.canvas().pixels()[189..], &[0; 3]);
}

#[test]
fn texture_cutouts_leave_depth_available_and_uvs_follow_perspective() {
    let mut frame = Canvas3::new(8, 8).unwrap();
    let texture = Texture::new(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 0]).unwrap();
    let p = Projection3::perspective(Radians::from_degrees(90.), 1., 1., 8.)
        .unwrap()
        .to_matrix4();
    let mut tri = face(-1.);
    tri[2] = Vertex3 {
        position: Point3::new(4., 4., -4.),
        uv: [1., 0.],
    };
    frame.triangle(p, tri, WHITE, Some(&texture));
    frame.triangle(Matrix4::IDENTITY, face(1.), WHITE, None);
    assert_eq!(&frame.canvas().pixels()[15..18], &[255, 0, 0]);
    assert_eq!(&frame.canvas().pixels()[18..21], &[255, 255, 255]);
}
