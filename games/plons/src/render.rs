use super::{
    Cup,
    game::{FINISH, GATES, Phase, REACH, Race, beam},
};
use vonk_core::{
    render::{Canvas, Color},
    runtime::Result,
    text::{FONT, Font},
};

const INK: Color = Color::rgb(20, 35, 65);
const NAVY: Color = Color::rgb(32, 59, 91);
const MILK: Color = Color::rgb(255, 249, 218);
const SUN: Color = Color::rgb(255, 209, 71);
const RED: Color = Color::rgb(244, 75, 63);
const ICE: Color = Color::rgb(135, 236, 230);
const SEA: Color = Color::rgb(18, 145, 174);
const DEEP: Color = Color::rgb(12, 104, 149);
const LIME: Color = Color::rgb(137, 255, 140);
const WOOD: Color = Color::rgb(184, 101, 58);
const X: i32 = 172;

pub struct Screen {
    pub canvas: Canvas,
    font: Font,
}

impl Screen {
    pub fn new() -> Result<Self> {
        Ok(Self {
            canvas: Canvas::new(800, 480)?,
            font: Font::decode(FONT)?,
        })
    }

    fn label(&mut self, s: &str, x: i32, y: i32, size: u32, color: Color) {
        self.font
            .draw_centered(&mut self.canvas, s, x, y, size, color);
    }

    fn canal(&mut self, t: i32, frame: i32) {
        let c = &mut self.canvas;
        c.clear(Color::rgb(122, 209, 234));
        c.disk(673, 103, 43, SUN);
        for i in 0..6 {
            let x = (i * 167 - frame / 5).rem_euclid(990) - 92;
            let y = 68 + (i * 29) % 40;
            c.disk(x + 18, y - 5, 13, MILK);
            c.disk(x + 40, y - 2, 9, MILK);
            c.rect(x, y, 67, 6, MILK);
        }
        for i in 0..18 {
            let x = i * 56 - t % 56;
            let n = i + t / 56;
            if n % 7 == 4 {
                continue;
            }
            let color = [NAVY, WOOD, RED, DEEP][n.unsigned_abs() as usize % 4];
            let h = 34 + n * 31 % 29;
            let y = 155 - h;
            c.rect(x, y, 51, h.unsigned_abs(), color);
            for j in 0..4 {
                c.rect(
                    x + 5 + j * 5,
                    y - 5 * j - 5,
                    (41 - j * 10).unsigned_abs(),
                    6,
                    color,
                );
            }
            c.rect(x + 21, y - 15, 9, 10, MILK);
            c.rect(x, y, 51, 3, MILK);
            for j in 0..3 {
                for k in 0..2 {
                    c.rect(x + 6 + 15 * j, y + 7 + k * 17, 8, 11, INK);
                    c.rect(
                        x + 7 + 15 * j,
                        y + 8 + k * 17,
                        5,
                        7,
                        if (j + k + n) % 3 == 0 { SUN } else { ICE },
                    );
                }
            }
        }
        c.rect(0, 149, 800, 12, INK);
        for i in 0..54 {
            let x = i * 16 - 2 * t % 16;
            let n = i + 2 * t / 16;
            let y = 141 + (n * 7 + frame / 12) % 5;
            c.rect(
                x,
                y,
                10,
                12,
                [SUN, MILK, RED, ICE][n.unsigned_abs() as usize % 4],
            );
            c.disk(x + 4, y - 4, 5, INK);
            c.rect(x + 2, y - 5, 6, 5, MILK);
        }
        c.rect(0, 158, 800, 270, SEA);
        for i in 0..12 {
            c.rect(0, 159 + i * 23, 800, 5, DEEP);
        }
        for i in 0..115 {
            let x = (i * 137 - t * 4 - frame / 3).rem_euclid(860) - 50;
            let y = 166 + (i * 73) % 251;
            c.rect(
                x,
                y,
                12 + (i % 5).unsigned_abs() * 7,
                2,
                if i % 3 == 0 { ICE } else { DEEP },
            );
        }
        for y in [170, 411] {
            for i in 0..27 {
                let x = i * 32 - t * 4 % 32;
                c.rect(x, y, 32, 4, MILK);
                c.rect(x, y, 16, 4, RED);
            }
        }
    }

