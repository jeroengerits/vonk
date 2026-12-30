use super::{
    Workshop,
    game::{ORDERS, PARTS, Phase},
};
use std::f32::consts::TAU;
use vonk_core::{
    render::{Canvas, Color},
    runtime::Result,
    text::{FONT, Font},
};

const INK: Color = Color::rgb(13, 28, 34);
const PLATE: Color = Color::rgb(31, 55, 61);
const PAPER: Color = Color::rgb(250, 235, 201);
const BRASS: Color = Color::rgb(223, 163, 82);
const BRONZE: Color = Color::rgb(138, 85, 47);
const MINT: Color = Color::rgb(111, 232, 199);
const RUBY: Color = Color::rgb(246, 108, 97);

pub struct Screen {
    pub canvas: Canvas,
    font: Font,
}

fn point(x: i32, y: i32, r: f32, a: f32) -> (i32, i32) {
    (
        x + (r * a.cos()).round() as i32,
        y + (r * a.sin()).round() as i32,
    )
}

impl Screen {
    pub fn new() -> Result<Self> {
        Ok(Self {
            canvas: Canvas::new(1000, 640)?,
            font: Font::decode(FONT)?,
        })
    }

    fn label(&mut self, x: i32, y: i32, text: &str, size: u32, color: Color) {
        let (w, h) = self.font.measure(text, size);
        debug_assert!(x + w as i32 <= 990 && y + h as i32 <= 640, "{text}");
        self.font.draw(&mut self.canvas, text, x, y, size, color);
    }

    fn line(&mut self, x: i32, y: i32, r: i32, a: f32, c: Color) {
        for d in 0..=r {
            let (u, v) = point(x, y, d as f32, a);
            self.canvas.disk(u, v, 2, c);
        }
    }

    fn movement(&mut self, app: &Workshop) {
        let shop = &app.shop;
        let center = (226, 302);
        let (cx, cy) = center;
        self.canvas.rect(410, 281, 28, 42, BRONZE);
        for i in 0..9 {
            self.canvas.rect(416, 283 + i * 5, 21, 2, BRASS);
        }
        for (r, c) in [
            (198, BRONZE),
            (194, PAPER),
            (191, BRASS),
            (183, INK),
            (163, PLATE),
        ] {
            self.canvas.disk(cx, cy, r, c);
        }
        for i in 0..60 {
            let (x, y) = point(cx, cy, 173., TAU * i as f32 / 60.);
            self.canvas
                .disk(x, y, if i % 5 == 0 { 4 } else { 1 }, PAPER);
        }
        let beat = (app.tick / 15) as f32;
        let swing = (app.tick as f32 * TAU / 30.).cos();
        let wheels = [
            (156, 239, 67, beat * TAU / 240.),
            (273, 249, 46, -beat * TAU / 120.),
            (302, 330, 36, beat * TAU / 30.),
            (188, 378, 61, swing * 1.9),
        ];
        for (i, (x, y, r, a)) in wheels.into_iter().enumerate() {
            let metal = if i == 3 { PAPER } else { BRASS };
            if shop.phase == Phase::Bench && shop.part == i {
                self.canvas.disk(x, y, r + 10, MINT);
            }
            if i != 3 {
                let teeth = [40, 24, 15][i];
                for j in 0..teeth {
                    let (u, v) = point(x, y, r as f32, a + TAU * j as f32 / teeth as f32);
                    self.canvas.disk(u, v, 4, metal);
                }
            }
            for (radius, color) in [(r, metal), (r - 3, BRONZE), (r - 8, INK)] {
                self.canvas.disk(x, y, radius, color);
            }
            if i == 0 || i == 3 {
                for j in 0..900 {
                    let f = j as f32 / 900.;
                    let (u, v) = point(x, y, f * (r - 11) as f32, a + f * TAU * 5.);
                    self.canvas.disk(u, v, 1, metal);
                }
            }
            let arms = if i == 3 { 2 } else { 5 };
            if i != 0 {
                for j in 0..arms {
                    self.line(x, y, r - 5, a + TAU * j as f32 / arms as f32, metal);
                }
            }
            self.canvas.disk(x, y, 12, metal);
            self.canvas.disk(x, y, 7, BRONZE);
            self.canvas.disk(x, y, 4, RUBY);
            self.canvas.disk(x - 1, y - 1, 1, PAPER);
        }
        let fork = -0.46 + swing * 0.13;
        self.line(257, 354, 25, fork + TAU / 2., BRASS);
        for side in [-0.75, 0.75] {
            let (x, y) = point(257, 354, 19., fork + side);
            self.line(257, 354, 19, fork + side, BRASS);
            self.canvas.disk(x, y, 4, RUBY);
        }
        self.canvas.disk(257, 354, 5, PAPER);
        let status = if shop.phase == Phase::Bench && shop.running() {
            format!("RATE  {:+} S/DAY", shop.rate)
        } else if shop.running() {
            "RUNNING".into()
        } else {
            "STOPPED".into()
        };
        self.font.draw_centered(
            &mut self.canvas,
            &status,
            cx,
            534,
            3,
            if shop.running() { MINT } else { RUBY },
        );
    }

