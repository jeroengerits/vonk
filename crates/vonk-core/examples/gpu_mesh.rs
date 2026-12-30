use vonk_core::{
    math::Matrix4,
    render::{Gpu3, GpuVertex, IndexedMesh},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let vertices = [
        [-0.8, -0.8, 0.6],
        [0.8, -0.8, 0.6],
        [0.8, 0.8, 0.6],
        [-0.8, 0.8, 0.6],
        [-0.5, -0.4, 0.2],
        [0.5, -0.4, 0.2],
        [0., 0.6, 0.2],
    ]
    .into_iter()
    .enumerate()
    .map(|(i, position)| GpuVertex {
        position,
        color: if i < 4 { [0., 0.5, 1.] } else { [1., 0.5, 0.] },
    })
    .collect();
    let mesh = IndexedMesh::new(vertices, vec![4, 5, 6, 0, 1, 2, 0, 2, 3])?;
    let gpu = Gpu3::new(320, 240)?;
    let rgba = gpu.render(&mesh, Matrix4::IDENTITY)?;
    let center = 4 * (120 * 320 + 160);
    println!(
        "{}: center RGBA {:?}",
        gpu.adapter_name(),
        &rgba[center..center + 4]
    );
    if rgba[center] != 255 || rgba[center + 2] != 0 {
        return Err("unexpected depth result".into());
    }
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = b"P6\n320 240\n255\n".to_vec();
        for pixel in rgba.as_chunks::<4>().0 {
            ppm.extend_from_slice(&pixel[..3]);
        }
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
