use super::{
    Patrol, Result,
    game::{EXIT, Game, Ground, NAMES, Phase, Point},
};
use vonk_core::{
    render::{Canvas, Color},
    text::{FONT, Font},
};

const INK: Color = Color::rgb(15, 29, 39);
const WHITE: Color = Color::rgb(255, 244, 207);
const MINT: Color = Color::rgb(100, 255, 200);
const GOLD: Color = Color::rgb(255, 202, 67);
const RED: Color = Color::rgb(255, 89, 65);
const SHADOW: Color = Color::rgb(44, 79, 64);
const TEAL: Color = Color::rgb(24, 118, 128);

pub struct Screen {
    canvas: Canvas,
    font: Font,
}
impl Screen {
    pub fn new() -> Result<Self> {
        Ok(Self {
            canvas: Canvas::new(768, 488)?,
            font: Font::decode(FONT)?,
        })
    }
    fn label(&mut self, s: &str, y: i32, scale: u32, c: Color) {
        let w = self.font.measure(s, scale).0;
        self.font
            .draw(&mut self.canvas, s, 384 - w as i32 / 2, y, scale, c);
    }
    fn terrain(&mut self, g: &Game) {
        let c = &mut self.canvas;
        let (grass, light, sea) = match g.level {
            0 => (Color::rgb(109, 158, 83), Color::rgb(159, 190, 92), TEAL),
            1 => (
                Color::rgb(173, 125, 68),
                Color::rgb(213, 164, 88),
                Color::rgb(25, 94, 113),
            ),
            _ => (
                Color::rgb(65, 99, 91),
                Color::rgb(84, 131, 112),
                Color::rgb(27, 56, 86),
            ),
        };
        c.clear(sea);
        for j in 0..13 {
            for i in 0..24 {
                let (x, y) = (i * 32, j * 32 + 40);
                let seed = (i * 57 + j * 71 + i * j * 31 + g.level as i32 * 97) % 113;
                let tile = g.tile(i, j);
                if tile == Ground::Water {
                    for n in 0..3 {
                        let k = (seed + n * 13 + g.time / 9) % 24;
                        c.rect(x + k, y + 3 + n * 10, 8, 2, Color::rgb(60, 162, 165));
                    }
                    continue;
                }
                if tile == Ground::Bridge {
                    for n in 0..4 {
                        c.rect(x + n * 8, y, 7, 32, Color::rgb(166, 99, 51));
                        c.rect(x + n * 8, y, 3, 29, Color::rgb(222, 162, 87));
                    }
                    for dy in [0, 28] {
                        c.rect(x, y + dy, 32, 4, INK);
                    }
                    continue;
                }
                c.rect(x, y, 32, 32, grass);
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    if g.tile(i + dx, j + dy) == Ground::Water {
                        let (w, h) = if dx == 0 { (32, 5) } else { (5, 32) };
                        c.rect(
                            x + 27 * dx.max(0),
                            y + 27 * dy.max(0),
                            w,
                            h,
                            Color::rgb(223, 196, 114),
                        );
                    }
                }
                for n in 0..5 {
                    let a = x + 5 + (seed * 3 + n * 7) % 21;
                    let b = y + 5 + (seed + n * 11) % 22;
                    c.rect(a, b, 3, 2, light);
                    if n == 0 {
                        c.rect(a + 4, b - 3, 2, 5, SHADOW);
                    }
                }
                if tile == Ground::Rock {
                    c.rect(x + 2, y + 5, 30, 27, INK);
                    c.rect(x + 2, y + 2, 28, 24, Color::rgb(72, 79, 82));
                    c.rect(x + 3, y + 1, 25, 18, Color::rgb(124, 137, 123));
                    c.rect(x + 5, y + 1, 17, 4, Color::rgb(184, 191, 154));
                    c.rect(x + 17, y + 14, 11, 3, SHADOW);
                } else if seed % 7 == 0 {
                    for (a, b) in [(8, 16), (19, 12), (21, 21)] {
                        c.disk(x + a, y + b + 3, 7, SHADOW);
                        c.disk(x + a, y + b, 6, Color::rgb(54, 118, 67));
                        c.rect(x + a - 3, y + b - 4, 6, 3, light);
                    }
                }
            }
        }
    }
    fn field(&mut self, g: &Game) {
        let c = &mut self.canvas;
        let exit = if g.open() { MINT } else { WHITE };
        let (x, y) = (EXIT.0, EXIT.1 + 40);
        for dy in [-8, 0, 8] {
            c.rect(x - 12, y + dy - 3, 32, 7, Color::rgb(146, 88, 48));
        }
        c.rect(x + 16, y - 17, 24, 38, INK);
        c.rect(x + 19, y - 22, 18, 8, INK);
        c.rect(x + 23, y - 25, 10, 5, INK);
        c.rect(x + 19, y - 14, 18, 31, exit);
        c.rect(x + 23, y - 19, 10, 6, exit);
        c.rect(x + 22, y - 8, 12, 21, TEAL);
        c.rect(x + 22, y + 3, 12, 4, WHITE);
        c.rect(x + 24, y + 17, 8, 8, INK);
        c.rect(x - 3, y - 20, 3, 28, INK);
        c.rect(x, y - 20, 12, 8, if g.open() { MINT } else { RED });
        if g.open() {
            ring(c, x, y, 14 + g.time % 24 / 4, MINT);
        }
        for &Point(x, y) in &g.path {
            c.disk(x, y + 40, 3, MINT);
        }
        if let Some(&Point(x, y)) = g.path.back() {
            ring(c, x, y + 40, 12, MINT);
        }
        for t in &g.targets {
            let Point(x, v) = t.pos;
            let y = v + 40;
            if t.radio {
                c.rect(x - 14, y - 6, 28, 19, INK);
                c.rect(x - 12, y - 5, 24, 12, Color::rgb(127, 75, 53));
                c.rect(x - 11, y - 6, 22, 5, GOLD);
                c.rect(x - 3, y - 21, 6, 25, INK);
                for n in [8, 14] {
                    c.rect(x - n / 2, y - n, n.unsigned_abs(), 3, WHITE);
                }
                c.disk(x, y - 20, 5, if g.time % 50 < 25 { RED } else { WHITE });
                ring(c, x, y - 20, 8 + g.time % 30 / 3, GOLD);
            } else {
                c.rect(x - 10, y + 6, 21, 6, SHADOW);
                let h = y - 4 + (g.time / 9 % 4 - 2).abs();
                c.rect(x - 14, h - 3, 28, 6, INK);
                for a in [-11, 11] {
                    c.rect(x + a - 4, h - 6, 8, 3, WHITE);
                }
                c.disk(x, h, 9, INK);
                c.disk(x, h, 7, RED);
                c.rect(x - 5, h - 2, 10, 5, INK);
                c.rect(x - 2, h - 1, 4, 3, GOLD);
            }
            c.rect(x - 12, y + 13, 24, 3, INK);
            c.rect(
                x - 12,
                y + 13,
                (24 * t.hp / if t.radio { 12 } else { 5 }).unsigned_abs(),
                3,
                if t.radio { GOLD } else { RED },
            );
        }
        for (i, Point(x, v)) in g.squad().enumerate() {
            let y = v + 40;
            let color = if g.shield % 8 > 3 {
                WHITE
            } else {
                [MINT, Color::rgb(109, 204, 255), WHITE][i]
            };
            c.rect(x - 8, y + 5, 17, 7, SHADOW);
            let walk = if g.path.is_empty() {
                0
            } else {
                g.time / 6 % 2 * 3
            };
            c.rect(x - 5, y + 4, 4, 7 - walk.unsigned_abs(), INK);
            c.rect(x + 2, y + 4, 4, 4 + walk.unsigned_abs(), INK);
            c.rect(x - 7, y - 6, 14, 13, INK);
            c.rect(x - 5, y - 3, 10, 7, color);
            c.rect(x - 7, y - 12, 14, 11, INK);
            c.rect(x - 5, y - 7, 10, 5, Color::rgb(228, 161, 99));
            c.rect(x - 6, y - 12, 12, 5, color);
            c.rect(x - 8, y - 9, 16, 3, color);
            let side = if g.aim.is_some_and(|p| p.0 < x) {
                -1
            } else {
                1
            };
            c.rect(x + side * 9 - 6, y, 13, 4, INK);
            if i == 0 {
                c.rect(x - 3, y - 18, 6, 3, GOLD);
            }
        }
        if let Some((a, b)) = g.beam {
            for i in 0..=60 {
                let Point(x, y) = a.along(b, i, 60);
                c.disk(x, y + 40, 1, WHITE);
            }
        }
        for b in &g.bolts {
            let Point(x, y) = b.pos;
            c.disk(x, y + 40, 6, RED);
            c.disk(x, y + 40, 3, WHITE);
        }
        if let Some((Point(x, y), n)) = g.burst {
            c.disk(x, y + 40, n, GOLD);
            c.disk(x, y + 40, n / 2, WHITE);
            ring(c, x, y + 40, 60 - n * 2, WHITE);
        }
    }
    pub fn draw(&mut self, app: &Patrol) -> &[u8] {
        let g = &app.game;
        self.terrain(g);
        self.field(g);
        if let Some(Point(x, y)) = app.cursor
            && g.phase == Phase::Play
        {
            ring(&mut self.canvas, x, y + 40, 11, INK);
            self.canvas.rect(x - 3, y + 39, 7, 2, WHITE);
            self.canvas.rect(x - 1, y + 37, 2, 6, WHITE);
        }
        self.canvas.rect(0, 0, 768, 40, INK);
        self.canvas.rect(0, 456, 768, 32, INK);
        self.font.draw(
            &mut self.canvas,
            &format!("0{}  {}", g.level + 1, NAMES[g.level]),
            14,
            12,
            2,
            WHITE,
        );
        for i in 0..9 {
            self.canvas.rect(
                248 + i * 12 + i / 3 * 6,
                13,
                9,
                14,
                if i < g.health { MINT } else { SHADOW },
            );
        }
        let left = g.targets.iter().filter(|t| t.radio).count();
        self.font.draw(
            &mut self.canvas,
            &format!("PULSE {}   RELAY {}   {:05}", g.charges, left, g.score),
            406,
            12,
            2,
            GOLD,
        );
        let hint = if g.message.1 > 0 {
            g.message.0
        } else if g.open() {
            "BOARD THE BOAT ON THE EAST BANK"
        } else {
            "LEFT MOVE    RIGHT FIRE    SPACE PULSE    P PAUSE"
        };
        self.label(hint, 465, 2, MINT);
        if g.phase != Phase::Play {
            let (title, action) = match g.phase {
                Phase::Title => ("REED PATROL", "ENTER TO DEPLOY"),
                Phase::Paused => ("ON HOLD", "ENTER RESUME    R RETRY"),
                Phase::Lost => ("SQUAD LOST", "ENTER TO RETRY"),
                Phase::Clear => ("EXTRACTED", "ENTER TO CONTINUE"),
                Phase::Won => ("COAST CLEAR", "ENTER NEW CAMPAIGN"),
                Phase::Play => unreachable!(),
            };
            self.canvas.rect(94, 103, 580, 282, INK);
            self.canvas.rect(94, 103, 580, 5, MINT);
            self.canvas.rect(94, 380, 580, 5, MINT);
            self.label(title, 134, 5, GOLD);
            self.label("BREAK TWO GOLD RELAYS   REACH THE BOAT", 204, 2, WHITE);
            self.label("LEFT MOVE   HOLD RIGHT TO FIRE", 241, 2, WHITE);
            self.label("SPACE PULSE OVER ROCKS   P PAUSE", 267, 2, WHITE);
            self.label(action, 313, 3, MINT);
            self.label(
                &format!("SCORE {}   SESSION BEST {}", g.score, app.best),
                355,
                1,
                WHITE,
            );
        }
        self.canvas.pixels()
    }
}

fn ring(c: &mut Canvas, x: i32, y: i32, r: i32, color: Color) {
    for i in 0..24 {
        let (s, t) = (i as f32 * std::f32::consts::TAU / 24.).sin_cos();
        c.disk(
            x + (s * r as f32) as i32,
            y + (t * r as f32) as i32,
            1,
            color,
        );
    }
}
