use super::{Town, game::*};
use vonk_core::{
    render::{Canvas, Color},
    runtime::Result,
    text::{FONT, Font},
};

const INK: Color = Color::rgb(20, 36, 49);
const PANEL: Color = Color::rgb(35, 57, 71);
const MILK: Color = Color::rgb(255, 244, 211);
const GOLD: Color = Color::rgb(255, 199, 83);
const MINT: Color = Color::rgb(103, 228, 184);
const RED: Color = Color::rgb(255, 125, 98);
const BLUE: Color = Color::rgb(96, 185, 235);
const LABELS: [&str; 7] = [
    "ROAD", "HOMES", "SHOPS", "FACTORY", "POWER", "PARK", "CLEAR",
];
const COLORS: [Color; 7] = [
    MILK,
    MINT,
    BLUE,
    GOLD,
    RED,
    Color::rgb(167, 217, 93),
    Color::rgb(195, 175, 218),
];

pub fn cell(x: i32, y: i32) -> Option<(usize, usize)> {
    if !(24..816).contains(&x) || !(94..622).contains(&y) {
        return None;
    }
    Some((
        (x - 24).unsigned_abs() as usize / 44,
        (y - 94).unsigned_abs() as usize / 44,
    ))
}

pub struct Screen {
    canvas: Canvas,
    font: Font,
}

fn tree(c: &mut Canvas, x: i32, y: i32) {
    c.oval(x + 3, y + 5, 9, 4, Color::rgb(78, 141, 100));
    c.rect(x - 1, y, 3, 7, Color::rgb(116, 84, 53));
    c.disk(x, y - 3, 7, Color::rgb(33, 111, 85));
    c.disk(x - 2, y - 6, 5, Color::rgb(55, 159, 99));
    c.disk(x - 3, y - 8, 3, Color::rgb(126, 199, 100));
}

fn building(c: &mut Canvas, x: i32, y: i32, t: Tile, high: bool) {
    let roof = match t {
        Tile::Home => Color::rgb(220, 98, 68),
        Tile::Shop => Color::rgb(38, 135, 192),
        Tile::Works => Color::rgb(198, 133, 55),
        _ => PANEL,
    };
    let top = if high { y + 6 } else { y + 14 };
    c.rect(x + 10, y + 23, 31, 17, Color::rgb(89, 137, 111));
    c.rect(
        x + 6,
        top + 7,
        31,
        (y + 31 - top).unsigned_abs(),
        Color::rgb(186, 156, 117),
    );
    c.rect(x + 6, top + 7, 26, (y + 31 - top).unsigned_abs(), MILK);
    c.rect(x + 4, top, 33, 12, roof);
    c.rect(x + 5, top, 31, 3, Color::rgb(255, 216, 150));
    c.rect(x + 4, top + 10, 33, 3, INK);
    for row in (top + 15..y + 34).step_by(7) {
        for col in [9, 17, 25] {
            c.rect(x + col, row, 5, 4, PANEL);
        }
    }
    c.rect(x + 17, y + 30, 6, 8, INK);
    match t {
        Tile::Shop => {
            for k in 0..6 {
                c.rect(
                    x + 5 + k * 5,
                    y + 24,
                    5,
                    5,
                    if k % 2 == 0 { BLUE } else { MILK },
                );
            }
        }
        Tile::Works => {
            for col in [11, 23] {
                c.rect(x + col, y + 3, 6, 17, INK);
                c.rect(x + col, y + 6, 6, 4, RED);
            }
        }
        Tile::Power => {
            c.rect(x + 10, y + 5, 22, 17, INK);
            for col in [12, 19, 26] {
                c.rect(x + col, y + 7, 5, 13, BLUE);
            }
            c.rect(x + 11, y + 13, 20, 2, MILK);
        }
        _ => {}
    }
}

fn road(c: &mut Canvas, city: &City, i: usize, j: usize, x: i32, y: i32, phase: i32) {
    let asphalt = Color::rgb(61, 74, 81);
    let edge = Color::rgb(207, 200, 163);
    c.rect(x + 9, y + 9, 26, 26, edge);
    for (a, b) in neighbors(i, j) {
        if city.tiles[b][a] != Tile::Road {
            continue;
        }
        if a != i {
            c.rect(if a < i { x } else { x + 22 }, y + 9, 22, 26, edge);
        } else {
            c.rect(x + 9, if b < j { y } else { y + 22 }, 26, 22, edge);
        }
    }
    c.rect(x + 12, y + 12, 20, 20, asphalt);
    for (a, b) in neighbors(i, j) {
        if city.tiles[b][a] != Tile::Road {
            continue;
        }
        if a != i {
            let left = if a < i { x } else { x + 22 };
            c.rect(left, y + 12, 22, 20, asphalt);
            c.rect(left + 6, y + 21, 9, 2, GOLD);
            if a > i && (i + 2 * j) % 4 == 0 {
                c.rect(x + phase, y + 25, 10, 5, RED);
                c.rect(x + phase + 3, y + 25, 4, 5, MILK);
            }
        } else {
            let top = if b < j { y } else { y + 22 };
            c.rect(x + 12, top, 20, 22, asphalt);
            c.rect(x + 21, top + 6, 2, 9, GOLD);
        }
    }
    if (i, j) == (0, 5) {
        c.rect(x, y + 12, 22, 20, asphalt);
        c.rect(x + 3, y + 19, 13, 5, MINT);
    }
}

