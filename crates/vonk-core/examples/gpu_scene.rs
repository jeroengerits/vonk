use vonk_core::{
    math::Matrix4,
    render::{
        DirectionalShadow, Gpu3, GpuBatch, GpuVertex, IndexedMesh, Lighting, LitVertex,
        PbrMaterial, PbrView,
    },
};

fn quad(radius: f32) -> IndexedMesh {
    let vertices = [
        [-radius, -radius],
        [radius, -radius],
        [radius, radius],
        [-radius, radius],
    ]
    .map(|[x, y]| LitVertex {
        vertex: GpuVertex {
            position: [x, y, 0.],
            color: [1.; 3],
        },
        normal: [0., 0., -1.],
        uv: [0.; 2],
    });
    IndexedMesh::lit(vertices.to_vec(), vec![0, 1, 2, 0, 2, 3]).unwrap()
}

fn place(x: f32, y: f32, z: f32) -> Matrix4 {
    let mut m = Matrix4::IDENTITY;
    m.rows[0].w = x;
    m.rows[1].w = y;
    m.rows[2].w = z;
    m
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gpu = Gpu3::new(320, 240)?;
    let floor = gpu.upload_mesh(&quad(0.95))?;
    let tiles = gpu.upload_mesh(&quad(0.15))?;
    let matte = gpu.upload_material(&PbrMaterial::default())?;
    let mut paint = PbrMaterial::default();
    paint.base.factor = [0.1, 0.45, 0.9];
    let mut blue = gpu.upload_material(&paint)?;
    let mut args = std::env::args_os().skip(1).peekable();
    blue.clear_coat = args.next_if(|arg| arg == "--coat").is_some();
    let batches = [
        GpuBatch {
            mesh: &floor,
            material: &matte,
            transforms: &[place(0., 0., 0.8)],
        },
        GpuBatch {
            mesh: &tiles,
            material: &blue,
            transforms: &[place(-0.45, -0.3, 0.3), place(-0.45, 0.3, 0.3)],
        },
    ];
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
    let clear = gpu.render_scene(&batches, view)?;
    let mut projection = place(0.5, 0., 0.);
    projection.rows[0].z = -1.;
    view.shadow = Some(DirectionalShadow {
        projection,
        bias: 0.002,
    });
    let pixels = gpu.render_scene(&batches, view)?;
    for y in [84, 156] {
        let i = 4 * (y * 320 + 168);
        println!(
            "{}: floor at (168,{y}) {:?} -> {:?}",
            gpu.adapter_name(),
            &clear[i..i + 4],
            &pixels[i..i + 4]
        );
        if pixels[i] >= clear[i] {
            return Err("missing cross-object shadow".into());
        }
    }
    if let Some(path) = args.next() {
        let mut ppm = b"P6\n320 240\n255\n".to_vec();
        for pixel in pixels.as_chunks::<4>().0 {
            ppm.extend_from_slice(&pixel[..3]);
        }
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
