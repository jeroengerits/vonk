//! Explore Vonk scenes interactively or capture reproducible frames with `--capture PATH`.

mod labs;
mod stage;
use std::{io::Write, path::PathBuf};
use vonk_core::{
    math::{Matrix4, Point3, Projection3, Radians, Vector3},
    render::{Canvas3, Color, Vertex3},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const W: u32 = 800;
const H: u32 = 500;
const PALETTE: [[f32; 3]; 6] = [
    [0.035, 0.38, 0.43],
    [0.94, 0.38, 0.08],
    [0.72, 0.82, 0.86],
    [0.11, 0.12, 0.14],
    [0.09, 0.39, 0.16],
    [1., 0.82, 0.44],
];

#[derive(Clone, Copy, Debug)]
enum Scene {
    Spire,
    Ring,
    Material,
    Motion,
    Waterfront,
    Drive,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Environment {
    Off,
    Probe,
    Glass,
}

#[derive(Clone, Copy, Debug, Default)]
enum Path {
    #[default]
    Still,
    Arc,
    Dolly,
}

#[derive(Clone, Copy, Debug, Default)]
struct Shot {
    path: Path,
    ev: i8,
    aa: bool,
    focus: u8,
}

const NEAR: f32 = 0.1;
const FAR: f32 = 50.;

#[derive(Clone, Copy, Debug)]
struct View {
    drive: labs::Drive,
    shot: Option<Shot>,
    environment: Environment,
    scene: Scene,
    seed: u64,
    tick: u64,
    yaw: i32,
    free: bool,
    offset: Vector3,
    reduced: bool,
    moving_light: bool,
    profile: bool,
    rough: bool,
    coat: bool,
    shadows: bool,
}

#[cfg(any(feature = "desktop", test))]
#[derive(Clone, Copy)]
enum Action {
    Orbit(i32),
    Travel(f32),
    Camera,
    Quality,
    Light,
    Roughness,
    Coat,
    Shadows,
    Environment,
    Path,
    Exposure(i8),
    Focus(u8),
    Aa,
    Step,
    Switch,
    Reset,
}

struct Options {
    view: View,
    capture: Option<PathBuf>,
    software: bool,
    smoke: bool,
    audio_smoke: bool,
    lab: Option<PathBuf>,
    prop: Option<PathBuf>,
    cook: Option<PathBuf>,
}

fn options(args: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Options> {
    let mut opt = Options {
        view: View {
            scene: Scene::Spire,
            drive: labs::Drive::default(),
            shot: None,
            seed: 7,
            tick: 0,
            yaw: 25,
            free: false,
            offset: Vector3::ZERO,
            reduced: false,
            moving_light: true,
            profile: false,
            rough: false,
            coat: false,
            environment: Environment::Off,
            shadows: true,
        },
        capture: None,
        software: false,
        smoke: false,
        audio_smoke: false,
        lab: None,
        prop: None,
        cook: None,
    };
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        let flag = flag.as_ref();
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--scene" => {
                opt.view.scene = match value()?.as_ref() {
                    "spire" => Scene::Spire,
                    "ring" => Scene::Ring,
                    "material" => Scene::Material,
                    "motion" => Scene::Motion,
                    "waterfront" => Scene::Waterfront,
                    "drive" => Scene::Drive,
                    _ => {
                        return Err(
                            "expected --scene spire, ring, material, motion, waterfront or drive"
                                .into(),
                        );
                    }
                }
            }
            "--seed" => opt.view.seed = value()?.as_ref().parse()?,
            "--tick" => opt.view.tick = value()?.as_ref().parse()?,
            "--yaw" => opt.view.yaw = value()?.as_ref().parse::<i32>()?.rem_euclid(360),
            "--capture" => opt.capture = Some(value()?.as_ref().into()),
            "--software" => opt.software = true,
            "--profile" => opt.view.profile = true,
            "--shot" => {
                opt.view.shot.get_or_insert_default().path = match value()?.as_ref() {
                    "still" => Path::Still,
                    "arc" => Path::Arc,
                    "dolly" => Path::Dolly,
                    _ => return Err("expected --shot still, arc or dolly".into()),
                }
            }
            "--exposure" => {
                let ev = value()?.as_ref().parse()?;
                if !(-3..=3).contains(&ev) {
                    return Err("expected exposure in whole stops from -3 to 3".into());
                }
                opt.view.shot.get_or_insert_default().ev = ev;
            }
            "--aa" => {
                opt.view.shot.get_or_insert_default().aa = match value()?.as_ref() {
                    "off" => false,
                    "edge" => true,
                    _ => return Err("expected --aa off or edge".into()),
                }
            }
            "--focus" => {
                let focus = value()?.as_ref().parse()?;
                if focus > 12 {
                    return Err("expected focus from 1 to 12, or 0 to disable".into());
                }
                opt.view.shot.get_or_insert_default().focus = focus;
            }
            "--rough" => opt.view.rough = true,
            "--coat" => opt.view.coat = true,
            "--probe" => opt.view.environment = Environment::Probe,
            "--glass" => opt.view.environment = Environment::Glass,
            "--no-shadows" => opt.view.shadows = false,
            "--quality" => {
                opt.view.reduced = match value()?.as_ref() {
                    "low" => true,
                    "high" => false,
                    _ => return Err("expected --quality low or high".into()),
                }
            }
            "--smoke" => opt.smoke = true,
            "--audio-smoke" => {
                opt.smoke = true;
                opt.audio_smoke = true;
            }
            "--labs" => opt.lab = Some(value()?.as_ref().into()),
            "--prop" => opt.prop = Some(value()?.as_ref().into()),
            "--cook" => opt.cook = Some(value()?.as_ref().into()),
            _ => return Err(format!("unknown option: {flag}").into()),
        }
    }
    if matches!(opt.view.scene, Scene::Drive) {
        let tick = opt.view.tick;
        if tick > 3600 {
            return Err("drive launch supports ticks 0..3600".into());
        }
        opt.view.tick = 0;
        opt.view.advance(tick);
    }
    Ok(opt)
}

