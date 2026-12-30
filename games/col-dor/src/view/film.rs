use super::{Game, HEIGHT, HZ, Result, Scene, WIDTH};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use vonk_core::render::FilmRenderer;

const MODULES: [(&str, &str); 5] = [
    ("common.wgsl", include_str!("../../shaders/common.wgsl")),
    ("air.wgsl", include_str!("../../shaders/air.wgsl")),
    ("material.wgsl", include_str!("../../shaders/material.wgsl")),
    ("scene.wgsl", include_str!("../../shaders/scene.wgsl")),
    ("post.wgsl", include_str!("../../shaders/post.wgsl")),
];

fn source(quality: u8, dir: Option<&PathBuf>) -> std::io::Result<String> {
    let mut shader = format!("const PRESET: f32 = {quality}.0;\n");
    shader.push_str(vonk_core::render::shader::FULLSCREEN);
    shader.push('\n');
    for (name, embedded) in MODULES {
        if let Some(path) = dir {
            shader.push_str(&std::fs::read_to_string(path.join(name))?);
        } else {
            shader.push_str(embedded);
        }
        shader.push('\n');
    }
    Ok(shader)
}

fn daylight(stage: usize) -> [f32; 3] {
    let [x, y, z]: [f32; 3] = [[0.43, 0.27, 0.86], [-0.53, 0.81, -0.29], [0.61, 0.24, 0.75]][stage];
    let length = (x * x + y * y + z * z).sqrt();
    [x / length, y / length, z / length]
}

fn panorama(sun: [f32; 3]) -> Vec<[f32; 4]> {
    use std::f32::consts::PI;
    let mut image = Vec::with_capacity(128 * 64);
    for y in 0..64 {
        let (h, r) = ((0.5 - (y as f32 + 0.5) / 64.) * PI).sin_cos();
        for x in 0..128 {
            let (s, c) = (((x as f32 + 0.5) / 64. - 1.) * PI).sin_cos();
            let mu = (sun[0] * s * r + sun[1] * h + sun[2] * c * r).clamp(0., 1.);
            let beam = mu.powi(512) * 6.;
            let t = (h * 2.7).clamp(0., 1.);
            image.push(if h < 0. {
                [0.16, 0.18, 0.12, 1.]
            } else {
                [
                    0.61 - 0.56 * t + beam,
                    0.78 - 0.54 * t + beam * 0.83,
                    0.89 - 0.30 * t + beam * 0.61,
                    1.,
                ]
            });
        }
    }
    image
}

struct Watch {
    dir: PathBuf,
    last: String,
    next: Instant,
}

pub(super) struct Film {
    device: FilmRenderer,
    pub quality: u8,
    exposure: f32,
    watch: Option<Watch>,
    stage: Option<usize>,
}

impl Film {
    pub fn open() -> Result<Option<Self>> {
        let setting = std::env::var("COL_DOR_QUALITY").unwrap_or_else(|_| "high".into());
        let quality = match setting.to_ascii_lowercase().as_str() {
            "software" => return Ok(None),
            "low" => 0,
            "medium" => 1,
            "high" => 2,
            "ultra" => 3,
            _ => return Err("COL_DOR_QUALITY must be low, medium, high, ultra or software".into()),
        };
        let exposure = std::env::var("COL_DOR_EXPOSURE").map_or(Ok(0.78), |v| v.parse::<f32>())?;
        if !(0.1..=4.).contains(&exposure) {
            return Err("COL_DOR_EXPOSURE must be 0.1..4".into());
        }
        let shader = source(quality, None)?;
        let device = match FilmRenderer::with_triangle_access(WIDTH, HEIGHT, &shader) {
            Ok(device) => device,
            Err(error) => {
                if std::env::var_os("COL_DOR_REQUIRE_GPU").is_some() {
                    return Err(error.into());
                }
                eprintln!("Using software renderer: {error}");
                return Ok(None);
            }
        };
        println!("GPU: {} ({setting})", device.adapter_name());
        let watch = std::env::var_os("COL_DOR_SHADERS").map(|dir| Watch {
            dir: dir.into(),
            last: shader,
            next: Instant::now(),
        });
        Ok(Some(Self {
            device,
            quality,
            exposure,
            watch,
            stage: None,
        }))
    }

    fn refresh(&mut self) {
        let Some(watch) = &mut self.watch else { return };
        let now = Instant::now();
        if now < watch.next {
            return;
        }
        watch.next = now + Duration::from_millis(500);
        match source(self.quality, Some(&watch.dir)) {
            Ok(shader) if shader != watch.last => {
                match self.device.reload(&shader) {
                    Ok(()) => eprintln!("Col d'Or shaders reloaded"),
                    Err(error) => eprintln!("Keeping last valid shaders: {error}"),
                }
                watch.last = shader;
            }
            Err(error) => eprintln!("Cannot read shaders: {error}"),
            _ => {}
        }
    }

    pub fn draw(&mut self, game: &Game, scene: &Scene) -> Result<(Vec<u8>, Option<u64>)> {
        self.refresh();
        let race = &game.race;
        let sun = daylight(race.stage);
        if self.stage != Some(race.stage) {
            self.device.set_environment(&panorama(sun))?;
            self.stage = Some(race.stage);
        }
        let mut frame = [[0.; 4]; 12];
        frame[0] = [
            WIDTH as f32,
            HEIGHT as f32,
            race.ticks as f32 / HZ as f32,
            f32::from(self.quality),
        ];
        frame[1] = [scene.rain, scene.pitch, scene.yaw, race.riders[0].speed];
        frame[2] = [scene.eye.x, scene.eye.y, scene.eye.z, race.stage as f32];
        let [r, g, b] = scene.sky.map(|c| f32::from(c) / 255.);
        frame[3] = [r, g, b, self.exposure];
        frame[4] = [if game.wide { 6.5 } else { 3.65 }, 0.68, 0.13, 0.52];
        let (sy, cy) = scene.yaw.sin_cos();
        let (sp, cp) = scene.pitch.sin_cos();
        frame[5] = [sy, cy, sp, cp];
        frame[6] = [sun[0], sun[1], sun[2], scene.haze];
        let rgba =
            self.device
                .render_packed(&scene.geometry.vertices, &scene.geometry.indices, &frame)?;
        Ok((rgba, self.device.gpu_us()))
    }
}