    fn rider(&mut self, race: Race, x: i32, y: i32, f: i32) {
        let c = &mut self.canvas;
        c.rect(x - 24, y - 27, 19, 6, RED);
        c.rect(x - 29, y - 30 + (f / 6) % 3, 9, 5, RED);
        c.disk(x, y - 34, 13, INK);
        c.disk(x + 2, y - 33, 10, MILK);
        c.rect(x + 3, y - 36, 10, 6, INK);
        c.rect(x + 6, y - 36, 3, 3, ICE);
        c.rect(x - 12, y - 43, 21, 6, SUN);
        c.rect(x - 9, y - 47, 14, 5, SUN);
        c.rect(x - 13, y - 39, 27, 3, RED);
        c.rect(x - 9, y - 23, 17, 21, INK);
        c.rect(x - 7, y - 23, 14, 16, RED);
        c.rect(x + 3, y - 18, 15, 5, MILK);
        match race {
            Race::Bike => {
                for dx in [-19, 19] {
                    c.disk(x + dx, y, 14, INK);
                    c.disk(x + dx, y, 10, MILK);
                    c.disk(x + dx, y, 8, NAVY);
                    c.disk(x + dx, y, 3, SUN);
                }
                for i in 0..18 {
                    c.rect(x - 19 + i, y - i / 2, 4, 4, SUN);
                    c.rect(x + 18 - i / 3, y - i, 4, 4, SUN);
                }
                c.rect(x - 8, y - 7, 24, 4, SUN);
                c.rect(x - 5, y - 11, 7, 16, INK);
                c.rect(x - 6 + (f / 4) % 8, y + 3, 10, 4, RED);
            }
            Race::Tub => {
                c.rect(x - 30, y - 9, 60, 22, INK);
                c.rect(x - 26, y - 6, 52, 15, MILK);
                c.rect(x - 34, y - 12, 68, 7, INK);
                c.rect(x - 32, y - 11, 64, 4, ICE);
                c.rect(x - 23, y + 5, 46, 3, ICE);
                c.disk(x + 24, y - 18, 7, SUN);
                c.rect(x + 28, y - 18, 8, 4, RED);
                c.disk(x + 26, y - 20, 1, INK);
                for i in 0..6 {
                    c.disk(x - 35 - i * 6, y + ((f + i * 8) % 15) - 6, 5 - i / 2, MILK);
                }
            }
            Race::Glider => {
                for i in 0..12 {
                    c.rect(
                        x - 38 + i * 3,
                        y - 9 - i * 2,
                        (76 - i * 5).unsigned_abs(),
                        3,
                        if i % 4 == 0 { RED } else { MILK },
                    );
                }
                c.rect(x - 40, y - 9, 82, 5, INK);
                c.rect(x - 22, y - 4, 49, 10, SUN);
                c.rect(x - 27, y + 5, 50, 4, INK);
                c.rect(x + 29, y - 10, 4, 20, RED);
                c.rect(x + 35, y - 6, 4, 12, INK);
            }
        }
    }

    fn course(&mut self, cup: &Cup) {
        let g = &cup.game;
        let c = &mut self.canvas;
        let bell = X + 4 * (FINISH - g.time);
        match g.race {
            Race::Bike => {
                for x in (0..800).step_by(4) {
                    let t = g.time + (x - X) / 4;
                    if t > FINISH + REACH {
                        break;
                    }
                    let y = beam(t).round() as i32;
                    c.rect(x, y - 33, 4, 72, INK);
                    c.rect(
                        x,
                        y - 31,
                        4,
                        63,
                        if t % 6 == 0 {
                            WOOD
                        } else {
                            Color::rgb(235, 162, 94)
                        },
                    );
                    for dy in [-30, 28] {
                        c.rect(x, y + dy, 4, 3, MILK);
                    }
                    if t % 6 == 3 {
                        c.rect(x, y - 1, 4, 3, WOOD);
                    }
                }
            }
            Race::Tub => {
                for (time, y) in GATES {
                    let x = X + (time - g.time) * 4;
                    let y = y as i32;
                    for dy in [-56, 56] {
                        c.disk(x, y + dy, 13, INK);
                        c.disk(x, y + dy, 11, if g.time > time { LIME } else { RED });
                        c.rect(x - 10, y + dy - 3, 21, 6, MILK);
                    }
                    for i in -4..=4 {
                        c.rect(x - 1, y + i * 10, 3, 5, MILK);
                    }
                }
            }
            Race::Glider => {
                for i in 0..8 {
                    let x = (i * 123 - g.time * 5).rem_euclid(980) - 90;
                    let y = 220 + i * 49 % 158;
                    c.rect(x, y, 68, 2, ICE);
                    c.rect(x + 32, y + 7, 49, 2, ICE);
                }
            }
        }
        if bell < 880 {
            let color = if g.in_reach() { LIME } else { SUN };
            for y in [244, 336] {
                c.rect(bell - 4 * REACH, y, 8 * REACH as u32, 4, color);
            }
            c.rect(bell - 3, 159, 6, 105, INK);
            c.disk(bell, 279, 20, INK);
            c.disk(bell, 279, 16, color);
            c.rect(bell - 16, 279, 32, 14, color);
            c.rect(bell - 22, 291, 44, 6, INK);
            c.disk(bell, 301, 6, color);
            c.rect(bell - 10, 274, 5, 12, MILK);
        }
        let y = g.y.round() as i32;
        if matches!(g.phase, Phase::Lost(_)) {
            for i in 0..19 {
                let age = (cup.frame + i * 7) % 46;
                c.disk(
                    X + (i - 9) * age / 5,
                    y - age * (46 - age) / 7,
                    5,
                    if i % 2 == 0 { ICE } else { MILK },
                );
            }
            c.disk(X, y, 13, SUN);
            c.rect(X - 21, y + 3, 42, 6, MILK);
        } else {
            self.rider(g.race, X, y, cup.frame);
        }
    }

