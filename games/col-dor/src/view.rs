use super::{
    Game, Mode,
    race::*,
    world::{Paint, Scene, blend},
};
use vonk_core::{
    math::{Matrix4, Point3, Projection3, Radians},
    render::{Canvas, Canvas3, Color, Vertex3},
    runtime::Result,
    text::{FONT, Font},
};

pub const WIDTH: u32 = 1024;
pub const HEIGHT: u32 = 576;
const NIGHT: Color = Color::rgb(14, 26, 44);
const WHITE: Color = Color::rgb(248, 249, 242);
const LEMON: Color = Color::rgb(255, 209, 36);
const AQUA: Color = Color::rgb(68, 225, 199);
const STEEL: Color = Color::rgb(54, 73, 93);
const ORANGE: Color = Color::rgb(255, 102, 64);
const KEY: Color = Color::rgb(255, 0, 255);
const FOV: f32 = 53.;

pub struct Area(i32, i32, u32, u32);
pub const SLIDER: Area = Area(290, 478, 260, 70);
pub const SPRINT: Area = Area(566, 484, 140, 58);
pub const STATUS: Area = Area(300, 428, 424, 36);

impl Area {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        (self.0..self.0 + self.2 as i32).contains(&x)
            && (self.1..self.1 + self.3 as i32).contains(&y)
    }

    fn fill(&self, layer: &mut Canvas, color: Color) {
        layer.rect(self.0, self.1, self.2, self.3, color);
    }
}

pub fn effort(x: i32) -> u8 {
    u8::try_from(((x.clamp(300, 540) - 300) * 5 + 6) / 12).unwrap_or_default()
}

fn targets(g: &Game) -> impl Iterator<Item = (usize, f32, f32, f32)> + '_ {
    let focal = HEIGHT as f32 * 0.5 / (FOV.to_radians() * 0.5).tan();
    let pose = g.visual_race();
    super::world::jerseys(&pose, g.wide).filter_map(move |(i, p)| {
        let scale = focal / -p.z;
        (p.z < -0.12).then_some((i, 512. + p.x * scale, 288. - p.y * scale, scale))
    })
}

