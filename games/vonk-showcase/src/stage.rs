use super::{Result, Scene, View, labs};
use vonk_core::{
    math::{Matrix4 as M, Point3, Vector3 as V},
    streaming::TerrainStream,
    vegetation::Planting,
};

pub(super) type Piece = (usize, M, V);

#[derive(Default)]
pub(super) struct Stage {
    shore: Option<Shore>,
    wheels: Vec<labs::Wheels>,
    pub sky: Option<[f32; 3]>,
}

struct Shore {
    tide: labs::Tide,
    stream: TerrainStream<Vec<Piece>>,
}

fn block(color: usize, center: V, size: V) -> Piece {
    (color, M::from_translation(center), size)
}

impl Stage {
    pub fn build(&mut self, view: View) -> Result<Vec<Piece>> {
        self.sky = None;
        match view.scene {
            Scene::Motion => {
                if self.wheels.is_empty() {
                    self.wheels = labs::wheel_track(0.)?;
                }
                let i = (view.tick % self.wheels.len() as u64) as usize;
                let mut pieces = vehicle(self.wheels[i]);
                pieces.push(block(3, V::new(0., -1.08, 0.), V::new(4., 0.08, 2.5)));
                Ok(pieces)
            }
            Scene::Waterfront => {
                if self.shore.as_ref().is_none_or(|s| s.tide.seed != view.seed) {
                    self.shore = Some(Shore {
                        tide: labs::Tide::new(view.seed)?,
                        stream: TerrainStream::new(view.seed, 1, 4)?,
                    });
                }
                let shore = self.shore.as_mut().ok_or("missing shore")?;
                let coast = shore.tide.advance(view.tick % 3600)?;
                self.sky = Some(coast.sky);
                let distance = 16. + (view.tick % 3600) as f32 / 10.;
                shore.landscape(distance, &coast)
            }
            _ => Ok(view.pieces().collect()),
        }
    }
}

impl Shore {
    fn landscape(&mut self, distance: f32, coast: &labs::Coast) -> Result<Vec<Piece>> {
        let seed = self.tide.seed;
        self.stream.track(Point3::new(distance, 0., 16.))?;
        self.stream.settle(|tile| {
            let plants = tile.vegetation(
                seed,
                Planting {
                    density: 0.045,
                    ..Planting::default()
                },
            )?;
            let mut pieces = Vec::new();
            for sample in &tile.vertices {
                let [x, y, z] = sample.position;
                if x % 4. == 0.
                    && z % 4. == 0.
                    && x < tile.vertices[0].position[0] + 32.
                    && z < tile.vertices[0].position[2] + 32.
                {
                    let h = 0.72 + y.clamp(-2., 2.) * 0.28;
                    pieces.push(block(
                        3,
                        V::new(x, -1.6 + h * 0.5, z),
                        V::new(0.52, h * 0.5, 0.52),
                    ));
                }
            }
            for plant in plants {
                let [x, y, z] = plant.position;
                let h = 0.3 * plant.scale;
                pieces.push(block(
                    4,
                    V::new(x, -1. + y.clamp(-2., 2.) * 0.28 + h, z),
                    V::new(0.11, h, 0.11),
                ));
            }
            Ok(pieces)
        })?;
        let mut pieces = Vec::new();
        for (_, _, tile) in self.stream.residents() {
            for &(color, pose, scale) in tile {
                let p = pose.transform_point3(V::ZERO);
                let x = (p.x - distance) * 0.25;
                let z = (p.z - 16.) * 0.25;
                if x.abs() > 10. || !(-10. ..=-2.).contains(&z) {
                    continue;
                }
                let mut world = M::from_translation(V::new(x, p.y, z));
                if color == 4 {
                    world *= M::from_rotation_z(coast.wind * 0.15);
                }
                pieces.push((color, world, scale));
            }
        }
        let line = -1. + coast.shore.unwrap_or_default() as f32;
        pieces.push(block(0, V::new(0., line - 0.1, 0.), V::new(13., 0.1, 12.)));
        pieces.push(block(
            1,
            V::new(0., coast.buoy.bottom as f32 - 0.47, 0.),
            V::new(0.16, 0.52, 0.16),
        ));
        pieces.push(block(
            2,
            V::new(0., coast.buoy.bottom as f32 - 0.04, 0.),
            V::new(0.18, 0.07, 0.18),
        ));
        Ok(pieces)
    }
}

fn vehicle(w: labs::Wheels) -> Vec<Piece> {
    let mut pieces = vec![
        block(
            1,
            V::new(0.55, -0.43 - w.lift, 0.),
            V::new(1.38, 0.26, 0.68),
        ),
        block(0, V::new(0.45, 0.01 - w.lift, 0.), V::new(0.74, 0.24, 0.59)),
    ];
    for x in [-0.38, 1.48] {
        for z in [-0.67, 0.67] {
            let pose = M::from_translation(V::new(x, -0.7, z))
                * M::from_rotation_y(if x > 0. { w.steer } else { 0. })
                * M::from_rotation_z(-w.roll);
            for n in 0..4 {
                pieces.push((
                    3,
                    pose * M::from_rotation_z(n as f32 * std::f32::consts::FRAC_PI_4),
                    V::new(0.28, 0.115, 0.14),
                ));
            }
            pieces.push((2, pose, V::new(0.19, 0.035, 0.15)));
        }
    }
    pieces
}

#[cfg(feature = "accelerated")]
pub(super) fn mechanic_pose(rig: &vonk_core::render::Skin, tick: u64) -> Result<Vec<M>> {
    let phase = (tick % 120) as f32 / 120.;
    let angle = phase * std::f32::consts::TAU;
    let target = V::new(0.36 + 0.08 * angle.sin(), 0.08, 0.);
    let pose = rig.pose_ik(
        (0, phase * 2.),
        (1, phase * 2.),
        0.5 - 0.5 * angle.cos(),
        vonk_core::render::TwoBoneIk {
            joints: [1, 2],
            tip: V::X * 0.36,
            target,
            pole: V::Y,
            bend: [0., 2.9],
            swing: std::f32::consts::PI,
            weight: 1.,
        },
    )?;
    Ok(pose)
}