    fn banner(&mut self, title: &str, detail: &str) {
        self.canvas.rect(247, 195, 512, 142, INK);
        self.canvas.rect(253, 201, 500, 130, NAVY);
        self.label(title, 503, 218, 5, SUN);
        self.label(detail, 503, 286, 2, MILK);
    }

    pub fn draw(&mut self, cup: &Cup) {
        let g = &cup.game;
        self.canal(g.time, cup.frame);
        self.canvas.rect(0, 0, 800, 46, INK);
        self.canvas.rect(0, 424, 800, 56, INK);
        if g.phase == Phase::Title {
            self.label("THE CANAL CUP", 400, 12, 3, MILK);
            self.canvas.rect(171, 59, 458, 101, INK);
            self.label("PLONS!", 404, 77, 11, RED);
            self.label("PLONS!", 400, 72, 11, SUN);
            for (race, x, name) in [
                (Race::Bike, 150, "01  BIKE"),
                (Race::Tub, 400, "02  TUB"),
                (Race::Glider, 650, "03  GLIDER"),
            ] {
                let offset = (cup.frame / 5 + x / 10) % 12;
                self.canvas.disk(x, 248, 61, DEEP);
                self.rider(race, x, 264 + (offset - 6).abs(), cup.frame);
                self.canvas.rect(x - 91, 320, 182, 32, INK);
                self.label(name, x, 329, 2, MILK);
            }
            self.canvas.rect(247, 368, 306, 36, SUN);
            self.label("ENTER TO RACE", 400, 376, 3, INK);
            self.label(
                "UP / DOWN TO STEER    SPACE TO RING THE BELL",
                400,
                434,
                2,
                MILK,
            );
        } else {
            self.course(cup);
            let (name, hint) = match g.race {
                Race::Bike => ("1  BIKE", "UP / DOWN   STAY ON THE BEAM"),
                Race::Tub => ("2  TUB", "UP / DOWN   PASS BETWEEN THE BUOYS"),
                Race::Glider => ("3  GLIDER", "UP TO LIFT   DOWN TO DIVE   WATCH GRAVITY"),
            };
            self.label(name, 90, 12, 3, SUN);
            self.label(
                &format!("SCORE {:04}   BEST {:04}", g.score, g.best),
                369,
                14,
                2,
                MILK,
            );
            self.canvas.rect(566, 17, 202, 10, NAVY);
            self.canvas.rect(
                566,
                17,
                (g.time.min(FINISH) * 202 / FINISH).unsigned_abs(),
                10,
                SUN,
            );
            let message = if g.in_reach() {
                "SPACE NOW!"
            } else if g.time > 325 {
                "LINE UP WITH THE BELL   SPACE ON GREEN"
            } else {
                hint
            };
            self.label(
                match g.phase {
                    Phase::Lost(_) => "ENTER TO TRY AGAIN",
                    Phase::Champion => "ENTER FOR A NEW CUP",
                    Phase::Cleared => "ENTER FOR THE NEXT EVENT",
                    _ => message,
                },
                400,
                434,
                2,
                if g.in_reach() { LIME } else { MILK },
            );
            if cup.controls.lifecycle.paused() {
                self.canvas.rect(249, 202, 302, 90, INK);
                self.label("PAUSED", 400, 215, 4, SUN);
                self.label("P TO RESUME", 400, 260, 2, MILK);
            } else {
                match g.phase {
                    Phase::Lost(reason) => self.banner("PLONS!", reason),
                    Phase::Cleared | Phase::Champion => {
                        for i in 0..72 {
                            self.canvas.rect(
                                i * 131 % 800,
                                51 + (i * 71 + cup.frame * 3) % 365,
                                5,
                                8,
                                [SUN, RED, LIME, MILK][i.unsigned_abs() as usize % 4],
                            );
                        }
                        self.banner(
                            if g.phase == Phase::Champion {
                                "CUP WON!"
                            } else {
                                "DING!"
                            },
                            &format!("BELL +{}   TOTAL {}", g.bell_points(), g.score),
                        );
                    }
                    _ => {}
                }
            }
        }
        self.label(
            if cup.controls.lifecycle.muted() {
                "M SOUND ON    P PAUSE    R RETRY    Q QUIT"
            } else {
                "M MUTE    P PAUSE    R RETRY    Q QUIT"
            },
            400,
            460,
            1,
            ICE,
        );
    }
}

#[cfg(feature = "desktop")]
impl vonk_core::runtime::View<Cup> for Screen {
    fn update(&mut self, cup: &Cup) -> bool {
        self.draw(cup);
        true
    }
    fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }
}
