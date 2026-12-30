use crate::host::{Host, MENU_HEIGHT, MENU_STRIDE, MENU_WIDTH, MENU_X, Result, Screen};
use vonk_core::{
    environment::{Environment, Weather},
    particle::Emitter,
    render::{Canvas, Color},
    text::{FONT, Font},
};

pub const TITLE: &str = "Emberfall 2 / The Three Forges";
pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 480;
const INK: Color = Color::rgb(14, 16, 34);
const ICE: Color = Color::rgb(112, 234, 244);
const GOLD: Color = Color::rgb(255, 191, 89);
const PAPER: Color = Color::rgb(255, 241, 211);
const ASH: Color = Color::rgb(163, 165, 198);
const GEMS: [Color; 7] = [
    INK,
    GOLD,
    Color::rgb(255, 100, 58),
    ICE,
    Color::rgb(159, 119, 255),
    Color::rgb(79, 222, 159),
    Color::rgb(242, 87, 143),
];
const STAGES: [&str; 3] = ["SUN VALE", "RAIN SPIRE", "MIST CROWN"];

#[derive(Clone, Copy)]
struct Stone {
    x: i32,
    y: i32,
    size: i32,
    color: Color,
    hot: bool,
}

#[cfg(feature = "gpu")]
struct Forge {
    film: vonk_core::render::FilmRenderer,
    vertices: Vec<[u32; 4]>,
    indices: Vec<u32>,
}

#[cfg(feature = "gpu")]
impl Forge {
    fn new() -> Result<Self> {
        use vonk_core::render::{FilmRenderer, shader};
        let source = [shader::FULLSCREEN, include_str!("../shaders/forge.wgsl")].join("\n");
        let film = FilmRenderer::new(WIDTH, HEIGHT, &source)?;
        eprintln!("Emberfall 2 GPU: {}", film.adapter_name());
        Ok(Self {
            film,
            vertices: vec![],
            indices: vec![],
        })
    }

    fn gem(&mut self, s: Stone) {
        let [r, g, b] = s.color.channels();
        let color = u32::from_le_bytes([r, g, b, if s.hot { 255 } else { 0 }]);
        let start = self.vertices.len() as u32;
        let w = s.size as f32;
        for (inset, z) in [(0., 0.), (0., w * 0.34), (w * 0.17, w * 0.5)] {
            for (x, y) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                let px = s.x as f32 + inset + x * (w - inset * 2.);
                let py = s.y as f32 + inset + y * (w - inset * 2.) - w * 0.1;
                self.vertices
                    .push([px.to_bits(), py.to_bits(), z.to_bits(), color]);
            }
        }
        for i in 0..8 {
            let a = start + i;
            let b = start + i / 4 * 4 + (i + 1) % 4;
            self.indices.extend([a, b, b + 4, a, b + 4, a + 4]);
        }
        self.indices
            .extend([8, 9, 10, 8, 10, 11].map(|i| start + i));
    }

    fn paint(&mut self, stones: &[Stone], light: [f32; 4], pixels: &mut [u8]) -> Result<()> {
        self.vertices.clear();
        self.indices.clear();
        for &s in stones {
            self.gem(s)
        }
        let mut frame = [[0.; 4]; 12];
        frame[0] = light;
        let rgba = self
            .film
            .render_packed(&self.vertices, &self.indices, &frame)?;
        for (dst, src) in pixels
            .as_chunks_mut::<3>()
            .0
            .iter_mut()
            .zip(rgba.as_chunks::<4>().0)
        {
            if src[3] > 0 {
                dst.copy_from_slice(&src[..3])
            } else {
                for (v, h) in dst.iter_mut().zip(src) {
                    *v = v.saturating_add(*h / 3)
                }
            }
        }
        Ok(())
    }
}

pub struct View {
    layer: Canvas,
    font: Font,
    pixels: Vec<u8>,
    stones: Vec<Stone>,
    #[cfg(feature = "gpu")]
    forge: Option<Forge>,
}