impl View {
    fn advance(&mut self, ticks: u64) {
        if matches!(self.scene, Scene::Drive) {
            for step in 0..ticks {
                self.drive.step(self.tick.wrapping_add(step));
            }
        }
        self.tick = self.tick.wrapping_add(ticks);
    }

    #[cfg(any(feature = "desktop", test))]
    fn apply(&mut self, action: Action, launch: Self) {
        match action {
            Action::Orbit(delta) => {
                let old = self.eye();
                self.yaw = (self.yaw + delta).rem_euclid(360);
                if self.free {
                    self.offset += old - self.eye();
                }
            }
            Action::Travel(distance) => {
                self.free = true;
                self.offset += self.direction() * distance;
            }
            Action::Camera => {
                self.free = self.shot.take().is_none() && !self.free;
                self.offset = Vector3::ZERO;
            }
            Action::Path => {
                self.free = false;
                self.offset = Vector3::ZERO;
                let shot = self.shot.get_or_insert_default();
                shot.path = match shot.path {
                    Path::Still => Path::Arc,
                    Path::Arc => Path::Dolly,
                    Path::Dolly => Path::Still,
                };
            }
            Action::Exposure(step) => {
                let shot = self.shot.get_or_insert_default();
                shot.ev = (shot.ev + step).clamp(-3, 3);
            }
            Action::Focus(step) => {
                let shot = self.shot.get_or_insert_default();
                shot.focus = (shot.focus + step) % 13;
            }
            Action::Aa => {
                let shot = self.shot.get_or_insert_default();
                shot.aa = !shot.aa;
            }
            Action::Quality => self.reduced = !self.reduced,
            Action::Light => self.moving_light = !self.moving_light,
            Action::Roughness => self.rough = !self.rough,
            Action::Coat => self.coat = !self.coat,
            Action::Environment => {
                self.environment = match self.environment {
                    Environment::Off => Environment::Probe,
                    Environment::Probe => Environment::Glass,
                    Environment::Glass => Environment::Off,
                }
            }
            Action::Shadows => self.shadows = !self.shadows,
            Action::Step => self.advance(1),
            Action::Switch => {
                self.scene = match self.scene {
                    Scene::Spire => Scene::Ring,
                    Scene::Ring => Scene::Material,
                    Scene::Material => Scene::Motion,
                    Scene::Motion => Scene::Waterfront,
                    Scene::Waterfront => {
                        self.drive = labs::Drive::default();
                        self.tick = 0;
                        self.shot = None;
                        self.offset = Vector3::ZERO;
                        self.free = false;
                        Scene::Drive
                    }
                    Scene::Drive => Scene::Spire,
                }
            }
            Action::Reset => *self = launch,
        }
    }

    fn framing(self) -> (f32, f32) {
        let yaw = (self.yaw as f32).to_radians();
        let phase = (self.tick % 480) as f32 * (std::f32::consts::TAU / 480.);
        match self.shot.unwrap_or_default().path {
            Path::Still => (yaw, 7.),
            Path::Arc => (yaw + 0.65 * phase.sin(), 7.),
            Path::Dolly => (yaw, 7. + 1.25 * phase.sin()),
        }
    }

    fn direction(self) -> Vector3 {
        (Matrix4::from_rotation_y(-self.framing().0) * Matrix4::from_rotation_x(-0.32))
            .transform_vector3(Vector3::Z)
    }

    fn eye(self) -> Vector3 {
        self.direction() * self.framing().1 + self.offset
    }

