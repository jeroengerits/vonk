use vonk_core::{
    math::{Matrix4, Point3, Projection3, Radians, Vector3},
    render::{Canvas3, Color, Texture, Vertex3},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut frame = Canvas3::new(320, 240)?;
    let projection =
        Projection3::perspective(Radians::from_degrees(55.), 4. / 3., 0.1, 100.).unwrap();
    let view = Matrix4::from_translation(Vector3::new(0., 0., -5.));
    let model = Matrix4::from_rotation_x(0.45) * Matrix4::from_rotation_y(-0.65);
    let mvp = projection.to_matrix4() * view * model;
    let points = [
        [-1., -1., -1.],
        [1., -1., -1.],
        [1., 1., -1.],
        [-1., 1., -1.],
        [-1., -1., 1.],
        [1., -1., 1.],
        [1., 1., 1.],
        [-1., 1., 1.],
    ]
    .map(Point3::from_array);
    let texture = Texture::new(
        2,
        2,
        vec![
            255, 255, 255, 255, 180, 180, 180, 255, 180, 180, 180, 255, 255, 255, 255, 255,
        ],
    )
    .unwrap();
    let background = Color::rgb(14, 22, 38);
    frame.clear(background);
    for (indices, color) in [
        ([4, 5, 6, 7], Color::rgb(51, 218, 191)),
        ([0, 1, 2, 3], Color::rgb(51, 218, 191)),
        ([0, 4, 7, 3], Color::rgb(74, 135, 229)),
        ([1, 5, 6, 2], Color::rgb(74, 135, 229)),
        ([3, 2, 6, 7], Color::rgb(255, 192, 85)),
        ([0, 1, 5, 4], Color::rgb(255, 192, 85)),
    ] {
        let uv = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];
        for face in [[0, 1, 2], [0, 2, 3]] {
            frame.triangle(
                mvp,
                face.map(|i| Vertex3 {
                    position: points[indices[i]],
                    uv: uv[i],
                }),
                color,
                Some(&texture),
            );
        }
    }
    let pixels = frame.canvas().pixels();
    let visible = pixels
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|p| **p != background.channels())
        .count();
    assert!(visible > 0 && visible < 320 * 240);
    println!("{visible} foreground pixels");
    if let Some(path) = std::env::args_os().nth(1) {
        use std::io::Write;
        let mut file = std::fs::File::create_new(path)?;
        file.write_all(b"P6\n320 240\n255\n")?;
        file.write_all(pixels)?;
    }
    Ok(())
}
