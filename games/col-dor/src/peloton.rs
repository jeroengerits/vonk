use super::{race::Rider, world::Paint};
use vonk_core::math::Vector3 as V;

const DATA: &[u8] = include_bytes!("../art/peloton.mesh");
const GROUP: &[u8] = include_bytes!("../art/group.mesh");
const FAN: &[u8] = include_bytes!("../art/supporter.mesh");
fn crowd(distant: bool) -> &'static [u8] {
    if distant {
        include_bytes!("../art/crowd.mesh")
    } else {
        FAN
    }
}
fn end(data: &[u8]) -> usize {
    4 + 10 * u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize
}

pub fn triangles() -> impl Iterator<Item = [usize; 3]> {
    faces(DATA)
}
pub fn group_triangles() -> impl Iterator<Item = [usize; 3]> {
    faces(GROUP)
}
pub fn supporter_faces(distant: bool) -> impl Iterator<Item = [usize; 3]> {
    faces(crowd(distant))
}
fn faces(data: &[u8]) -> impl Iterator<Item = [usize; 3]> {
    data[end(data)..].as_chunks::<6>().0.iter().map(|bytes| {
        std::array::from_fn(|i| usize::from(u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]])))
    })
}

#[derive(Clone, Copy)]
struct Bone {
    origin: V,
    u: V,
    v: V,
    w: V,
}

impl Bone {
    fn at(origin: V) -> Self {
        Self {
            origin,
            u: V::X,
            v: V::Y,
            w: V::Z,
        }
    }
    fn link(a: V, b: V) -> Self {
        let w = b - a;
        let axis = w.normalize_or_zero();
        let guide = if axis.x.abs() > 0.92 { V::Y } else { V::X };
        let u = (guide - axis * axis.dot(guide)).normalize_or_zero();
        Self {
            origin: a,
            u,
            v: axis.cross(u),
            w,
        }
    }
    fn apply(self, p: V) -> V {
        self.origin + self.u * p.x + self.v * p.y + self.w * p.z
    }
}

fn rig(r: &Rider) -> [Bone; 16] {
    let mut bones = [Bone::at(V::ZERO); 16];
    let (sn, cs) = (-r.d / 0.34).sin_cos();
    for (i, y) in [-0.5, 0.54].into_iter().enumerate() {
        let hub = V::new(0., y, 0.34);
        let wheel = &mut bones[i + 1];
        wheel.v = V::new(0., cs, sn);
        wheel.w = V::new(0., -sn, cs);
        wheel.origin = hub - wheel.apply(hub);
    }
    let (sin, cos) = r.phase.sin_cos();
    let attack = r.watts > 400.;
    let lift = if attack { 0.077 } else { 0. };
    let rock = sin * if attack { 0.046 } else { 0.012 };
    bones[3].origin = V::new(rock, lift * 0.52, lift * 3.1);
    bones[3].w.z = 1. - lift * 2.1;
    let bb = V::new(0., -0.085, 0.285);
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let n = 4 + i * 6;
        let hip = bones[3].apply(V::new(0.096 * side, -0.202, 1.014));
        let pedal = bb + V::new(0.127 * side, 0.172 * side * sin, 0.172 * side * cos);
        let ankle = pedal + V::Z * 0.051;
        let leg = ankle - hip;
        let forward = V::new(0., -leg.z, leg.y).normalize_or_zero();
        let knee = (hip + ankle) * 0.5
            + forward
                * (0.46_f32.powi(2) - leg.length_squared() * 0.25)
                    .max(0.)
                    .sqrt()
            + V::X * (side * 0.023);
        bones[n] = Bone::link(hip, knee);
        bones[n + 1] = Bone::link(knee, ankle);
        bones[n + 2] = Bone::at(ankle);
        bones[n + 3] = Bone::link(bb + V::X * (0.08 * side), pedal);
        let shoulder = bones[3].apply(V::new(0.166 * side, 0.127, 1.316));
        let elbow = V::new(0.256 * side + rock * 0.5, 0.212, 1.062 - lift * 0.6);
        bones[n + 4] = Bone::link(shoulder, elbow);
        bones[n + 5] = Bone::link(elbow, V::new(0.202 * side, 0.539, 0.887));
    }
    bones
}

pub fn surface(detailed: bool, index: usize, height: f32) -> u8 {
    let data = if detailed { DATA } else { GROUP };
    match data[4 + index * 10 + 7] {
        5 | 7 => 5,
        0 if height > 1.36 => 6,
        9 => 7,
        0 | 2 | 3 | 4 => 4,
        _ => 0,
    }
}

pub fn pose(r: &Rider, jersey: Paint, skin: Paint, number: usize) -> Vec<(V, Paint)> {
    pose_mesh(DATA, r, jersey, skin, number)
}
pub fn group_pose(r: &Rider, jersey: Paint, skin: Paint, number: usize) -> Vec<(V, Paint)> {
    pose_mesh(GROUP, r, jersey, skin, number)
}
fn pose_mesh(data: &[u8], r: &Rider, jersey: Paint, skin: Paint, number: usize) -> Vec<(V, Paint)> {
    let mut bones = rig(r).to_vec();
    bones.push(Bone::at(V::ZERO));
    let masks = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111];
    for digit in [number / 10, number % 10] {
        for segment in 0..7 {
            bones.push(if masks[digit] & (1 << segment) != 0 {
                bones[3]
            } else {
                Bone {
                    origin: bones[3].origin,
                    u: V::ZERO,
                    v: V::ZERO,
                    w: V::ZERO,
                }
            });
        }
    }
    decode(data, jersey, skin, |id, p| bones[id].apply(p)).collect()
}

pub fn supporter(
    shirt: Paint,
    skin: Paint,
    style: f32,
    distant: bool,
) -> impl Iterator<Item = (V, Paint)> {
    let arms = [(style * 5.).fract(), (style * 7.).fract()].map(|t| (t * 2.15 - 0.18).sin_cos());
    decode(crowd(distant), shirt, skin, move |part, p| match part {
        31 | 32 => {
            let (s, c) = arms[part - 31];
            let y = p.y - 0.01;
            let z = p.z - 1.344;
            V::new(p.x, 0.01 + y * c + z * s, 1.344 + z * c - y * s)
        }
        33 if (style * 4.).fract() < 0.45 => V::ZERO,
        34 if (style * 4.).fract() >= 0.3 => V::ZERO,
        _ => p,
    })
}

fn decode(
    data: &[u8],
    jersey: Paint,
    skin: Paint,
    transform: impl Fn(usize, V) -> V,
) -> impl Iterator<Item = (V, Paint)> {
    let palette = [
        jersey,
        skin,
        [34, 43, 54],
        [247, 246, 237],
        [22, 33, 56],
        [158, 168, 176],
        [22, 25, 31],
        [22, 148, 174],
        [85, 53, 45],
        [238, 75, 41],
    ];
    data[4..end(data)]
        .as_chunks::<10>()
        .0
        .iter()
        .map(move |bytes| {
            let coord = |i: usize| f32::from(i16::from_le_bytes([bytes[i], bytes[i + 1]])) * 0.0001;
            let p = transform(usize::from(bytes[6]), V::new(coord(0), coord(2), coord(4)));
            let paint = palette[usize::from(bytes[7])].map(|c| {
                let lit = u16::from(c) * u16::from(bytes[8]) / 200 + u16::from(bytes[9]);
                lit.min(255) as u8
            });
            (p, paint)
        })
}