    fn camera(self) -> Result<(Matrix4, Vector3)> {
        let (yaw, distance) = self.framing();
        let rotation = Matrix4::from_rotation_x(0.32) * Matrix4::from_rotation_y(yaw);
        let projection =
            Projection3::perspective(Radians::from_degrees(44.), W as f32 / H as f32, NEAR, FAR)
                .ok_or("invalid showcase projection")?;
        Ok((
            projection.to_matrix4()
                * Matrix4::from_translation(Vector3::new(0., 0., -distance))
                * rotation
                * Matrix4::from_translation(-self.offset),
            self.eye(),
        ))
    }

    fn light(self) -> Vector3 {
        let tick = if self.moving_light { self.tick } else { 0 };
        let angle = ((tick % 360 + self.seed % 360) as f32).to_radians();
        Vector3::new(angle.sin() * 0.8, 0.6, angle.cos() * 0.8)
    }

    fn pieces(self) -> impl Iterator<Item = (usize, Matrix4, Vector3)> {
        let lab = matches!(self.scene, Scene::Material);
        (0..if lab { 4 } else { 24 }).map(move |i| {
            let t = i as f32 / 24.;
            let phase = ((self.seed % 360) as f32).to_radians();
            let (position, rotation, scale) = match self.scene {
                Scene::Motion | Scene::Waterfront | Scene::Drive => unreachable!(),
                Scene::Material if i == 3 => (
                    Vector3::new(0., -1.08, 0.),
                    Matrix4::IDENTITY,
                    Vector3::new(3.6, 0.08, 2.5),
                ),
                Scene::Material => (
                    Vector3::new((i as f32 - 1.) * 1.65, 0., 0.),
                    Matrix4::from_rotation_y((i as f32 - 1.) * 0.45),
                    Vector3::new(0.58, 1., 0.58),
                ),
                Scene::Spire => (
                    Vector3::new(0., (i as f32 - 11.5) * 0.18, 0.),
                    Matrix4::from_rotation_y(t * 3.8 + phase),
                    Vector3::new(1.45 - t * 0.65, 0.074, 0.68),
                ),
                Scene::Ring => {
                    let a = t * std::f32::consts::TAU;
                    (
                        Vector3::new(1.65 * a.cos(), 1.65 * a.sin(), 0.),
                        Matrix4::from_rotation_z(a) * Matrix4::from_rotation_y(a + phase),
                        Vector3::new(0.62, 0.117, 0.32),
                    )
                }
            };
            let color = if lab {
                i % 3
            } else {
                match i % 8 {
                    0 | 1 => 1,
                    2 => 2,
                    _ => 0,
                }
            };
            (color, Matrix4::from_translation(position) * rotation, scale)
        })
    }
}

fn faces() -> impl Iterator<Item = (Vector3, [[f32; 3]; 4])> {
    (0..3).flat_map(|axis| {
        [-1., 1.].map(move |side| {
            let mut normal = [0.; 3];
            normal[axis] = side;
            let corners = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[a, b]| {
                let mut point = normal;
                point[(axis + 1) % 3] = a * side;
                point[(axis + 2) % 3] = b;
                point
            });
            (Vector3::from_array(normal), corners)
        })
    })
}

#[expect(
    clippy::cast_sign_loss,
    reason = "linear intensity is clamped before encoding"
)]
fn srgb(linear: f32) -> u8 {
    let c = linear.clamp(0., 1.);
    let encoded = if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1. / 2.4) - 0.055
    };
    (encoded * 255.).round() as u8
}

fn software_frame(canvas: &mut Canvas3, view: View, stage: &mut stage::Stage) -> Result<Vec<u8>> {
    let (camera, _) = view.camera()?;
    let pieces = stage.build(view)?;
    let [r, g, b] = stage.sky.map_or([10, 17, 28], |sky| sky.map(srgb));
    canvas.clear(Color::rgb(r, g, b));
    for (index, pose, scale) in pieces {
        let transform = camera * pose * Matrix4::from_scale(scale);
        for (normal, corners) in faces() {
            let brightness = 0.16 + 0.84 * pose.transform_vector3(normal).dot(view.light()).max(0.);
            let [r, g, b] = PALETTE[index].map(|c| srgb(c * brightness));
            for triangle in [[0, 1, 2], [0, 2, 3]] {
                canvas.triangle(
                    transform,
                    triangle.map(|i| Vertex3 {
                        position: Point3::from_array(corners[i]),
                        uv: [0.; 2],
                    }),
                    Color::rgb(r, g, b),
                    None,
                );
            }
        }
    }
    Ok(canvas.canvas().pixels().to_vec())
}