impl Screen {
    pub fn new() -> Result<Self> {
        Ok(Self {
            canvas: Canvas::new(1120, 720)?,
            font: Font::decode(FONT)?,
        })
    }
    fn text(&mut self, s: &str, x: i32, y: i32, color: Color) {
        self.font.draw(&mut self.canvas, s, x, y, 2, color);
    }
    fn map(&mut self, t: &Town, s: &Stats) {
        let c = &mut self.canvas;
        let phase = ((t.elapsed / 45_000_000) % 33) as i32;
        for (j, row) in t.city.tiles.iter().enumerate() {
            for (i, &tile) in row.iter().enumerate() {
                let (x, y) = (24 + i as i32 * 44, 94 + j as i32 * 44);
                let seed = (i * 127 + j * 73 + i * j * 23) % 97;
                let water = river(i, j);
                if water {
                    c.rect(x, y, 44, 44, Color::rgb(45, 150, 178));
                    for k in 0..3 {
                        let u = (phase + 13 * k + seed as i32) % 29;
                        c.rect(x + u, y + 6 + k * 13, 12, 2, Color::rgb(110, 208, 211));
                    }
                } else {
                    c.rect(x, y, 44, 44, Color::rgb(132, 182, 117));
                    c.rect(x, y, 43, 43, Color::rgb(157 + (seed % 9) as u8, 199, 128));
                    c.rect(
                        x + 6 + seed as i32 % 29,
                        y + 7,
                        4,
                        2,
                        Color::rgb(202, 221, 139),
                    );
                }
                match tile {
                    Tile::Clear => {
                        if !water && seed < 35 {
                            tree(c, x + 12 + seed as i32 % 19, y + 23);
                        }
                    }
                    Tile::Road => road(c, &t.city, i, j, x, y, phase),
                    Tile::Park => {
                        c.rect(x + 2, y + 2, 40, 40, Color::rgb(72, 168, 109));
                        c.rect(x + 19, y + 2, 6, 40, MILK);
                        c.rect(x + 2, y + 19, 40, 6, MILK);
                        tree(c, x + 11, y + 15);
                        tree(c, x + 32, y + 33);
                        c.disk(x + 22, y + 22, 6, MILK);
                        c.disk(x + 22, y + 22, 4, BLUE);
                    }
                    _ => building(
                        c,
                        x,
                        y,
                        tile,
                        tile == Tile::Home && t.city.population >= 100 && s.access[j][i],
                    ),
                }
                if tile != Tile::Clear && !s.access[j][i] {
                    c.disk(x + 34, y + 10, 8, RED);
                    c.rect(x + 33, y + 5, 3, 6, INK);
                    c.rect(x + 33, y + 13, 3, 2, INK);
                }
            }
        }
        let (i, j) = t.cursor;
        let (x, y) = (24 + i as i32 * 44, 94 + j as i32 * 44);
        let color = if t.city.quote(i, j, TOOLS[t.tool]).is_ok() {
            MILK
        } else {
            RED
        };
        for n in [0, 41] {
            c.rect(x + n, y, 3, 44, color);
            c.rect(x, y + n, 44, 3, color);
        }
    }
    pub fn draw(&mut self, t: &Town) {
        let city = &t.city;
        let s = city.stats();
        self.canvas.clear(INK);
        self.map(t, &s);
        self.canvas.rect(0, 0, 1120, 74, PANEL);
        self.font
            .draw(&mut self.canvas, "TIDEWICK", 24, 23, 4, MILK);
        for (x, label, value, color) in [
            (256, "RESIDENTS", format!("{} / 240", city.population), MINT),
            (454, "CASH", city.cash.to_string(), GOLD),
            (
                616,
                "MONTHLY",
                format!("{:+}", s.balance),
                if s.balance < 0 { RED } else { MINT },
            ),
            (772, "MONTH", city.date.to_string(), MILK),
            (
                932,
                "SPEED",
                if t.paused {
                    "PAUSED"
                } else if t.fast {
                    "4X"
                } else {
                    "1X"
                }
                .into(),
                BLUE,
            ),
        ] {
            self.text(label, x, 13, MILK);
            self.text(&value, x, 40, color);
        }
        self.canvas
            .rect(0, 72, (1120 * t.elapsed / super::MONTH) as u32, 3, GOLD);
        for (k, tool) in TOOLS.into_iter().enumerate() {
            let y = 94 + 44 * k as i32;
            let selected = t.tool == k;
            let color = if selected { INK } else { MILK };
            self.canvas
                .rect(840, y, 256, 39, if selected { COLORS[k] } else { PANEL });
            self.canvas.rect(840, y, 7, 39, COLORS[k]);
            self.text(LABELS[k], 862, y + 12, color);
            self.text(&tool.price().to_string(), 1040, y + 12, color);
        }
        self.text("GROWTH LIMITS", 840, 419, GOLD);
        for (n, (label, value)) in [
            ("HOUSING", s.beds),
            ("JOBS", s.jobs),
            ("SHOPS", s.retail),
            ("PARKS", s.leisure),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 451 + n as i32 * 34;
            self.text(label, 840, y, MILK);
            self.text(
                &value.to_string(),
                1030,
                y,
                if value <= s.capacity { GOLD } else { MINT },
            );
            self.canvas.rect(840, y + 20, 256, 4, PANEL);
            self.canvas.rect(
                840,
                y + 20,
                (value.min(GOAL) * 256 / GOAL).unsigned_abs(),
                4,
                MINT,
            );
        }
        self.text(
            &format!("POWER  {} / {}", s.demand, s.power),
            840,
            596,
            if s.demand > s.power { RED } else { BLUE },
        );
        let (x, y) = t.cursor;
        let hint = match TOOLS[t.tool] {
            Tile::Road => "LINK TO WEST GATE   BRIDGE 40",
            Tile::Home => "24 RESIDENTS   1 POWER",
            Tile::Shop => "20 JOBS   SERVES 80   1 POWER",
            Tile::Works => "40 JOBS   1 POWER",
            Tile::Power => "12 POWER   COSTS 8 PER MONTH",
            Tile::Park => "SERVES 80   COSTS 3 PER MONTH",
            Tile::Clear => "REMOVE ONE TILE   NO REFUND",
        };
        self.text(
            t.notice.unwrap_or(hint),
            24,
            644,
            if t.notice.is_some() { RED } else { GOLD },
        );
        let advice = if s.demand > s.power {
            "BUILD POWER"
        } else if city.tiles.iter().enumerate().any(|(j, row)| {
            row.iter()
                .enumerate()
                .any(|(i, &a)| a != Tile::Clear && !s.access[j][i])
        }) {
            "CONNECT RED SITES"
        } else if river(x, y) {
            "ROAD BUILDS BRIDGE"
        } else if s.capacity == s.beds {
            "ADD HOMES"
        } else if s.capacity == s.jobs {
            "ADD JOBS"
        } else if s.capacity == s.retail {
            "ADD SHOPS"
        } else {
            "ADD PARKS"
        };
        self.text(&format!("CAP {}   {}", s.capacity, advice), 640, 644, MINT);
        self.text(
            "W TOOL   SPACE BUILD   P PAUSE   S SPEED   R RESTART   M SOUND   Q QUIT",
            24,
            684,
            MILK,
        );
        let overlay = match city.outcome {
            Outcome::Won => Some((
                "CITY CHARTER",
                "240 RESIDENTS AND A BALANCED BUDGET",
                "ENTER TO CONTINUE   R TO RESTART",
            )),
            Outcome::Lost => Some((
                "OUT OF FUNDS",
                "KEEP MONTHLY COSTS BELOW TAX INCOME",
                "R TO TRY AGAIN",
            )),
            _ if t.title => Some((
                "TIDEWICK",
                "GROW TO 240 AND BALANCE THE BUDGET",
                "CLICK OR ENTER TO START",
            )),
            _ if t.paused => Some(("PAUSED", "PLANNING BREAK", "P TO RESUME")),
            _ => None,
        };
        if let Some((title, subtitle, key)) = overlay {
            self.canvas.rect(105, 211, 630, 278, INK);
            self.canvas.rect(105, 211, 630, 5, GOLD);
            self.font
                .draw_centered(&mut self.canvas, title, 420, 244, 4, MINT);
            for (y, msg) in [
                (306, subtitle),
                (348, "CLICK A TOOL THEN A TILE TO BUILD"),
                (378, "LINE ROADS WITH HOMES AND JOBS"),
                (408, "RED MARKS MEAN NO ROAD ACCESS"),
                (452, key),
            ] {
                self.font.draw_centered(
                    &mut self.canvas,
                    msg,
                    420,
                    y,
                    2,
                    if y == 452 { GOLD } else { MILK },
                );
            }
        }
    }
    pub fn export(&self, path: &str) -> Result<()> {
        let mut bytes = b"P6\n1120 720\n255\n".to_vec();
        bytes.extend_from_slice(self.canvas.pixels());
        std::fs::write(path, bytes)?;
        Ok(())
    }
}

#[cfg(feature = "desktop")]
impl vonk_core::runtime::View<Town> for Screen {
    fn update(&mut self, t: &Town) -> bool {
        self.draw(t);
        true
    }
    fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }
}