    pub fn draw(&mut self, app: &Workshop) {
        let g = &app.shop;
        let order = &ORDERS[g.day];
        self.canvas.clear(INK);
        self.canvas.rect(0, 0, 1000, 68, PLATE);
        self.label(26, 22, "SECOND HAND", 4, BRASS);
        self.label(
            473,
            27,
            &format!(
                "DAY {}/5    TILL ${}    SERVED {}",
                g.day + 1,
                g.cash,
                g.served
            ),
            2,
            PAPER,
        );
        self.movement(app);
        self.canvas.rect(453, 90, 528, 488, PLATE);
        self.canvas.rect(453, 90, 5, 488, BRASS);
        let mut row = |y, s: &str, n, c| self.label(478, y, s, n, c);
        if app.controls.lifecycle.paused() {
            row(260, "PAUSED", 4, BRASS);
            row(320, "P   Return to workshop", 2, PAPER);
        } else {
            match g.phase {
                Phase::Title => {
                    row(122, "THE WATCHMAKER", 4, PAPER);
                    row(190, "Five days to keep your shop.", 2, MINT);
                    row(223, "Finish with $150 after rent.", 2, PAPER);
                    row(278, "Follow the power from the spring", 2, PAPER);
                    row(304, "through the gears to the ticking", 2, PAPER);
                    row(330, "escapement and swinging balance.", 2, PAPER);
                    row(392, "Find faults. Repair. Set the rate.", 2, BRASS);
                    row(462, "ENTER   Open shop", 3, MINT);
                    row(
                        532,
                        &format!("Best closing balance   ${}", app.best),
                        2,
                        PAPER,
                    );
                }
                Phase::Orders => {
                    row(118, order.customer, 3, BRASS);
                    row(172, order.clue, 2, PAPER);
                    row(232, "LEFT / RIGHT   Choose a deadline", 2, MINT);
                    row(282, if g.rush { "RUSH" } else { "STANDARD" }, 4, PAPER);
                    row(
                        335,
                        &format!("{} turns    ${} on delivery", g.deadline(), g.fee()),
                        2,
                        BRASS,
                    );
                    row(390, "$10 per repair   /   $20 daily rent", 2, PAPER);
                    row(424, "Miss the deadline and earn $0.", 2, PAPER);
                    row(460, "Aim for at least 2 rush deliveries.", 2, PAPER);
                    row(518, "ENTER   Accept job", 3, MINT);
                }
                Phase::Bench => {
                    let p = &PARTS[g.part];
                    row(
                        110,
                        &format!("{}   /   {} TURNS", order.customer, g.turns),
                        2,
                        BRASS,
                    );
                    row(140, order.clue, 2, PAPER);
                    row(
                        184,
                        &format!("<  {}  /  {}  >", g.part + 1, p.name),
                        3,
                        MINT,
                    );
                    row(224, p.lesson, 2, PAPER);
                    row(296, g.diagnosis(), 2, BRASS);
                    row(
                        336,
                        &format!("W   Service: {}", PARTS[g.tool].service),
                        2,
                        MINT,
                    );
                    row(366, "S   Apply service   /   $10", 2, PAPER);
                    row(398, "UP faster   DOWN slower   5 s/day", 2, PAPER);
                    row(430, "ENTER deliver    L give up", 2, PAPER);
                    row(480, g.note, 2, BRASS);
                    row(536, "LEFT / RIGHT   Explore parts", 2, MINT);
                }
                Phase::Receipt => {
                    row(
                        130,
                        if g.paid > 0 {
                            "DELIVERED"
                        } else {
                            "UNFINISHED"
                        },
                        4,
                        if g.paid > 0 { MINT } else { RUBY },
                    );
                    row(190, order.customer, 2, PAPER);
                    row(242, &format!("Fee         +${}", g.paid), 3, PAPER);
                    row(282, &format!("Supplies    -${}", g.spent), 3, PAPER);
                    row(322, "Rent        -$20", 3, PAPER);
                    row(
                        383,
                        &format!("Net         {:+}", g.paid - g.spent - 20),
                        3,
                        BRASS,
                    );
                    row(446, "Closing target   $150", 2, PAPER);
                    row(514, "ENTER   Close day", 3, MINT);
                }
                Phase::Won | Phase::Lost => {
                    let won = g.phase == Phase::Won;
                    row(
                        148,
                        if won { "SHOP THRIVING" } else { "SHOP CLOSED" },
                        4,
                        if won { MINT } else { RUBY },
                    );
                    row(
                        230,
                        if won {
                            "You earned another week at the bench."
                        } else if g.cash < 10 {
                            "Too little left to buy supplies."
                        } else {
                            "You fell short of the $150 target."
                        },
                        2,
                        PAPER,
                    );
                    row(306, &format!("Watches delivered   {}", g.served), 2, PAPER);
                    row(349, &format!("Closing balance     ${}", g.cash), 2, BRASS);
                    row(392, &format!("Session best        ${}", app.best), 2, PAPER);
                    row(505, "ENTER   Try again", 3, MINT);
                }
            }
        }
        self.label(28, 602, "P  PAUSE     R  RESET WEEK     Q  QUIT", 2, PAPER);
        self.label(
            750,
            602,
            if app.controls.lifecycle.muted() {
                "M  SOUND OFF"
            } else {
                "M  SOUND ON"
            },
            2,
            MINT,
        );
    }
}

#[cfg(feature = "desktop")]
impl vonk_core::runtime::View<Workshop> for Screen {
    fn update(&mut self, app: &Workshop) -> bool {
        self.draw(app);
        true
    }
    fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }
}