impl View {
    #[cfg(feature = "gpu")]
    pub fn accelerated(&self) -> bool {
        self.forge.is_some()
    }
    pub fn new() -> Result<Self> {
        #[cfg(feature = "gpu")]
        let forge = if std::env::var_os("EMBERFALL2_SOFTWARE").is_some() {
            None
        } else {
            match Forge::new() {
                Ok(f) => Some(f),
                Err(e) => {
                    eprintln!("Software kiln: {e}");
                    None
                }
            }
        };
        Ok(Self {
            layer: Canvas::new(WIDTH, HEIGHT)?,
            font: Font::decode(FONT)?,
            pixels: vec![],
            stones: Vec::with_capacity(164),
            #[cfg(feature = "gpu")]
            forge,
        })
    }
    fn label(&mut self, t: &str, x: i32, y: i32, k: u32, c: Color) {
        self.font.draw_centered(&mut self.layer, t, x, y, k, c)
    }
    fn sky(&mut self, t: u64, stage: usize) -> f32 {
        let mut sky = Environment::new(7200).expect("positive day length");
        sky.transition([Weather::Clear, Weather::Storm, Weather::Mist][stage], 0);
        sky.advance(1200 + t);
        let air = sky.sample();
        let tint = [[201, 68, 40], [25, 117, 166], [127, 74, 182]][stage];
        for y in 0..480 {
            let f = (1. - (y as f32 - 236.).abs() / 260.) * (0.6 + air.sky[2] * 0.4);
            let [r, g, b] = tint.map(|v| u8::try_from((v as f32 * f) as i32).unwrap_or_default());
            self.layer
                .rect(0, y, 640, 1, Color::rgb(13 + r, 12 + g, 35 + b));
        }
        self.layer.disk(501, 104, 46, PAPER);
        for i in 0..3 {
            for x in 0..640 {
                let a = x as f32 * 0.022 + 4. * i as f32;
                let y = 193
                    + 67 * i
                    + (a.sin() * 40. + (2.7 * a).cos() * 18. + (8. * a).sin() * 4.) as i32;
                self.layer.rect(
                    x,
                    y,
                    1,
                    480,
                    [Color::rgb(72, 52, 89), Color::rgb(43, 35, 69), INK]
                        [i.unsigned_abs() as usize],
                );
            }
        }
        let rain = air.rain > 0.;
        let sparks = Emitter {
            seed: 383,
            origin: [320, if rain { 0 } else { 480 }],
            velocity: if rain { [-1, 6] } else { [0, -3] },
            spread: [6, 1],
            lifetime: 150,
            rate: 90,
            size: [2, 1],
            color: if rain {
                [[137, 193, 245, 255], [59, 98, 133, 255]]
            } else {
                [[255, 183, 63, 255], [207, 84, 54, 255]]
            },
        };
        let tick = t + 150;
        if let Some(frame) = sparks.frame(tick) {
            for i in 0..frame.count {
                if let Some(p) = sparks.sample(tick, i) {
                    let [r, g, b, _] = p.color;
                    self.layer.rect(
                        p.position[0],
                        p.position[1],
                        p.size.into(),
                        if rain { 7 } else { 2 },
                        Color::rgb(r, g, b),
                    );
                }
            }
        }
        air.sky[2]
    }
    fn menu(&mut self, h: &Host, t: u64) {
        let screen = h.screen();
        self.layer.rect(188, 54, 264, 348, INK);
        let title = match screen {
            Screen::Title => "EMBERFALL 2",
            Screen::Paused => "PAUSED",
            _ if h.game().won() => "FORGES LIT",
            _ => "KILN FULL",
        };
        self.label(title, 320, 78, 3, GOLD);
        if screen == Screen::Title {
            self.label("THE THREE FORGES", 320, 118, 2, PAPER);
            for i in 0..5 {
                let y = 165 + ((t as f32 * 0.09 + i as f32).sin() * 6.) as i32;
                self.stones.push(Stone {
                    x: 235 + i * 36,
                    y,
                    size: 28,
                    color: GEMS[i.unsigned_abs() as usize + 1],
                    hot: true,
                });
            }
            self.label("CLEAR FIVE ROWS PER FORGE", 320, 221, 1, ICE);
        } else {
            self.label(&format!("SCORE  {}", h.game().score()), 320, 115, 2, PAPER);
            if screen == Screen::Over {
                self.label(
                    &format!("{} ROWS   BEST {}", h.game().lines(), h.best()),
                    320,
                    160,
                    1,
                    ICE,
                )
            }
        }
        for (i, item) in screen.choices().iter().enumerate() {
            let y = screen.menu_top() + i as i32 * MENU_STRIDE;
            let selected = h.selected() == Some(i);
            self.layer.rect(
                MENU_X,
                y,
                MENU_WIDTH,
                MENU_HEIGHT,
                if selected {
                    GOLD
                } else {
                    Color::rgb(36, 33, 57)
                },
            );
            self.label(
                item,
                320,
                y + 9,
                2,
                if selected {
                    INK
                } else if screen.load_index() == Some(i) && !h.has_save() {
                    ASH
                } else {
                    PAPER
                },
            );
        }
        self.label("UP DOWN  SELECT     ENTER  CONFIRM", 320, 418, 1, PAPER);
    }
    fn board(&mut self, h: &Host) {
        let g = h.game();
        let accent = if g.frost() > 0 { ICE } else { GOLD };
        let danger = g.board()[..4].iter().flatten().any(|&v| v > 0);
        self.layer
            .rect(207, 34, 226, 394, if danger { GEMS[2] } else { accent });
        self.layer.rect(210, 37, 220, 388, INK);
        for (y, row) in g.board().iter().enumerate() {
            for (x, &id) in row.iter().enumerate() {
                let (x, y) = (213 + x as i32 * 24, 40 + y as i32 * 24);
                self.layer.rect(x, y, 22, 22, Color::rgb(28, 27, 48));
                if id > 0 {
                    self.stones.push(Stone {
                        x: x + 2,
                        y,
                        size: 21,
                        color: GEMS[id as usize],
                        hot: false,
                    })
                }
            }
        }
        for (x, y) in g.landing_cells() {
            self.layer.rect(215 + 24 * x, 42 + 24 * y, 18, 18, accent);
            self.layer.rect(217 + 24 * x, 44 + 24 * y, 14, 14, INK);
        }
        for (x, y, id) in g.active_cells() {
            self.stones.push(Stone {
                x: 215 + 24 * x,
                y: 40 + 24 * y,
                size: 21,
                color: GEMS[id as usize],
                hot: true,
            });
        }
        self.layer.rect(18, 70, 170, 286, INK);
        self.layer.rect(452, 70, 170, 286, INK);
        self.label(
            &format!("FORGE 0{} / 03", g.stage() + 1),
            103,
            92,
            2,
            accent,
        );
        self.label(STAGES[g.stage()], 103, 125, 2, PAPER);
        self.label(
            &format!("ROWS  {} / {}", g.lines(), 5 * (g.stage() + 1)),
            103,
            169,
            2,
            ICE,
        );
        for i in 0..5 {
            self.layer.rect(
                38 + 27 * i,
                199,
                22,
                6,
                if g.lines() > 5 * g.stage() as u32 + i.unsigned_abs() {
                    accent
                } else {
                    ASH
                },
            )
        }
        self.label("SCORE", 103, 230, 1, ASH);
        self.label(&g.score().to_string(), 103, 249, 3, PAPER);
        self.label(&format!("BEST  {}", h.best()), 103, 305, 1, ASH);
        self.label("NEXT", 537, 93, 2, PAPER);
        for (x, y, id) in g.preview_cells() {
            self.stones.push(Stone {
                x: 510 + x * 21,
                y: 128 + y * 21,
                size: 18,
                color: GEMS[id as usize],
                hot: false,
            })
        }
        self.label("HEAT", 537, 212, 2, accent);
        self.label("STOP GRAVITY FOR 4S", 537, 290, 1, ASH);
        self.label("PURGE BOTTOM ROW", 537, 329, 1, ASH);
        for i in 0..6 {
            self.layer.rect(
                475 + 21 * i,
                239,
                17,
                9,
                if i < g.charge() as i32 { GOLD } else { ASH },
            )
        }
        self.label(
            "W  FROST  3",
            537,
            269,
            2,
            if g.charge() >= 3 { ICE } else { ASH },
        );
        self.label(
            "ENTER VENT 6",
            537,
            307,
            2,
            if g.charge() == 6 { GOLD } else { ASH },
        );
        if let Some(p) = h.replay_progress() {
            self.label(&format!("REPLAY  {p}%"), 320, 12, 2, ICE)
        } else if g.frost() > 0 {
            self.label(
                &format!("FROST  {}", g.frost().div_ceil(60)),
                320,
                12,
                2,
                ICE,
            )
        } else if danger {
            self.label("STACK HIGH", 320, 12, 2, GOLD)
        } else if let Some(hit) = h.impact() {
            self.label(
                &if hit.level_up {
                    "FORGE LIT".to_string()
                } else {
                    format!("+{}   {} ROWS", hit.points, hit.rows)
                },
                320,
                12,
                2,
                GOLD,
            )
        }
        self.label(
            "ARROWS MOVE   UP ROTATE   SPACE DROP   ESC PAUSE   S SAVE   P REPLAY",
            320,
            442,
            1,
            PAPER,
        );
    }
    pub fn draw(&mut self, h: &Host) -> &[u8] {
        self.stones.clear();
        let t = if h.screen() == Screen::Title {
            u64::from(h.title_phase().unsigned_abs()) * 6
        } else {
            h.game().ticks()
        };
        let _sky = self.sky(t, h.game().stage());
        if matches!(h.screen(), Screen::Playing | Screen::Replay) {
            self.board(h)
        } else {
            self.menu(h, t)
        }
        self.label(h.message(), 320, 462, 1, GOLD);
        if h.muted() {
            self.label("MUTED", 46, 15, 1, PAPER)
        }
        #[cfg(feature = "debug-tools")]
        if h.tools.overlay || h.tools.paused() {
            self.label(
                &format!(
                    "TICK {}   DT {} US",
                    h.game().ticks(),
                    h.sample.interval / 1000
                ),
                530,
                15,
                1,
                PAPER,
            )
        }
        #[cfg(feature = "gpu")]
        if let Some(f) = &mut self.forge {
            self.pixels.clear();
            self.pixels.extend_from_slice(self.layer.pixels());
            match f.paint(
                &self.stones,
                [t as f32 / 60., _sky, f32::from(h.game().frost() > 0), 0.],
                &mut self.pixels,
            ) {
                Ok(()) => return &self.pixels,
                Err(e) => {
                    eprintln!("Switching to software: {e}");
                    self.forge = None
                }
            }
        }
        for s in &self.stones {
            let w = s.size.unsigned_abs();
            self.layer.rect(s.x, s.y, w, w, s.color);
            self.layer
                .rect(s.x, s.y, w, 2, if s.hot { PAPER } else { ASH });
            self.layer
                .rect(s.x, s.y + s.size - 3, w, 3, Color::rgb(67, 43, 76));
            self.layer.rect(s.x + 3, s.y + 3, 3, 3, PAPER);
        }
        self.pixels.clear();
        self.pixels.extend_from_slice(self.layer.pixels());
        &self.pixels
    }
    #[cfg(feature = "desktop")]
    pub fn update(&mut self, h: &Host) -> bool {
        self.draw(h);
        true
    }
    #[cfg(feature = "desktop")]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}
