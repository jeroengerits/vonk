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
    pub coast: Option<labs::Coast>,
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
        self.coast = None;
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
            Scene::Waterfront | Scene::Drive => {
                if self.shore.as_ref().is_none_or(|s| s.tide.seed != view.seed) {
                    self.shore = Some(Shore {
                        tide: labs::Tide::new(view.seed)?,
                        stream: TerrainStream::new(view.seed, 1, 4)?,
                    });
                }
                let shore = self.shore.as_mut().ok_or("missing shore")?;
                let coast = shore.tide.advance(view.tick % 3600)?;
                self.sky = Some(coast.sky);
                let drive = matches!(view.scene, Scene::Drive);
                let distance = if drive {
                    16. + view.drive.distance.rem_euclid(360.)
                } else {
                    16. + (view.tick % 3600) as f32 / 10.
                };
                let mut pieces = shore.landscape(distance, &coast)?;
                if drive {
                    route(&mut pieces, view.drive);
                }
                self.coast = Some(coast);
                Ok(pieces)
            }
            _ => Ok(view.pieces().collect()),
        }
    }
}

#[cfg(feature = "accelerated")]
pub(super) fn weather(view: View, coast: &labs::Coast) -> Vec<vonk_core::render::WorldEmitter> {
    use vonk_core::render::WorldEmitter;
    let mut random = vonk_core::random::Random::new(view.seed);
    let mut emitters = Vec::new();
    let line = -1. + coast.shore.unwrap_or_default() as f32;
    let drift = coast.wind * 0.024;
    for i in 0..48 {
        let x = (random.next_u64() >> 48) as f32 / 65536. * 12. - 6.;
        let z = (random.next_u64() >> 48) as f32 / 65536. * 8. - 4.;
        let seed = random.next_u64() as u32;
        if i as f32 >= coast.rain.clamp(0., 1.) * 48. {
            break;
        }
        emitters.push(WorldEmitter {
            origin: [x, line + 4.8, z],
            velocity: [drift, -0.16, 0.],
            spread: [0.012, 0., 0.012],
            rate: 13 + i % 8,
            lifetime: 30,
            seed,
            size: [0.018, 0.032],
            color: [[150, 193, 230, 80], [190, 225, 255, 175]],
            max_pixels: 4,
        });
        emitters.push(WorldEmitter {
            origin: [x + 30. * drift, line + 0.015, z],
            velocity: [drift * 0.5, 0.034, 0.],
            spread: [0.045, 0.017, 0.045],
            rate: 20,
            lifetime: 7,
            seed,
            size: [0.06, 0.01],
            color: [[200, 237, 255, 190], [160, 210, 255, 0]],
            max_pixels: 6,
        });
    }
    if matches!(view.scene, Scene::Drive) && view.drive.speed > 0. && coast.wetness > 0. {
        for side in [-1., 1.] {
            emitters.push(WorldEmitter {
                origin: [-0.5, -0.61, view.drive.lane + side * 0.7],
                velocity: [-view.drive.speed * 0.012, 0.023, side * 0.018],
                spread: [0.02, 0.018, 0.014],
                rate: u16::try_from((view.drive.speed * coast.wetness * 12.) as i32).unwrap_or(0),
                lifetime: 12,
                seed: view.seed as u32,
                size: [0.045, 0.09],
                max_pixels: 8,
                color: [[185, 224, 255, 140], [135, 201, 255, 0]],
            });
        }
    }
    emitters
}

fn route(pieces: &mut Vec<Piece>, d: labs::Drive) {
    let start = -d.distance;
    if start > -14. {
        pieces.push(block(2, V::new(start, 0., -2.7), V::new(4., 1.4, 0.12)));
        for x in [-3., 0., 3.] {
            pieces.push(block(
                1,
                V::new(start + x, 0., -2.5),
                V::new(0.06, 1.4, 0.12),
            ));
        }
        pieces.push(block(2, V::new(start, -0.82, 0.), V::new(4., 0.12, 3.)));
    }
    pieces.push(block(3, V::new(0., -0.8, 0.), V::new(16., 0.15, 2.1)));
    for i in -4..=4 {
        for side in [-1., 1.] {
            pieces.push(block(
                2,
                V::new(i as f32 * 3. - d.distance % 3., -0.64, side * 1.95),
                V::new(0.78, 0.012, 0.04),
            ));
        }
    }
    let mut car = vehicle(labs::Wheels {
        roll: d.distance / 0.28,
        steer: d.steer,
        lift: 0.018 * (d.distance * 3.).sin(),
    });
    for side in [-1., 1.] {
        car.push(block(
            5,
            V::new(1.95, -0.4, side * 0.49),
            V::new(0.05, 0.1, 0.14),
        ));
        car.push(block(
            5,
            V::new(2.85, -0.97, side * 0.49),
            V::new(0.85, 0.012, 0.17),
        ));
    }
    for (color, pose, size) in car {
        pieces.push((
            color,
            M::from_translation(V::new(0., 0.33, d.lane)) * pose,
            size,
        ));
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