#[cfg(feature = "accelerated")]
fn cook_prop(scale: f32) -> Result<Vec<u8>> {
    use vonk_core::render::{GpuVertex, IndexedMesh, LitVertex, PbrMaterial, Surface, Texture};
    if !scale.is_finite() || scale <= 0. {
        return Err("invalid prop scale".into());
    }
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for (normal, corners) in faces() {
        let start = vertices.len() as u32;
        let origin = Vector3::from_array(corners[0]);
        let tangent = (Vector3::from_array(corners[1]) - origin) * 0.5;
        let bitangent = normal.cross(tangent);
        vertices.extend(corners.map(|position| {
            let delta = Vector3::from_array(position) - origin;
            LitVertex {
                vertex: GpuVertex {
                    position: position.map(|x| x * scale),
                    color: [1.; 3],
                },
                normal: normal.to_array(),
                uv: [delta.dot(tangent) * 0.5, delta.dot(bitangent) * 0.5],
            }
        }));
        indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
    }
    let mut material = PbrMaterial::default();
    material.base.texture = Texture::new(2, 1, vec![255, 255, 255, 255, 222, 232, 240, 255]);
    material.metallic_roughness = Texture::new(2, 1, vec![0, 255, 255, 255, 0, 180, 210, 255]);
    material.normal = Texture::new(2, 1, vec![132, 128, 255, 255, 124, 128, 255, 255]);
    material.metallic = 0.45;
    material.roughness = 0.32;
    Ok(Surface {
        mesh: IndexedMesh::lit(vertices, indices)?,
        material,
    }
    .cook()?)
}

#[cfg(feature = "accelerated")]
fn load_prop(
    candidate: Option<Vec<u8>>,
) -> Result<vonk_core::render::Surface<vonk_core::render::PbrMaterial>> {
    use vonk_core::{
        asset::{Catalog, Handle, LoadError},
        render::Surface,
    };
    let mut catalog = Catalog::new(1 << 20);
    let key = Handle::new("brushed-panel");
    catalog.install(&key, cook_prop(1.)?, |bytes, _| {
        Surface::from_cooked(bytes).map_err(|e| LoadError::Invalid(e.to_string()))
    })?;
    if let Some(bytes) = candidate
        && let Err(e) = catalog.reload(&key, bytes)
    {
        eprintln!("Prop rejected, retaining original: {e}");
    }
    let bytes = catalog.get(&key).ok_or("missing panel")?.cook()?;
    Ok(Surface::from_cooked(&bytes)?)
}

