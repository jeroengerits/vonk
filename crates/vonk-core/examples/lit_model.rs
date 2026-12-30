use vonk_core::{
    math::Matrix4,
    render::{Gpu3, Lighting, import_gltf},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let model = import_gltf(include_bytes!("../../vonk-render/examples/canopy.gltf"))?;
    let gpu = Gpu3::new(320, 240)?;
    let surface = &model[0];
    let light = Lighting {
        ambient: [0.25; 3],
        directional: [0.5; 3],
        to_light: [0., 0., -1.],
    };
    let pixels = gpu.render_lit(&surface.mesh, Matrix4::IDENTITY, &surface.material, light)?;
    let sample = |x: usize| {
        let i = 4 * (120 * 320 + x);
        &pixels[i..i + 4]
    };
    println!(
        "{}: lit canopy left {:?}, right {:?}",
        gpu.adapter_name(),
        sample(80),
        sample(240)
    );
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = b"P6\n320 240\n255\n".to_vec();
        for pixel in pixels.as_chunks::<4>().0 {
            ppm.extend_from_slice(&pixel[..3]);
        }
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
