use super::{Pilot, game::*};
use vonk_core::{
    render::{Canvas, Color, Rect},
    runtime::Result,
    text::{FONT, Font},
};

const INK: Color = Color::rgb(4, 12, 30);
const ICE: Color = Color::rgb(210, 249, 249);
const GOLD: Color = Color::rgb(255, 195, 58);
const TEAL: Color = Color::rgb(62, 242, 219);
const RED: Color = Color::rgb(255, 93, 107);
const BLUE: Color = Color::rgb(31, 83, 104);
const LILAC: Color = Color::rgb(211, 144, 255);

pub struct Screen {
    canvas: Canvas,
    font: Font,
}
impl Screen {
    pub fn new() -> Result<Self> {
        Ok(Self {
            canvas: Canvas::new(640, 420)?,
            font: Font::decode(FONT)?,
        })
    }
    fn rect(&mut self, x: i32, y: i32, w: u32, h: u32, c: Color) {
        self.canvas.fill(Rect::new(x, y, w, h), c);
    }
    fn label(&mut self, s: &str, x: i32, y: i32, n: u32, c: Color) {
        let w = self.font.measure(s, n).0 as i32;
        self.font.draw(&mut self.canvas, s, x - w / 2, y, n, c);
    }
    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for dy in -h..=h {
            let span = (w as f32 * (1. - (dy as f32 / h as f32).powi(2)).sqrt()) as i32;
            self.rect(x - span, y + dy, (2 * span + 1).cast_unsigned(), 1, c);
        }
    }
    fn sub(&mut self, x: i32, y: i32, g: &Dive) {
        let body = if g.hurt > 0 && g.hurt % 12 < 6 {
            ICE
        } else {
            GOLD
        };
        let blade = if g.ticks % 8 < 4 { 7 } else { 3 };
        self.rect(x - 17, y - blade, 3, (blade * 2 + 1).cast_unsigned(), TEAL);
        self.rect(x - 7, y - 10, 10, 6, body);
        self.rect(x - 4, y - 13, 2, 4, ICE);
        self.oval(x, y, 15, 7, body);
        self.rect(x - 10, y + 5, 20, 2, Color::rgb(224, 108, 43));
        self.oval(x + 6, y - 1, 5, 5, INK);
        self.oval(x + 6, y - 1, 3, 3, TEAL);
        self.rect(x + 6, y - 3, 2, 2, ICE);
        for i in 0..6 {
            let age = (g.ticks + 11 * i) % 66;
            self.oval(
                x - 20 - age / 2,
                y - age / 3 + (i * 7) % 11,
                1 + i % 2,
                1 + i % 2,
                BLUE,
            );
        }
        if g.flash > 0 {
            let d = 40 - g.flash;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (-1, 1), (1, -1)] {
                self.rect(x + dx * d, y + dy * d, 3, 3, TEAL);
            }
        }
    }
    fn ocean(&mut self, g: &Dive) {
        let z = g.zone() as u8;
        let cam = g.depth() - 210 + if g.hurt > 80 { g.hurt % 5 - 2 } else { 0 };
        let x = g.x / UNIT;
        let y = g.depth() - cam;
        for band in 0i32..21 {
            let light = 20 - band.cast_unsigned() as u8;
            self.rect(
                0,
                band * 20,
                640,
                20,
                Color::rgb(6, 47 - 9 * z + light, 74 - 12 * z + light),
            );
        }
        for i in 0..90 {
            let sy = (i * 67 - cam / 3 - g.ticks / 5).rem_euclid(420);
            self.rect((i * 179) % 640, sy, 2, 2, BLUE);
        }
        for radius in (1i32..=4).rev() {
            let k = radius.unsigned_abs() as u8;
            self.oval(
                x + 10,
                y,
                radius * 24,
                radius * 19,
                Color::rgb(9, 94 - k * 9 - 8 * z, 115 - k * 7 - 9 * z),
            );
        }
        for (i, r) in g.rooms.iter().enumerate() {
            let top = i as i32 * ROOM - cam;
            if top > 420 || top + ROOM < 0 {
                continue;
            }
            for (wall, side) in [(r.left, -1), (r.right, 1)] {
                for j in 0..20 {
                    let notch = (j * 31 + r.offset) % 37;
                    let edge = wall + side * notch;
                    let sy = top + j * 16;
                    self.rect(if side < 0 { wall - 640 } else { wall }, sy, 640, 16, BLUE);
                    self.rect(if side < 0 { edge - 640 } else { edge }, sy, 640, 16, INK);
                    if j % 5 == 1 {
                        let c = [TEAL, Color::rgb(80, 194, 139), LILAC, RED, LILAC][i / 10];
                        for k in 0..5 {
                            self.rect(
                                wall + side * (4 + k * 3),
                                sy - k * 3,
                                3,
                                (8 + k * 3).cast_unsigned(),
                                c,
                            );
                        }
                    }
                    if i >= 30 {
                        self.rect(wall - side * 28, sy, 2, 8, RED);
                    }
                }
            }
            if !r.taken {
                for j in -8i32..=8 {
                    let d = 8 - j.abs();
                    self.rect(
                        r.loot - d,
                        top + 160 + j,
                        (d * 2 + 1).cast_unsigned(),
                        1,
                        TEAL,
                    );
                }
                self.rect(r.loot - 1, top + 156, 2, 6, ICE);
            }
            if let Some((tx, kind, t)) = g.threat(i) {
                let ty = top + 244;
                if kind == 1 && (75..120).contains(&t) {
                    for j in 0..20 {
                        self.rect(CENTER - 100 + j * 10, ty, 5, 2, RED);
                    }
                    self.label("!", tx, ty - 28, 2, RED);
                }
                let c = if kind == 1 { RED } else { LILAC };
                self.oval(tx, ty, 12, 7, c);
                match kind {
                    0 => self.rect(tx - 15, ty - 4, 5, 10, c),
                    1 => self.rect(tx - 17, ty, 34, 2, ICE),
                    _ => {
                        for j in -2..=2 {
                            self.rect(tx + j * 5, ty - 11, 2, 23, c);
                        }
                    }
                }
                self.rect(tx - 4, ty - 3, 8, 4, INK);
                self.rect(tx - 1, ty - 2, 2, 2, ICE);
            }
        }
        self.rect(0, -cam - 4, 640, 4, TEAL);
        if cam < 0 {
            self.label("SURFACE  /  BANK CARGO", CENTER, -cam - 25, 2, ICE);
        }
        if cam + 420 > BOTTOM - 30 {
            self.rect(0, BOTTOM + 52 - cam, 640, 200, INK);
            if !g.relic {
                self.oval(CENTER, BOTTOM - cam, 14, 14, GOLD);
                self.oval(CENTER, BOTTOM - cam, 8, 8, INK);
                self.label("RELIC", CENTER, BOTTOM - cam - 40, 2, GOLD);
            }
        }
        self.sub(x, y, g);
    }
    fn hud(&mut self, g: &Dive) {
        self.rect(0, 0, 640, 48, INK);
        let air = if g.air <= 900 && g.ticks % 36 < 24 {
            RED
        } else {
            TEAL
        };
        self.label(&format!("O2 {}S", (g.air + 59) / 60), 64, 9, 2, air);
        self.rect(14, 32, 104, 5, BLUE);
        self.rect(14, 32, (104 * g.air / g.tank()).cast_unsigned(), 5, air);
        self.label(NAMES[g.zone()], 320, 8, 2, ICE);
        self.label(
            &format!("{} M   HULL {}", g.depth() / 10, g.hp),
            320,
            30,
            1,
            TEAL,
        );
        self.label(
            &format!("LOAD {}/{}", g.cargo, g.capacity()),
            552,
            16,
            2,
            GOLD,
        );
        self.rect(0, 390, 640, 30, INK);
        let status = if g.relic {
            "RELIC ON BOARD   /   GO UP".to_owned()
        } else if g.air <= 900 {
            "LOW OXYGEN   /   GO UP".to_owned()
        } else if g.cargo == g.capacity() {
            "CARGO FULL   /   UP TO BANK OR SEEK RELIC".to_owned()
        } else if let Some((i, r)) = g
            .rooms
            .iter()
            .enumerate()
            .find(|(i, r)| !r.taken && (*i as i32 * ROOM + 160 - g.depth()).abs() <= g.sonar())
        {
            format!(
                "SONAR   {} M   {}   /   {} CREDITS",
                i * 32 + 16,
                if r.loot * UNIT > g.x { "RIGHT" } else { "LEFT" },
                g.bank
            )
        } else {
            "DIVE TO 1592 M   /   RETURN TO BANK".to_owned()
        };
        self.label(
            &status,
            CENTER,
            399,
            1,
            if g.air <= 900 { RED } else { ICE },
        );
    }
    pub fn draw(&mut self, p: &Pilot) {
        let g = p.run.game();
        self.ocean(g);
        self.hud(g);
        if !p.paused && g.phase == Phase::Diving {
            return;
        }
        self.rect(56, 74, 528, 270, TEAL);
        self.rect(58, 76, 524, 266, INK);
        static LOGO: std::sync::LazyLock<String> =
            std::sync::LazyLock::new(|| super::TITLE.to_ascii_uppercase());
        let title = if p.paused {
            "PAUSED"
        } else {
            match g.phase {
                Phase::Title => LOGO.as_str(),
                Phase::Dock => "DRY DOCK",
                Phase::Lost => "DIVE LOST",
                Phase::Won => "RELIC HOME",
                Phase::Diving => return,
            }
        };
        self.label(title, CENTER, 96, 4, GOLD);
        let (line, detail, action) = match g.phase {
            Phase::Title => (
                "RECOVER THE RELIC AT 1592 M".into(),
                "ARROWS MOVE   /   BANK SALVAGE AT SURFACE".into(),
                "ENTER   DIVE",
            ),
            Phase::Dock => (
                format!(
                    "{}   LV {}   /   {} CREDITS",
                    PARTS[g.selected], g.level[g.selected], g.bank
                ),
                if g.level[g.selected] == 4 {
                    "MAX LEVEL   /   LEFT RIGHT SELECT".into()
                } else if g.deepest < g.required_depth() {
                    format!("RETURN FROM {} M TO UNLOCK", g.required_depth() / 10)
                } else if g.denied {
                    "NEED MORE CREDITS".into()
                } else {
                    format!("LEFT RIGHT SELECT   SPACE BUY {}", g.cost())
                },
                "ENTER   NEXT DIVE",
            ),
            Phase::Lost => (
                if g.hp == 0 {
                    "HULL BREACHED"
                } else {
                    "OXYGEN EMPTY"
                }
                .into(),
                "CARGO LOST   /   UPGRADES RETAINED".into(),
                "ENTER   RETRY",
            ),
            Phase::Won => (
                format!("{} DIVES   /   {} BANKED", g.dives, g.earned),
                "THE TRENCH GIVES UP ITS SECRET".into(),
                "R   NEW RUN",
            ),
            Phase::Diving => (
                "ARROWS TO STEER".into(),
                "AVOID CREATURES AND RED PRESSURE LINES".into(),
                "P   RESUME",
            ),
        };
        self.label(&line, CENTER, 154, 2, ICE);
        self.label(&detail, CENTER, 189, 1, ICE);
        self.label(action, CENTER, 231, 2, TEAL);
        self.label(
            &format!("BEST {}    SEED {}", p.best, p.seed),
            CENTER,
            275,
            1,
            GOLD,
        );
        self.label(
            "P PAUSE    M SOUND    R RESET    Q QUIT",
            CENTER,
            312,
            1,
            ICE,
        );
    }
}

#[cfg(feature = "desktop")]
impl vonk_core::runtime::View<Pilot> for Screen {
    fn update(&mut self, p: &Pilot) -> bool {
        self.draw(p);
        true
    }
    fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }
}