#[cfg(feature = "accelerated")]
fn accelerated(
    path: Option<&std::path::Path>,
) -> Result<impl FnMut(View) -> Result<Vec<u8>> + use<>> {
    use std::io::Read;
    use vonk_core::render::{Gpu3, GpuBatch, Lighting, PbrView};
    let gpu = Gpu3::new(W, H)?;
    let candidate = path.and_then(|path| {
        let mut bytes = vec![];
        match std::fs::File::open(path).and_then(|f| f.take((1 << 20) + 1).read_to_end(&mut bytes))
        {
            Ok(_) => Some(bytes),
            Err(e) => {
                eprintln!("Cannot read prop, retaining original: {e}");
                None
            }
        }
    });
    let prop = load_prop(candidate)?;
    let mesh = gpu.upload_mesh(&prop.mesh)?;
    let mut material = prop.material;
    let mut materials = Vec::new();
    let mut finishes = Vec::new();
    for (i, factor) in PALETTE.into_iter().enumerate() {
        if i == 5 {
            material.emissive = [1., 0.8, 0.35];
        }
        material.base.factor = factor;
        materials.push(gpu.upload_material(&material)?);
        let original = material.roughness;
        for roughness in [0.23, 0.84] {
            material.roughness = roughness;
            finishes.push(gpu.upload_material(&material)?);
        }
        material.roughness = original;
    }
    println!("GPU PBR: {}", gpu.adapter_name());
    let mut groups = std::array::from_fn::<_, 6, _>(|_| Vec::new());
    let mut stage = stage::Stage::default();
    let mut mechanic = None;
    let mut warned_profile = false;
    let display = std::array::from_fn::<_, 256, _>(|i| srgb(i as f32 / 255.));
    Ok(move |view: View| {
        let lab = matches!(view.scene, Scene::Material);
        let route = matches!(view.scene, Scene::Drive);
        let pieces = stage.build(view)?;
        let wet = stage.coast.as_ref().map_or(0., |c| c.wetness);
        for (index, finish) in finishes.iter_mut().enumerate() {
            finish.clear_coat = view.coat || route && wet > 0.2;
            finish.probe = (view.environment != Environment::Off || route).then_some(
                vonk_core::render::LightProbe {
                    sky: [0.28, 0.48, 0.78],
                    ground: [0.14, 0.075, 0.035],
                    center: if route {
                        [3., 0.25, view.drive.lane]
                    } else {
                        [1.65, -1.05, -5.]
                    },
                    radius: 0.78,
                    radiance: [1.6, 0.9, 0.38],
                    transmission: if lab && index / 2 == 1 && view.environment == Environment::Glass
                    {
                        0.92
                    } else {
                        0.
                    },
                },
            );
        }
        groups.iter_mut().for_each(Vec::clear);
        for (index, pose, mut scale) in pieces {
            if lab && index == 1 && view.environment != Environment::Off {
                scale.z = 0.055;
            }
            groups[index].push(pose * Matrix4::from_scale(scale));
        }
        let mut batches: Vec<_> = (0..groups.len())
            .filter(|&i| !groups[i].is_empty())
            .map(|i| GpuBatch {
                mesh: &mesh,
                material: if route && (i == 3 || i == 0) {
                    &finishes[2 * i + usize::from(wet < 0.25)]
                } else if lab {
                    &finishes[2 * i + usize::from(view.rough)]
                } else {
                    &materials[i]
                },
                transforms: &groups[i],
            })
            .collect();
        let rig_transform = [Matrix4::from_translation(Vector3::new(-1.75, -1.08, 0.))];
        if matches!(view.scene, Scene::Motion) {
            if mechanic.is_none() {
                let rig = vonk_core::render::Skin::from_cooked(include_bytes!("../mechanic.vskn"))?;
                let skin = gpu.upload_skin(&rig)?;
                let paint = gpu.upload_material(&rig.surface.material)?;
                mechanic = Some((rig, skin, paint));
            }
            if let Some((rig, skin, paint)) = &mut mechanic {
                let pose = stage::mechanic_pose(rig, view.tick)?;
                batches.push(GpuBatch {
                    mesh: gpu.skin_mesh(skin, &pose)?,
                    material: paint,
                    transforms: &rig_transform,
                });
            }
        }
        let (transform, eye) = view.camera()?;
        let camera = PbrView {
            transform,
            eye: eye.to_array(),
            light: Lighting {
                ambient: stage
                    .sky
                    .map_or([0.22, 0.25, 0.32], |sky| sky.map(|c| 0.19 + c * 0.5)),
                directional: [3., 2.8, 2.6],
                to_light: view.light().to_array(),
            },
            shadow: if lab && view.shadows {
                let sun = view.light();
                let rotate = Matrix4::from_rotation_x(sun.y.asin())
                    * Matrix4::from_rotation_y(-sun.x.atan2(sun.z));
                Some(vonk_core::render::DirectionalShadow {
                    projection: Projection3::orthographic(-4., 4., -4., 4., 0.1, 16.)
                        .ok_or("invalid light projection")?
                        .to_matrix4()
                        * Matrix4::from_translation(Vector3::new(0., 0., -8.))
                        * rotate,
                    bias: 0.0015,
                })
            } else {
                None
            },
        };
        let rgba = if let Some(shot) = view.shot {
            use vonk_core::render::{Fog, Hdr, Lens};
            if view.profile && !warned_profile {
                eprintln!("GPU timestamps unavailable for HDR shots");
                warned_profile = true;
            }
            let focus_depth =
                (shot.focus > 0).then(|| FAR / (FAR - NEAR) * (1. - NEAR / f32::from(shot.focus)));
            gpu.render_lens(
                &batches,
                camera,
                Hdr {
                    exposure: 2_f32.powi(i32::from(shot.ev)),
                    bloom: 0.,
                    occlusion: 0.,
                },
                Fog::default(),
                Lens {
                    edge_aa: shot.aa,
                    focus_depth,
                },
            )?
        } else if let Some(coast) = &stage.coast {
            if view.profile && !warned_profile {
                eprintln!("GPU timestamps unavailable for weather particles");
                warned_profile = true;
            }
            gpu.render_world_particles(
                &batches,
                camera,
                &stage::weather(view, coast),
                view.tick % 3600,
            )?
        } else if view.profile {
            let mut profile = vonk_core::debug::Profile::new(2);
            let (rgba, duration) = profile.scope("render and readback", |_| {
                gpu.render_profiled(&batches, camera)
            })?;
            if let Some(duration) = duration {
                profile.gpu("color pass", duration);
            } else {
                eprintln!("GPU color pass timing unavailable on this adapter");
            }
            println!("{}", profile.trace_json());
            rgba
        } else {
            gpu.render_scene(&batches, camera)?
        };
        let mut rgb = Vec::with_capacity((W * H * 3) as usize);
        for &[r, g, b, _] in rgba.as_chunks::<4>().0 {
            let pixel = [r, g, b];
            rgb.extend(if view.shot.is_some() {
                pixel
            } else {
                pixel.map(|c| display[usize::from(c)])
            });
        }
        if let Some(sky) = stage.sky {
            let color = sky.map(|linear| {
                let Some(shot) = view.shot else {
                    return srgb(linear);
                };
                let exposed = linear * 2_f32.powi(i32::from(shot.ev));
                srgb(exposed / (1. + exposed))
            });
            for pixel in rgb.as_chunks_mut::<3>().0 {
                if *pixel == [0; 3] {
                    *pixel = color;
                }
            }
        }
        Ok(rgb)
    })
}