pub fn pick(g: &Game) -> Option<usize> {
    let (x, y) = g.pointer;
    if !(0..1024).contains(&x) || !(90..470).contains(&y) || STATUS.contains(x, y) {
        return None;
    }
    targets(g)
        .filter_map(|(i, cx, cy, scale)| {
            let dx = (x as f32 - cx) / (scale * 0.38).max(10.);
            let dy = (y as f32 - cy) / (scale * 0.86).max(14.);
            let distance = dx * dx + dy * dy;
            (distance <= 1.).then_some((i, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}
#[cfg(feature = "accelerated")]
#[path = "view/film.rs"]
mod film;
fn rgb([r, g, b]: Paint) -> Color {
    Color::rgb(r, g, b)
}

fn time(ticks: u64) -> String {
    let s = ticks / u64::from(HZ);
    format!("{:02}:{:02}.{:02}", s / 60, s % 60, ticks % 50 * 2)
}

pub struct Screen {
    diagnostics: bool,
    projection: Matrix4,
    #[cfg(feature = "accelerated")]
    gpu: Option<film::Film>,
    geometry: super::world::Geometry,
    software: Canvas3,
    layer: Canvas,
    pixels: Vec<u8>,
    font: Font,
}

impl Screen {
    pub fn new() -> Result<Self> {
        #[cfg(feature = "accelerated")]
        let gpu = film::Film::open()?;
        Ok(Self {
            geometry: Default::default(),
            diagnostics: std::env::var_os("COL_DOR_FRAME_STATS").is_some(),
            projection: Projection3::perspective(
                Radians::from_degrees(FOV),
                WIDTH as f32 / HEIGHT as f32,
                0.12,
                310.,
            )
            .ok_or("projection")?
            .to_matrix4(),
            #[cfg(feature = "accelerated")]
            gpu,
            software: Canvas3::new(WIDTH, HEIGHT)?,
            layer: Canvas::new(WIDTH, HEIGHT)?,
            pixels: Vec::new(),
            font: Font::decode(FONT)?,
        })
    }

    fn sky(&mut self, scene: &Scene) {
        let horizon = HEIGHT as f32 * 0.5 + scene.pitch.tan() * 578.;
        let blue = blend([53, 135, 202], [70, 92, 118], scene.rain);
        for y in 0..HEIGHT {
            self.layer.rect(
                0,
                y as i32,
                WIDTH,
                1,
                rgb(blend(blue, scene.sky, (y as f32 / horizon).min(1.))),
            );
        }
        let sun = 795 - (scene.yaw * 340.) as i32;
        if scene.rain < 0.5 {
            self.layer.disk(sun, 95, 25, Color::rgb(255, 236, 178));
            self.layer.disk(sun, 95, 21, Color::rgb(255, 252, 230));
        }
        for i in 0..8 {
            let x = (i * 179 - (scene.yaw * 510.) as i32).rem_euclid(1320) - 145;
            let y = 50 + (i * 61) % 100;
            let cloud = rgb(blend([242, 248, 249], [153, 164, 179], scene.rain));
            for (dx, dy, w, h) in [(0, 0, 72, 6), (26, -5, 24, 10), (-13, -6, 32, 14)] {
                self.layer.oval(x + dx, y + dy, w, h, cloud);
            }
        }
        self.pixels.clear();
        self.pixels.extend_from_slice(self.layer.pixels());
    }

    fn software_geometry(&mut self, scene: &Scene) {
        let camera = scene.camera();
        self.software.clear(Color::rgb(0, 0, 0));
        let vertices: Vec<_> = scene
            .geometry
            .painted()
            .map(|(v, paint)| {
                (
                    Vertex3 {
                        position: Point3::from_array(camera(v).to_array()),
                        uv: [0., 0.],
                    },
                    paint,
                )
            })
            .collect();
        for face in scene.geometry.indices.as_chunks::<3>().0 {
            let points = face.map(|i| vertices[i as usize]);
            let paint = std::array::from_fn(|i| {
                ((u16::from(points[0].1[i])
                    + u16::from(points[1].1[i])
                    + u16::from(points[2].1[i]))
                    / 3) as u8
            });
            self.software
                .triangle(self.projection, points.map(|p| p.0), rgb(paint), None);
        }
        for (out, p) in self
            .pixels
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .zip(self.software.canvas().pixels().as_chunks::<3>().0)
        {
            if *p != [0; 3] {
                *out = *p;
            }
        }
    }

    fn text(&mut self, x: i32, y: i32, msg: &str, size: u32, c: Color) {
        self.font.draw(&mut self.layer, msg, x, y, size, c);
    }
    fn middle(&mut self, y: i32, msg: &str, size: u32, c: Color) {
        self.font
            .draw_centered(&mut self.layer, msg, 512, y, size, c);
    }
    fn hud(&mut self, g: &Game) {
        let race = &g.race;
        let r = race.riders[0];
        let len = LENGTH[race.stage];
        self.layer.rect(20, 18, 266, 72, NIGHT);
        self.layer.rect(20, 18, 7, 72, LEMON);
        self.text(
            40,
            31,
            &format!("0{}  {}", race.stage + 1, STAGES[race.stage]),
            2,
            LEMON,
        );
        self.text(
            40,
            60,
            &format!("{} M TO GO", (len - r.d).ceil() as i32),
            2,
            WHITE,
        );
        self.layer.rect(778, 18, 226, 72, NIGHT);
        self.text(
            794,
            31,
            &format!("POS {:02} / 13", race.position()),
            2,
            WHITE,
        );
        self.text(794, 60, &time(u64::from(race.ticks)), 2, AQUA);
        self.layer.rect(322, 18, 380, 54, NIGHT);
        for i in 0..360 {
            let d = i as f32 * len / 360.;
            let h = (elevation(race.stage, d) + [6., 16., 30.][race.stage])
                * [2.2, 0.39, 1.][race.stage];
            let h = h.clamp(1., 38.) as i32;
            self.layer.rect(
                332 + i,
                62 - h,
                1,
                h.unsigned_abs(),
                if d < r.d { LEMON } else { STEEL },
            );
        }
        self.layer
            .rect(332 + (360. * r.d / len) as i32, 23, 3, 41, WHITE);
        self.layer.rect(20, 470, 246, 86, NIGHT);
        self.text(36, 484, &format!("{:04.1}", r.speed * 3.6), 4, WHITE);
        self.text(152, 496, "KM/H", 2, LEMON);
        self.text(
            36,
            528,
            &format!("{:+.1}% GRADE", grade(race.stage, r.d) * 100.),
            2,
            AQUA,
        );
        self.layer.rect(732, 470, 272, 86, NIGHT);
        self.text(
            746,
            484,
            &format!("{:3.0} W  {:3.0} RPM", r.watts, r.cadence),
            2,
            WHITE,
        );
        self.layer.rect(746, 511, 244, 10, STEEL);
        self.layer.rect(
            746,
            511,
            ((244. * r.energy) as i32).unsigned_abs(),
            10,
            if r.energy < 0.2 { ORANGE } else { LEMON },
        );
        self.text(
            746,
            530,
            &format!(
                "{}   {:.0}%",
                if r.exhausted { "RECOVER" } else { "ENERGY" },
                r.energy * 100.
            ),
            2,
            LEMON,
        );
        self.layer.rect(278, 470, 442, 86, NIGHT);
        let percent = g.input.effort;
        self.text(300, 484, &format!("EFFORT  {percent}%"), 2, WHITE);
        let width = (u32::from(percent) * 12 + 2) / 5;
        self.layer.rect(300, 522, 240, 8, STEEL);
        self.layer.rect(300, 522, width, 8, AQUA);
        self.layer.rect(486, 519, 2, 14, ORANGE);
        self.layer.rect(295 + width as i32, 514, 10, 24, WHITE);
        let active = g.input.order == Order::Sprint;
        let (button, tint) = if r.exhausted {
            ("TIRED", STEEL)
        } else if active {
            ("STOP", ORANGE)
        } else {
            ("SPRINT", LEMON)
        };
        SPRINT.fill(&mut self.layer, tint);
        self.font
            .draw_centered(&mut self.layer, button, 636, 506, 2, NIGHT);

        let hover = pick(g);
        let wheel = g.input.wheel(race);
        for (i, x, y, scale) in targets(g) {
            if Some(i) == wheel || Some(i) == hover {
                let y = (y - scale * 0.65) as i32;
                let x = x as i32;
                self.layer.rect(x - 42, y - 25, 84, 23, NIGHT);
                let tint = if Some(i) == wheel { AQUA } else { LEMON };
                self.font
                    .draw_centered(&mut self.layer, NAMES[i], x, y - 21, 2, tint);
                self.layer.disk(x, y, 4, tint);
            }
        }
        let msg = match g.input.order {
            Order::Follow(i) => format!("FOLLOW {}   DRAFT {:.0}%   X", NAMES[i], r.draft * 100.),
            Order::Sprint => "SPRINTING".into(),
            Order::Pace if r.exhausted => "EASE OFF TO RECOVER".into(),
            Order::Pace if percent == 0 => "COASTING".into(),
            Order::Pace if percent >= 78 => "HARD PACE   ENERGY FALLING".into(),
            Order::Pace => format!("CLICK RIDER TO FOLLOW   DRAFT {:.0}%", r.draft * 100.),
        };
        STATUS.fill(&mut self.layer, NIGHT);
        self.middle(439, &msg, 2, AQUA);
    }
    fn overlay(&mut self, g: &Game) {
        match g.mode {
            Mode::Title => {
                self.layer.rect(34, 40, 412, 156, NIGHT);
                self.layer.rect(34, 40, 9, 156, LEMON);
                self.text(60, 63, "COL D'OR", 7, LEMON);
                self.text(61, 136, "FRENCH ROAD RACE", 2, WHITE);
                self.text(61, 166, "3 STAGES   5 KM   13 RIDERS", 2, AQUA);
                self.layer.rect(32, 425, 960, 126, NIGHT);
                self.text(
                    55,
                    445,
                    "CLICK A RIDER TO FOLLOW    DRAG EFFORT    CLICK SPRINT TO PASS",
                    2,
                    WHITE,
                );
                self.text(
                    55,
                    477,
                    "EASE OFF TO SAVE ENERGY. LOWEST TOTAL TIME WINS.",
                    2,
                    AQUA,
                );
                self.text(55, 515, "CLICK OR ENTER  START TOUR", 2, LEMON);
                if let Some(t) = g.best {
                    self.text(653, 515, &format!("BEST  {}", time(t)), 2, WHITE);
                }
            }
            Mode::Countdown => {
                self.layer.disk(512, 162, 50, NIGHT);
                self.middle(139, &g.countdown.div_ceil(HZ).to_string(), 7, LEMON);
            }
            Mode::Paused => {
                self.layer.rect(234, 167, 556, 240, NIGHT);
                self.middle(195, "PAUSED", 5, LEMON);
                self.middle(262, "P  RESUME     W  CAMERA", 2, WHITE);
                self.middle(298, "M  SOUND      R  RESTART TOUR", 2, WHITE);
                self.middle(350, "Q  QUIT", 2, AQUA);
            }
            Mode::Results => {
                let gc = g.race.standings();
                let me = g.race.riders[0];
                let rank = gc.iter().position(|&i| i == 0).unwrap_or(0) + 1;
                self.layer.rect(232, 55, 560, 466, NIGHT);
                self.layer.rect(232, 55, 560, 7, LEMON);
                let title = if g.race.stage < 2 {
                    "STAGE FINISH"
                } else if gc[0] == 0 {
                    "TOUR VICTORY"
                } else {
                    "TOUR FINISH"
                };
                self.middle(87, title, 4, LEMON);
                self.middle(
                    139,
                    &format!(
                        "STAGE #{}   {}",
                        g.race.position(),
                        time(u64::from(me.finish))
                    ),
                    2,
                    WHITE,
                );
                self.middle(183, "OVERALL CLASSIFICATION", 2, AQUA);
                for (n, &i) in gc.iter().take(5).enumerate() {
                    self.middle(
                        221 + n as i32 * 31,
                        &format!(
                            "{}   {:8}  {}",
                            n + 1,
                            NAMES[i],
                            time(u64::from(g.race.riders[i].total))
                        ),
                        2,
                        if i == 0 { LEMON } else { WHITE },
                    );
                }
                self.middle(
                    392,
                    &format!("YOU  #{}   {}", rank, time(u64::from(me.total))),
                    2,
                    LEMON,
                );
                if g.record_failed {
                    self.middle(427, "COULD NOT SAVE BEST TIME", 2, ORANGE);
                } else if let Some(best) = g.best {
                    self.middle(427, &format!("BEST TOUR  {}", time(best)), 2, AQUA);
                }
                self.middle(
                    476,
                    if g.race.stage < 2 {
                        "CLICK OR ENTER  NEXT STAGE"
                    } else {
                        "CLICK OR ENTER  NEW TOUR"
                    },
                    2,
                    WHITE,
                );
            }
            Mode::Riding => {}
        }
    }

    pub fn draw(&mut self, g: &Game) -> Result<()> {
        let start = self.diagnostics.then(std::time::Instant::now);
        #[cfg(feature = "accelerated")]
        let quality = self.gpu.as_ref().map(|gpu| gpu.quality);
        #[cfg(not(feature = "accelerated"))]
        let quality = None;
        let scene = Scene::build(
            &g.visual_race(),
            g.wide,
            quality,
            std::mem::take(&mut self.geometry),
        );
        let triangles = scene.geometry.indices.len() / 3;
        let built = start.map(|t| t.elapsed());
        #[cfg(feature = "accelerated")]
        let output = self
            .gpu
            .as_mut()
            .map(|gpu| gpu.draw(g, &scene))
            .transpose()?;
        #[cfg(not(feature = "accelerated"))]
        let output: Option<(Vec<u8>, Option<u64>)> = None;
        if output.is_none() {
            self.sky(&scene);
            self.software_geometry(&scene);
        }
        let rendered = start.map(|t| t.elapsed());
        self.layer.clear(KEY);
        let drops = if output.is_none() {
            ((scene.rain * 500.) as i32).unsigned_abs()
        } else {
            0
        };
        for i in 0..drops {
            let x = (i * 827).wrapping_add(g.race.ticks.wrapping_mul(3)) % WIDTH;
            let y = (i * 311).wrapping_add(g.race.ticks.wrapping_mul(14)) % HEIGHT;
            self.layer
                .rect(x as i32, y as i32, 1, 6, Color::rgb(172, 201, 211));
        }
        if matches!(g.mode, Mode::Riding | Mode::Countdown) {
            self.hud(g);
        }
        self.overlay(g);
        if let Some((rgba, _)) = &output {
            self.pixels.resize((WIDTH * HEIGHT * 3) as usize, 0);
            for ((p, overlay), pixel) in self
                .pixels
                .as_chunks_mut::<3>()
                .0
                .iter_mut()
                .zip(self.layer.pixels().as_chunks::<3>().0)
                .zip(rgba.as_chunks::<4>().0)
            {
                *p = if *overlay == [255, 0, 255] {
                    [pixel[0], pixel[1], pixel[2]]
                } else {
                    *overlay
                };
            }
        } else {
            for (p, overlay) in self
                .pixels
                .as_chunks_mut::<3>()
                .0
                .iter_mut()
                .zip(self.layer.pixels().as_chunks::<3>().0)
            {
                if *overlay != [255, 0, 255] {
                    *p = *overlay;
                }
            }
        }
        self.geometry = scene.geometry;
        if let (Some(t), Some(build), Some(render)) = (start, built, rendered) {
            eprintln!(
                "frame vertices={} triangles={} scene_us={} draw_total_us={} submit_readback_us={} gpu_us={}",
                self.geometry.vertices.len(),
                triangles,
                build.as_micros(),
                t.elapsed().as_micros(),
                (render - build).as_micros(),
                output
                    .and_then(|(_, us)| us)
                    .map_or_else(|| "unavailable".into(), |us| us.to_string())
            );
        }
        Ok(())
    }

    pub fn export(&self, path: &str) -> Result<()> {
        let mut bytes = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
        bytes.extend_from_slice(&self.pixels);
        std::fs::write(path, bytes)?;
        Ok(())
    }
}

#[cfg(feature = "desktop")]
impl vonk_core::runtime::View<Game> for Screen {
    fn update(&mut self, g: &Game) -> bool {
        match self.draw(g) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("frame failed: {e}");
                false
            }
        }
    }
    fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}
