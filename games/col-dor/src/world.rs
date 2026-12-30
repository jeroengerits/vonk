use super::{peloton, race::*};
use std::sync::LazyLock;
use vonk_core::{
    environment::{Environment, Weather},
    math::Vector3 as V,
    noise::Noise2,
    random::Random,
};

pub type Paint = [u8; 3];
const GOLD: Paint = [255, 203, 26];
const TEAM: [Paint; 6] = [
    [28, 103, 179],
    [236, 67, 47],
    [23, 184, 158],
    [176, 78, 173],
    [245, 244, 227],
    [244, 120, 23],
];

pub fn blend(a: Paint, b: Paint, t: f32) -> Paint {
    std::array::from_fn(|i| {
        let value = f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t;
        u8::try_from(value.round().clamp(0., 255.) as i16).unwrap_or_default()
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Model {
    Fir,
    Oak,
    Cypress,
    Lavender,
    Rock,
    House,
    Flag,
    Rail,
    Post,
    Arch,
    Road,
    Dash,
    Line,
    Alps,
    FirDetail,
    OakDetail,
    CypressDetail,
    LavenderDetail,
    RockDetail,
    HouseDetail,
    Meadow,
    Tassels,
    DistantOak,
    DistantCypress,
    DistantRail,
}
use Model::*;

struct Mesh {
    vertices: Vec<(V, Paint)>,
    indices: Vec<u32>,
}
static MODELS: LazyLock<Vec<Mesh>> = LazyLock::new(|| {
    let mut bytes = include_bytes!("../art/scenery.mesh").as_slice();
    let mut meshes = Vec::new();
    while !bytes.is_empty() {
        let (header, rest) = bytes.split_first_chunk::<8>().expect("Blender mesh header");
        let [nv, ni] = header
            .as_chunks::<4>()
            .0
            .first_chunk::<2>()
            .copied()
            .expect("two mesh counts")
            .map(u32::from_le_bytes);
        let (points, rest) = rest.split_at(nv as usize * 9);
        let (faces, rest) = rest.split_at(ni as usize * 2);
        let vertices = points
            .as_chunks::<9>()
            .0
            .iter()
            .map(|b| {
                let coord = |i: usize| f32::from(i16::from_le_bytes([b[i], b[i + 1]])) * 0.01;
                (V::new(coord(0), coord(2), coord(4)), [b[6], b[7], b[8]])
            })
            .collect();
        let indices = faces
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&b| u32::from(u16::from_le_bytes(b)))
            .collect();
        meshes.push(Mesh { vertices, indices });
        bytes = rest;
    }
    meshes
});

#[derive(Default)]
pub struct Geometry {
    pub vertices: Vec<[u32; 4]>,
    pub indices: Vec<u32>,
}

fn packed(v: V, [r, g, b]: Paint, surface: u8) -> [u32; 4] {
    [
        v.x.to_bits(),
        v.y.to_bits(),
        v.z.to_bits(),
        u32::from_le_bytes([r, g, b, surface]),
    ]
}

impl Geometry {
    pub fn painted(&self) -> impl Iterator<Item = (V, Paint)> + '_ {
        self.vertices.iter().map(|&[x, y, z, rgba]| {
            let [r, g, b, _] = rgba.to_le_bytes();
            (V::from_array([x, y, z].map(f32::from_bits)), [r, g, b])
        })
    }
}

pub struct Scene {
    pub geometry: Geometry,
    pub quality: Option<u8>,
    pub sky: Paint,
    pub yaw: f32,
    pub pitch: f32,
    pub rain: f32,
    pub haze: f32,
    pub eye: V,
    stage: usize,
}

fn point(stage: usize, d: f32, x: f32, h: f32) -> V {
    V::new(center(stage, d) + x, elevation(stage, d) + h, d)
}

fn chase(stage: usize, r: Rider, wide: bool) -> (V, f32, f32, f32) {
    let back = if wide { 6.5 } else { 3.65 };
    let eye = point(
        stage,
        r.d - back,
        r.x * 0.9 + if wide { 0. } else { 0.77 },
        if wide { 3.05 } else { 1.76 },
    );
    let yaw = ((center(stage, r.d + 6.) - center(stage, r.d - back)) / (back + 6.)).atan()
        - if wide { 0. } else { 0.126 };
    let pitch = grade(stage, r.d).atan() - if wide { 0.235 } else { 0.168 };
    (eye, yaw, pitch, back)
}

fn camera_space(eye: V, yaw: f32, pitch: f32) -> impl Fn(V) -> V {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    move |p| {
        let v = p - eye;
        let z = sy * v.x + cy * v.z;
        V::new(cy * v.x - sy * v.z, cp * v.y - sp * z, -sp * v.y - cp * z)
    }
}

pub fn jerseys(race: &Race, wide: bool) -> impl Iterator<Item = (usize, V)> + use<> {
    let (eye, yaw, pitch, _) = chase(race.stage, race.riders[0], wide);
    let camera = camera_space(eye, yaw, pitch);
    let player = race.riders[0].d;
    let stage = race.stage;
    race.riders
        .into_iter()
        .enumerate()
        .skip(1)
        .filter_map(move |(i, r)| {
            let gap = r.d - player;
            (r.finish == 0 && gap > 0. && gap < 128.)
                .then(|| (i, camera(point(stage, r.d, r.x, 1.05))))
        })
}

impl Scene {
    pub fn build(race: &Race, wide: bool, quality: Option<u8>, mut geometry: Geometry) -> Self {
        let stage = race.stage;
        let r = race.riders[0];
        let mut cycle = Environment::new(8640000).expect("positive day length");
        cycle.advance([3650000, 4200000, 5650000][stage] + u64::from(race.ticks));
        if stage == 1 {
            cycle.transition(Weather::Overcast, 0);
            if r.d > 880. && r.d < 1420. {
                cycle.transition(Weather::Storm, 400);
                let progress = ((r.d - 880.).min(1420. - r.d) * 5.) as i32;
                cycle.advance(u64::from(progress.unsigned_abs()));
            }
        }
        let air = cycle.sample();
        let sky = blend([206, 228, 237], [146, 164, 177], air.rain);
        let (eye, yaw, pitch, back) = chase(stage, r, wide);
        geometry.vertices.clear();
        geometry.indices.clear();
        geometry.vertices.reserve(280000);
        geometry.indices.reserve(850000);
        let mut out = Self {
            geometry,
            quality,
            eye,
            stage,
            yaw,
            pitch,
            sky,
            haze: 0.0038 + air.density * 0.035,
            rain: air.rain,
        };
        if quality.is_none() {
            out.backdrop(r.d);
            out.course(r.d, race.seed);
        }
        let leader = race.standings()[0];
        for (i, bike) in race.riders.iter().enumerate() {
            if bike.d >= r.d - back + 1.6 && bike.d < r.d + 128. && (i == 0 || bike.finish == 0) {
                let jersey = if i == 0 {
                    GOLD
                } else if i == leader && stage > 0 {
                    [255, 237, 102]
                } else {
                    TEAM[(i - 1) % TEAM.len()]
                };
                out.cyclist(bike, jersey, i);
            }
        }
        if quality.is_some() {
            out.course(r.d, race.seed);
            out.backdrop(r.d);
        }
        out
    }

    pub fn camera(&self) -> impl Fn(V) -> V + use<> {
        camera_space(self.eye, self.yaw, self.pitch)
    }

    fn fog(&self, d: f32) -> f32 {
        if self.quality.is_some() {
            return 0.;
        }
        1. - (-self.haze * (d - self.eye.z - 8.).max(0.)).exp()
    }

    fn mesh(&mut self, model: Model, fog: f32, transform: impl Fn(V, Paint) -> (V, Paint)) {
        let mesh = &MODELS[model as usize];
        let base = self.geometry.vertices.len() as u32;
        let rain = if self.quality.is_none() {
            self.rain * 0.28
        } else {
            0.
        };
        self.geometry
            .vertices
            .extend(mesh.vertices.iter().map(|&(p, col)| {
                let surface = match model {
                    Road if p.x.abs() > 3.301 => 10,
                    Road if p.z > 0.005 => 2,
                    Road => 1,
                    Dash | Line => 2,
                    Fir | Oak | Cypress | Lavender | FirDetail | OakDetail | CypressDetail
                    | LavenderDetail | Meadow | Tassels | DistantOak | DistantCypress => 3,
                    Rail | DistantRail => 5,
                    Post | Arch if col[0] > 145 && col[1] < 105 => 7,
                    Alps => 9,
                    _ => 0,
                };
                let (v, c) = transform(p, col);
                let c = if rain > 0. {
                    blend(c, [74, 87, 104], rain)
                } else {
                    c
                };
                packed(
                    v,
                    if fog > 0. { blend(c, self.sky, fog) } else { c },
                    surface,
                )
            }));
        self.geometry
            .indices
            .extend(mesh.indices.iter().map(|&i| i + base));
    }

    fn visible(&self, origin: V, radius: f32) -> bool {
        let p = self.camera()(origin);
        p.z < radius && p.x.abs() < -p.z * 0.9 + radius * 1.36
    }

    fn prop(&mut self, model: Model, origin: V, scale: f32, angle: f32) {
        let radius = match model {
            Fir | Oak | Cypress => 5.,
            House => 6.,
            Arch => 12.,
            _ => 2.5,
        };
        let center = match model {
            Fir | Oak | Cypress => origin + V::Y * (4. * scale),
            House => origin + V::Y * (3. * scale),
            _ => origin,
        };
        if !self.visible(center, radius * scale) {
            return;
        }
        let depth = origin.z - self.eye.z;
        let geometry = match model {
            Oak if depth < 32. => OakDetail,
            Oak if depth > 54. => DistantOak,
            Cypress if depth < 36. => CypressDetail,
            Cypress if depth > 54. => DistantCypress,
            Lavender if depth < 24. => LavenderDetail,
            Rock if depth < 30. => RockDetail,
            House if depth < 30. => HouseDetail,
            _ => model,
        };
        let (s, c) = angle.sin_cos();
        if model == Fir && depth < 48. {
            let extent = ((48. - depth) / 14.).clamp(0., 1.);
            self.mesh(Tassels, self.fog(origin.z), |v, col| {
                let offset = V::new(
                    (c * v.x - s * v.y) * extent,
                    v.z,
                    (s * v.x + c * v.y) * extent,
                );
                (origin + offset * scale, col)
            });
            let spread = ((48. - depth) / 9.).clamp(0., 1.);
            let sprays = &MODELS[FirDetail as usize];
            let base = self.geometry.vertices.len() as u32;
            let fog = self.fog(origin.z);
            for cluster in sprays.vertices.as_chunks::<5>().0 {
                let anchor = cluster[0].0;
                for &(p, col) in cluster {
                    let v = anchor + (p - anchor) * spread;
                    let offset = V::new(c * v.x - s * v.y, v.z, s * v.x + c * v.y);
                    let color = blend(col, [74, 87, 104], self.rain * 0.28);
                    self.geometry.vertices.push(packed(
                        origin + offset * scale,
                        blend(color, self.sky, fog),
                        3,
                    ));
                }
            }
            self.geometry
                .indices
                .extend(sprays.indices.iter().map(|&i| base + i));
        }
        self.mesh(geometry, self.fog(origin.z), |v, col| {
            let height = if model == Meadow {
                v.z * ((35. - depth) / 10.).clamp(0., 1.)
            } else {
                v.z
            };
            let offset = V::new(c * v.x - s * v.y, height, s * v.x + c * v.y);
            let tint = if matches!(model, Fir | Oak | Cypress | House) {
                blend(col, [178, 132, 61], (scale - 0.72) * 0.22)
            } else {
                col
            };
            (origin + offset * scale, tint)
        });
    }

    fn fan(&mut self, p: V, side: f32, style: f32) {
        if !self.visible(p + V::Y, 1.5) {
            return;
        }
        let distant = p.z - self.eye.z > 11.;
        let shirt = TEAM[((style * 6.) as i32).unsigned_abs() as usize % 6];
        let skin = blend([122, 72, 48], [255, 192, 137], style);
        let base = self.geometry.vertices.len() as u32;
        let scale = 0.85 + style * 0.2;
        let (s, c) = (style * 0.95 - 0.21).sin_cos();
        let fog = self.fog(p.z);
        self.geometry
            .vertices
            .extend(
                peloton::supporter(shirt, skin, style, distant).map(|(v, color)| {
                    let offset = V::new(side * (v.x * s - v.y * c), v.z, -v.x * c - v.y * s);
                    packed(p + offset * scale, blend(color, self.sky, fog), 4)
                }),
            );
        for face in peloton::supporter_faces(distant) {
            self.geometry.indices.extend(face.map(|i| base + i as u32));
        }
    }

    fn backdrop(&mut self, d: f32) {
        let stage = self.stage;
        let eye = self.eye;
        let (sn, cs) = ([0.11_f32, -0.23, 0.31][stage] + d * 0.00015).sin_cos();
        if stage == 2 {
            let base = self.geometry.vertices.len() as u32;
            let first = (d / 2.).floor() * 2. - 16.;
            for row in 0..=128 {
                for column in 0..=64 {
                    let x = column as f32 * 2. - 16.;
                    let z = first + row as f32 * 2.;
                    self.geometry
                        .vertices
                        .push(packed(V::new(x, -29., z), [38, 134, 157], 8));
                    if row != 0 && column != 0 {
                        let end = base + row * 65 + column;
                        self.geometry.indices.extend([
                            end - 66,
                            end - 65,
                            end,
                            end - 66,
                            end,
                            end - 1,
                        ]);
                    }
                }
            }
        }
        self.mesh(Alps, 0.19 + self.rain * 0.26, |p, c| {
            (
                eye + V::new(
                    p.x * cs - p.y * sn,
                    p.z * [0.86, 1.22, 0.72][stage],
                    p.y * cs + p.x * sn,
                ),
                c,
            )
        });
    }

    fn course(&mut self, d: f32, seed: u64) {
        let eye = self.eye;
        let stage = self.stage;
        let end = LENGTH[stage];
        let first = (d / 2.).floor() as i32 - 5;
        let noise = Noise2::Perlin(seed + stage as u64);
        for k in first..first + 103 {
            let z = k as f32 * 2.;
            let a = point(stage, z, 0., 0.);
            let delta = point(stage, z + 2., 0., 0.) - a;
            let at = |x, y, h| a + delta * (y * 0.5) + V::new(x, h, 0.);
            let mut rng = Random::new(seed ^ u64::from(k.cast_unsigned()).wrapping_mul(7919));
            let mut roll = || (rng.next_u64() % 1000) as f32 / 1000.;
            let fog = self.fog(z);
            self.mesh(Road, fog, |v, mut col| {
                let x = v.x.abs();
                let mut h = v.z;
                if x >= 8. {
                    let n = noise
                        .sample(f64::from(z + v.y) / 52., f64::from(v.x.signum()) * 0.43)
                        .unwrap_or_default() as f32;
                    let ridge = (z + v.y) * 0.18 + v.x * 0.25;
                    h += (x - 8.) * (n * 0.45 + if v.x < 0. { 0.16 } else { -0.09 })
                        + (x - 8.).min(12.) * (ridge.sin() * 0.093 + (ridge * 2.3).cos() * 0.034);
                    col = blend(col, [94, 117, 57], 0.2 + 0.18 * ridge.sin());
                }
                if x >= 3.8 && col[1] > col[0] {
                    col = blend(
                        col,
                        [[174, 162, 83], [57, 113, 72], [196, 167, 94]][stage],
                        0.42,
                    );
                }
                if stage == 2 && v.x > 8. {
                    h -= (v.x - 8.) * 2.7;
                }
                (at(v.x, v.y, h), col)
            });
            if k.rem_euclid(4) == 0 {
                self.mesh(Dash, fog, |v, c| (at(v.x, v.y, v.z), c));
            }
            for side in [-1., 1.] {
                let arena = (end - z).abs() < 58. || z < 30.;
                if arena {
                    let rail = if z - eye.z > 34. { DistantRail } else { Rail };
                    self.mesh(rail, fog, |v, c| (at((3.86 + v.x) * side, v.y, v.z), c));
                    if k % 3 == 0 {
                        self.mesh(Flag, fog, |v, c| (at((4.04 + v.x) * side, v.y, v.z), c));
                    }
                    self.fan(at(side * (4.39 + roll() * 0.53), 0.55, 0.), side, roll());
                    if roll() < 0.66 {
                        self.fan(at(side * 4.68, 1.54, 0.), side, roll());
                    }
                }
                let base = at(
                    side * (if arena { 7.8 } else { 6.8 } + roll() * 0.75),
                    0.,
                    0.,
                );
                if k % 6 == 0 && ((k / 6).rem_euclid(10) < 3 || stage == 2 && side < 0.) {
                    self.prop(
                        House,
                        base + V::X * (side * 1.62),
                        0.85 + roll() * 0.26,
                        -delta.x.atan2(2.),
                    );
                } else if k % 3 == 1 && roll() < 0.86 {
                    let tree = match stage {
                        1 => Fir,
                        0 if roll() < 0.48 => Oak,
                        2 if roll() < 0.65 => Oak,
                        _ => Cypress,
                    };
                    self.prop(
                        tree,
                        base,
                        0.74 + roll() * 0.57,
                        roll() * std::f32::consts::TAU,
                    );
                }
                if !arena {
                    if z - eye.z < 35. {
                        let phase = (z * 13.73 + side * 2.4).sin();
                        self.prop(
                            Meadow,
                            at(side * (5.2 + phase * 0.67), 1., 0.),
                            0.91 + 0.24 * phase,
                            phase * 3.,
                        );
                    }
                    if k % 5 == 0 {
                        self.prop(Post, at(side * 3.65, 0., 0.), 1., 0.);
                    }
                    if z - d < 64. && roll() < 0.8 {
                        let plant = if stage == 1 || roll() < 0.18 {
                            Rock
                        } else {
                            Lavender
                        };
                        self.prop(
                            plant,
                            at(side * (4.76 + roll()), 0., 0.),
                            0.56 + roll() * 0.42,
                            roll() * 3.,
                        );
                    }
                }
            }
        }
        if end - d < 190. {
            self.prop(Arch, point(stage, end, 0., 0.), 1., 0.);
            self.mesh(Line, self.fog(end), |v, c| {
                (point(stage, end + v.y, v.x, v.z), c)
            });
        }
    }

    fn cyclist(&mut self, r: &Rider, jersey: Paint, index: usize) {
        let origin = point(self.stage, r.d, r.x, 0.003);
        let grade = grade(self.stage, r.d);
        let lean = (bend(self.stage, r.d) * r.speed * r.speed / 9.81).clamp(-0.3, 0.3);
        let yaw = (center(self.stage, r.d + 0.5) - center(self.stage, r.d - 0.5)).atan();
        let (s, c) = yaw.sin_cos();
        let pos = |x: f32, y: f32, z: f32| {
            let x = x + lean * y;
            let forward = z * c - x * s;
            origin + V::new(x * c + z * s, y + grade * forward, forward)
        };
        let skin = if index % 3 == 1 {
            [157, 91, 63]
        } else {
            [223, 151, 108]
        };
        let base = self.geometry.vertices.len() as u32;
        let detailed = index == 0 || r.d - self.eye.z < 6.;
        let vertices = if detailed {
            peloton::pose(r, jersey, skin, index + 1)
        } else {
            peloton::group_pose(r, jersey, skin, index + 1)
        };
        let fog = self.fog(r.d);
        self.geometry
            .vertices
            .extend(vertices.iter().enumerate().map(|(i, &(p, color))| {
                let surface = peloton::surface(detailed, i, p.z);
                let paint = if self.quality.is_some() {
                    color
                } else {
                    let shade = blend(color, [87, 102, 120], self.rain * 0.29);
                    blend(shade, self.sky, fog)
                };
                packed(pos(p.x, p.z, p.y), paint, surface)
            }));
        if detailed {
            self.geometry
                .indices
                .extend(peloton::triangles().flatten().map(|i| base + i as u32));
        } else {
            self.geometry.indices.extend(
                peloton::group_triangles()
                    .flatten()
                    .map(|i| base + i as u32),
            );
        }
        if self.quality.unwrap_or(0) == 0 && r.d - self.eye.z < 22. {
            let shadow_base = self.geometry.vertices.len() as u32;
            let vertices = if detailed {
                peloton::group_pose(r, jersey, skin, index + 1)
            } else {
                vertices
            };
            let shadow = blend([43, 51, 60], [64, 75, 84], self.rain);
            self.geometry
                .vertices
                .extend(vertices.into_iter().map(|(p, _)| {
                    packed(
                        pos(p.x + (0.68 + lean) * p.z, 0., p.y + 0.32 * p.z) + V::Y * 0.002,
                        shadow,
                        0,
                    )
                }));
            self.geometry.indices.extend(
                peloton::group_triangles()
                    .flatten()
                    .map(|i| shadow_base + i as u32),
            );
        }
    }
}