type Frame = (Vec<u8>, &'static str);

fn renderer(force_software: bool, prop: Option<PathBuf>) -> impl FnMut(View) -> Result<Frame> {
    if prop.is_some() {
        println!("Custom props require high GPU quality; software uses built-in geometry");
    }
    #[cfg(feature = "accelerated")]
    let mut gpu = None;
    #[cfg(feature = "accelerated")]
    let mut available = !force_software;
    #[cfg(not(feature = "accelerated"))]
    if !force_software {
        println!("GPU support disabled at build time");
    }
    let mut canvas = None;
    let mut stage = stage::Stage::default();
    move |view: View| {
        #[cfg(feature = "accelerated")]
        if !view.reduced && available && gpu.is_none() {
            match accelerated(prop.as_deref()) {
                Ok(draw) => gpu = Some(draw),
                Err(e) => {
                    eprintln!("GPU unavailable: {e}");
                    available = false;
                }
            }
        }
        #[cfg(feature = "accelerated")]
        if !view.reduced
            && let Some(draw) = &mut gpu
        {
            match draw(view) {
                Ok(frame) => return Ok((frame, "HIGH PBR")),
                Err(e) => {
                    eprintln!("GPU frame failed: {e}");
                    gpu = None;
                    available = false;
                }
            }
        }
        let target = match &mut canvas {
            Some(target) => target,
            None => {
                println!("Software: diffuse lighting, no PBR, HDR lens effects or GPU timings");
                canvas.insert(Canvas3::new(W, H)?)
            }
        };
        Ok((
            software_frame(target, view, &mut stage)?,
            if view.reduced {
                "LOW CPU"
            } else {
                "CPU FALLBACK"
            },
        ))
    }
}

fn capture(path: &std::path::Path, pixels: &[u8]) -> Result<()> {
    let mut file = std::fs::File::create(path)?;
    write!(file, "P6\n{W} {H}\n255\n")?;
    file.write_all(pixels)?;
    println!("Saved {}", path.display());
    Ok(())
}

#[cfg(feature = "desktop")]
struct Playback {
    focused: bool,
    playing: bool,
    remainder: u128,
}

#[cfg(feature = "desktop")]
impl Playback {
    fn advance(&mut self, view: &mut View, elapsed: std::time::Duration) -> bool {
        if !self.focused || !self.playing {
            return false;
        }
        self.remainder += elapsed.as_nanos() * 60;
        let ticks = self.remainder / 1_000_000_000;
        self.remainder %= 1_000_000_000;
        view.advance(ticks as u64);
        ticks > 0
    }
}

#[cfg(feature = "desktop")]
fn overlay(frame: &mut Frame, view: View, playing: bool) -> Result<()> {
    use vonk_core::{
        render::Canvas,
        text::{FONT, Font},
    };
    let font = Font::decode(FONT)?;
    let mut strip = Canvas::new(W, 24)?;
    strip.clear(Color::rgb(10, 23, 35));
    let mut status = format!(
        "{:?}  {}  {}  {}  {}  T{}",
        view.scene,
        frame.1,
        if view.shot.is_some() {
            "SHOT"
        } else if view.free {
            "FREE"
        } else {
            "ORBIT"
        },
        if view.moving_light { "SUN" } else { "FIXED" },
        if playing { "PLAY" } else { "PAUSE" },
        view.tick
    )
    .to_ascii_uppercase();
    if let Some(shot) = view.shot {
        status.push_str(&format!("  {:?}", shot.path).to_ascii_uppercase());
        if frame.1 == "HIGH PBR" {
            status.push_str(&format!(
                " EV{} AA{} F{}",
                shot.ev,
                u8::from(shot.aa),
                shot.focus
            ));
        } else {
            status.push_str(" LENS OFF");
        }
    } else if matches!(view.scene, Scene::Drive) {
        status.push_str(&format!(
            " {:.0}M {:.1}M/S {}",
            view.drive.distance,
            view.drive.speed,
            if view.drive.brake { "BRAKE" } else { "CRUISE" }
        ));
    } else if matches!(view.scene, Scene::Material) {
        if frame.1 == "HIGH PBR" {
            status.push_str(&format!(
                "  ROUGH {} COAT {} SHADOW {} {:?}",
                if view.rough { 84 } else { 23 },
                u8::from(view.coat),
                u8::from(view.shadows),
                view.environment
            ));
        } else {
            status.push_str("  PBR OFF");
        }
    }
    let scale = if font.measure(&status, 2).0 <= W - 20 {
        2
    } else {
        1
    };
    font.draw(&mut strip, &status, 10, 5, scale, Color::rgb(175, 240, 224));
    frame.0[..strip.pixels().len()].copy_from_slice(strip.pixels());
    Ok(())
}

#[cfg(feature = "desktop")]
fn desktop(
    launch: View,
    mut draw: impl FnMut(View) -> Result<Frame>,
    mut poll: impl FnMut(&mut vonk_core::window::Window) -> Vec<vonk_core::window::Event>,
) -> Result<()> {
    use vonk_core::{
        input::{Button, Key},
        window::{Event, Window},
    };
    let mut window = Window::new(
        "Vonk | P play · S scene · M camera · Q quality · L light · R reset · Enter capture",
        W,
        H,
    )?;
    let mut view = launch;
    let mut playback = Playback {
        focused: true,
        playing: false,
        remainder: 0,
    };
    let mut frame = draw(view)?;
    overlay(&mut frame, view, false)?;
    window.present(&frame.0)?;
    println!("Presented {W}x{H} desktop frame");
    let mut previous = std::time::Instant::now();
    let mut pending = Vec::new();
    let mut last_weather = None;
    loop {
        let now = std::time::Instant::now();
        let mut dirty = playback.advance(&mut view, now - previous);
        previous = now;
        for event in poll(&mut window) {
            match event {
                Event::Quit | Event::Button(Button::Key(Key::Escape), true) => return Ok(()),
                Event::Focus(active) => {
                    playback.focused = active;
                    if !active {
                        view.drive.steer = 0.;
                        pending.clear();
                        window.audio().clear_audio();
                    }
                    dirty = true;
                }
                Event::Resized(w, h) => println!("Drawable {w}x{h}: {view:?}"),
                Event::Button(Button::Key(key), pressed)
                    if playback.focused
                        && matches!(view.scene, Scene::Drive)
                        && view.shot.is_none()
                        && matches!(key, Key::Left | Key::Right | Key::Up | Key::Down) =>
                {
                    match key {
                        Key::Left | Key::Right => {
                            let steer = if key == Key::Left { -0.45 } else { 0.45 };
                            if pressed || view.drive.steer == steer {
                                view.drive.steer = if pressed { steer } else { 0. };
                            }
                        }
                        _ if pressed => view.drive.brake = key == Key::Down,
                        _ => {}
                    }
                    dirty = true;
                }
                Event::Button(Button::Key(key), true) if playback.focused => {
                    dirty = true;
                    let action = match key {
                        Key::L if view.free || view.shot.is_some() => Action::Path,
                        Key::Left if view.shot.is_some() => Action::Exposure(-1),
                        Key::Right if view.shot.is_some() => Action::Exposure(1),
                        Key::Up if view.shot.is_some() => Action::Focus(1),
                        Key::Down if view.shot.is_some() => Action::Focus(12),
                        Key::W if view.shot.is_some() => Action::Aa,
                        Key::Left => Action::Orbit(-10),
                        Key::Right => Action::Orbit(10),
                        Key::Up if matches!(view.scene, Scene::Material) && !view.free => {
                            Action::Roughness
                        }
                        Key::Down if matches!(view.scene, Scene::Material) && !view.free => {
                            Action::Coat
                        }
                        Key::W if matches!(view.scene, Scene::Material) && view.free => {
                            Action::Environment
                        }
                        Key::W if matches!(view.scene, Scene::Material) => Action::Shadows,
                        Key::Up => Action::Travel(-0.25),
                        Key::Down => Action::Travel(0.25),
                        Key::M => Action::Camera,
                        Key::Q => Action::Quality,
                        Key::L => Action::Light,
                        Key::W => {
                            pending = mono_lab(view)?;
                            window.audio().clear_audio();
                            continue;
                        }
                        Key::P => {
                            playback.playing = !playback.playing;
                            continue;
                        }
                        Key::Space => Action::Step,
                        Key::S => Action::Switch,
                        Key::R => {
                            pending.clear();
                            window.audio().clear_audio();
                            playback.playing = false;
                            playback.remainder = 0;
                            Action::Reset
                        }
                        Key::Enter => {
                            capture("showcase.ppm".as_ref(), &draw(view)?.0)?;
                            continue;
                        }
                        _ => continue,
                    };
                    view.apply(action, launch);
                    if matches!(action, Action::Switch | Action::Reset) {
                        last_weather = None;
                        pending.clear();
                        window.audio().clear_audio();
                    }
                }
                _ => {}
            }
        }
        if matches!(view.scene, Scene::Waterfront | Scene::Drive) {
            if playback.playing && playback.focused {
                let block = view.tick / 30;
                if last_weather != Some(block) {
                    let coast = labs::coast(view.seed, view.tick % 3600)?;
                    let samples =
                        labs::mix(&coast, view.eye().x, view.seed.wrapping_add(block), false)?;
                    pending = samples
                        .iter()
                        .enumerate()
                        .map(|(i, [l, r])| {
                            let engine = if matches!(view.scene, Scene::Drive) {
                                let hz = 50. + 2. * (view.drive.speed * 4.).round();
                                (std::f32::consts::TAU * hz * i as f32 / 48000.).sin() * 0.045
                            } else {
                                0.
                            };
                            (l + r) * 0.5 + engine
                        })
                        .collect();
                    last_weather = Some(block);
                }
            } else if last_weather.take().is_some() {
                pending.clear();
                window.audio().clear_audio();
            }
        }
        if !pending.is_empty() {
            refill(&window, &mut pending);
        }
        if dirty {
            frame = draw(view)?;
            overlay(&mut frame, view, playback.playing && playback.focused)?;
            if !playback.playing {
                println!("{:?} {} tick {}", view.scene, frame.1, view.tick);
            }
        }
        window.present(&frame.0)?;
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}

#[cfg(feature = "desktop")]
fn mono_lab(view: View) -> Result<Vec<f32>> {
    let samples = lab_audio(view)?;
    Ok(samples.iter().map(|[l, r]| (l + r) * 0.5).collect())
}

#[cfg(feature = "desktop")]
fn refill(window: &vonk_core::window::Window, pending: &mut Vec<f32>) {
    let room = 4800_usize.saturating_sub(window.audio().queued_samples());
    let count = room.min(pending.len());
    if count == 0 {
        return;
    }
    window.audio().queue_audio(&pending[..count]);
    pending.drain(..count);
    let queued = window.audio().queued_samples();
    if queued == 0 {
        eprintln!("No mono output queued; use --labs PATH for stereo WAV");
        pending.clear();
    }
}

fn lab_audio(view: View) -> Result<Vec<[f32; 2]>> {
    let coast = labs::coast(view.seed, view.tick % 3600)?;
    println!("{coast:?}");
    println!("Current grip: {:?}", labs::brake(coast.wetness)?);
    labs::sound(&coast, view.eye().x, view.seed)
}

fn main() -> Result<()> {
    let opt = options(std::env::args().skip(1))?;
    println!(
        "{:?} desktop={} capture=PPM",
        opt.view,
        cfg!(feature = "desktop")
    );
    if let Some(path) = opt.lab {
        let frames = lab_audio(opt.view)?;
        println!("Dry: {:?} Wet: {:?}", labs::brake(0.)?, labs::brake(1.)?);
        vonk_core::audio::write_wav(std::fs::File::create(path)?, &frames)?;
        println!("Wrote {} stereo frames", frames.len());
        return Ok(());
    }
    if let Some(path) = opt.cook {
        #[cfg(feature = "accelerated")]
        return Ok(std::fs::write(path, cook_prop(1.)?)?);
        #[cfg(not(feature = "accelerated"))]
        return Err(format!("enable accelerated to cook {}", path.display()).into());
    }
    let mut draw = renderer(opt.software, opt.prop);
    if let Some(path) = opt.capture {
        return capture(&path, &draw(opt.view)?.0);
    }
    if opt.smoke {
        if opt.audio_smoke && !cfg!(feature = "desktop") {
            return Err("enable desktop for --audio-smoke".into());
        }
        let frame = draw(opt.view)?;
        let pixels = &frame.0;
        if !pixels.as_chunks::<3>().0.iter().any(|p| p != &pixels[..3]) {
            return Err("empty showcase frame".into());
        }
        println!("Rendered {W}x{H}");
        #[cfg(feature = "desktop")]
        {
            let mut window = vonk_core::window::Window::new("Vonk Showcase", W, H)?;
            let mut shown = frame;
            overlay(&mut shown, opt.view, false)?;
            window.present(&shown.0)?;
            println!("Presented {W}x{H} desktop frame");
            if opt.audio_smoke {
                let mut pending = mono_lab(opt.view)?;
                refill(&window, &mut pending);
                let queued = window.audio().queued_samples();
                std::thread::sleep(std::time::Duration::from_millis(150));
                let remaining = window.audio().queued_samples();
                if remaining >= queued {
                    return Err("mono device did not consume samples".into());
                }
                println!("Mono device consumed {} samples", queued - remaining);
            }
        }
        return Ok(());
    }
    #[cfg(feature = "desktop")]
    return desktop(opt.view, draw, vonk_core::window::Window::poll);
    #[cfg(not(feature = "desktop"))]
    Err("enable desktop or use --capture PATH or --smoke".into())
}
