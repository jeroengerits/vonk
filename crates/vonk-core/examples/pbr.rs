use vonk_core::{
    math::Matrix4,
    render::{DirectionalShadow, Gpu3, Lighting, PbrView, import_pbr},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let model = import_pbr(include_bytes!("../../vonk-render/examples/metal.gltf"))?;
    let surface = &model[0];
    let gpu = Gpu3::new(320, 240)?;
    let mut projection = Matrix4::IDENTITY;
    projection.rows[0].z = -1.;
    projection.rows[0].w = 0.5;
    let mut view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        light: Lighting {
            ambient: [0.08; 3],
            directional: [2.; 3],
            to_light: [-1., 0., -1.],
        },
        shadow: None,
    };
    let clear = gpu.render_pbr(&surface.mesh, &surface.material, view)?;
    view.shadow = Some(DirectionalShadow {
        projection,
        bias: 0.002,
    });
    let pixels = gpu.render_pbr(&surface.mesh, &surface.material, view)?;
    let i = 4 * (120 * 320 + 176);
    println!(
        "{}: receiver without shadow {:?}, with shadow {:?}",
        gpu.adapter_name(),
        &clear[i..i + 4],
        &pixels[i..i + 4]
    );
    if pixels[i] >= clear[i] {
        return Err("receiver was not shadowed".into());
    }
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = b"P6\n320 240\n255\n".to_vec();
        for pixel in pixels.as_chunks::<4>().0 {
            ppm.extend_from_slice(&pixel[..3]);
        }
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
