#[path = "navigation/simulation.rs"]
mod simulation;
use simulation::{GOALS, Patrol, WALL, terrain};
use vonk_core::{
    math::{Matrix4, Point3 as P, Vector3 as V},
    render::{Gpu3, GpuVertex, IndexedMesh},
};

fn triangle(vertices: &mut Vec<GpuVertex>, points: [P; 3], color: [f32; 3]) {
    vertices.extend(points.map(|p| GpuVertex {
        position: p.to_array(),
        color,
    }));
}
fn block(vertices: &mut Vec<GpuVertex>, lo: P, hi: P, color: [f32; 3]) {
    let base = [
        lo,
        P::new(hi.x, lo.y, lo.z),
        P::new(hi.x, lo.y, hi.z),
        P::new(lo.x, lo.y, hi.z),
    ];
    let top = base.map(|p| p + V::Y * (hi.y - lo.y));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let side = color.map(|c| c * 0.6);
        triangle(vertices, [base[i], base[j], top[i]], side);
        triangle(vertices, [top[i], top[j], base[j]], side);
    }
    triangle(vertices, [top[0], top[1], top[2]], color);
    triangle(vertices, [top[0], top[2], top[3]], color);
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gpu = Gpu3::new(560, 320)?;
    let mut patrol = Patrol::new();
    let mut view = Matrix4::IDENTITY;
    view.rows[0].x = 0.25;
    view.rows[0].w = -0.875;
    view.rows[1].y = 0.22;
    view.rows[1].z = -0.38;
    view.rows[1].w = 0.6;
    view.rows[2].y = -0.15;
    view.rows[2].z = -0.08;
    view.rows[2].w = 0.85;
    let mut scene = Vec::new();
    for (i, face) in terrain().iter().enumerate() {
        let shade = if i % 2 == 0 { 0.03 } else { 0. };
        let ramp = face.normal().y.abs() < 0.99;
        triangle(
            &mut scene,
            face.vertices(),
            [
                0.09 + shade,
                if ramp { 0.35 } else { 0.17 + shade },
                0.24 + shade,
            ],
        );
    }
    block(
        &mut scene,
        P::from_array(WALL.0),
        P::from_array(WALL.1),
        [0.64, 0.25, 0.25],
    );
    let mut ppm = b"P6\n560 1280\n255\n".to_vec();
    let colors = [[1., 0.65, 0.05], [0.05, 0.9, 1.]];
    for tick in 0..=240 {
        if tick > 0 {
            patrol.tick();
        }
        if ![0, 52, 98, 240].contains(&tick) {
            continue;
        }
        let mut vertices = scene.clone();
        for (i, p) in patrol.positions().into_iter().enumerate() {
            let r = V::new(0.12, 0., 0.12);
            block(
                &mut vertices,
                GOALS[i] - r,
                GOALS[i] + r + V::Y * 0.015,
                [0.3, 1., 0.4],
            );
            block(&mut vertices, p - r, p + r + V::Y * 0.35, colors[i]);
        }
        let indices = (0..u32::try_from(vertices.len())?).collect();
        let pixels = gpu.render(&IndexedMesh::new(vertices, indices)?, view)?;
        let rgba = pixels.as_chunks::<4>().0;
        for color in colors {
            assert!(rgba.iter().any(|pixel|(0..3).all(|c|(f32::from(pixel[c])-color[c]*255.).abs()<1.)));
        }
        for pixel in rgba {
            ppm.extend_from_slice(&pixel[..3]);
        }
        println!(
            "{} tick {tick}: {:?}, visible {:?}",
            gpu.adapter_name(),
            patrol.positions(),
            patrol.seen
        );
    }
    assert_eq!(patrol.positions(), GOALS);
    if let Some(path) = std::env::args_os().nth(1) {
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
