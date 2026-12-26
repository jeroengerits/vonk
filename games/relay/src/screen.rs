use super::{Game, MODES, Phase, Result, View};
use crate::court::{BOTTOM, FACE, HALF, R, TOP, U};
use vonk_core::{
    render::{Canvas, Color, Rect},
    text::{FONT, Font},
};

const INK: Color = Color::rgb(10, 11, 30);
const GRID: Color = Color::rgb(30, 31, 62);
const LINE: Color = Color::rgb(64, 65, 112);
const ICE: Color = Color::rgb(73, 245, 222);
const HOT: Color = Color::rgb(255, 97, 135);
const GOLD: Color = Color::rgb(255, 214, 106);
const WHITE: Color = Color::rgb(244, 242, 255);
const GREY: Color = Color::rgb(159, 165, 208);

pub struct Screen {
    canvas: Canvas,
    font: Font,
}
impl Screen {
    pub fn new() -> Result<Self> {
        Ok(Self {
            canvas: Canvas::new(800, 480)?,
            font: Font::decode(FONT)?,
        })
    }
    fn label(&mut self, x: i32, y: i32, text: &str, scale: u32, c: Color) {
        self.font
            .draw_centered(&mut self.canvas, text, x, y, scale, c);
    }
    fn menu(&mut self, g: &Game) {
        for i in 0..12 {
            let d = i * 8;
            self.canvas.rect(68 + d, 92 - d / 2, 4, 43, ICE);
            self.canvas.rect(728 - d, 92 - d / 2, 4, 43, HOT);
        }
        self.label(400, 29, "V O N K   /   A R C A D E", 2, GOLD);
        self.label(400, 69, "NIGHT RELAY", 7, LINE);
        self.label(400, 64, "NIGHT RELAY", 7, WHITE);
        self.label(
            400,
            129,
            "DEFEND YOUR LINE   /   AIM WITH THE EDGE",
            2,
            GREY,
        );
        let rows = [
            "PLAY".to_owned(),
            format!("<  {}  >", MODES[g.mode as usize]),
            format!("<  FIRST TO {}  >", g.goal),
            format!(
                "<  SOUND {}  >",
                if g.controls.lifecycle.muted() { "OFF" } else { "ON" }
            ),
            "CONTINUE".into(),
            "REPLAY".into(),
            "QUIT".into(),
        ];
        for (i, text) in rows.iter().enumerate() {
            let y = 173 + i as i32 * 34;
            let disabled = matches!(i, 4 | 5) && g.tape.frames.is_empty();
            let color = if i == g.cursor {
                self.canvas.cut_rect(
                    Rect::new(225, y - 8, 350, 29),
                    6,
                    if disabled { GREY } else { ICE },
                );
                INK
            } else if disabled {
                LINE
            } else {
                WHITE
            };
            self.label(400, y, text, 2, color);
        }
        self.label(400, 428, "ARROWS / D-PAD    ENTER / A TO SELECT", 2, GOLD);
        self.label(
            400,
            458,
            "P1  W S     P2  UP DOWN     F11  FULLSCREEN",
            1,
            GREY,
        );
    }
    fn arena(&mut self, g: &Game) {
        let court = &g.court;
        self.canvas.rect(0, TOP - 4, 800, 4, LINE);
        self.canvas.rect(0, BOTTOM, 800, 4, LINE);
        for y in (TOP + 6..BOTTOM).step_by(20) {
            self.canvas.rect(398, y, 4, 9, LINE);
        }
        for (i, c) in [ICE, HOT].into_iter().enumerate() {
            let side = i as i32;
            let x = if i == 0 { FACE - 13 } else { 800 - FACE };
            let y = court.pads[i] / U - HALF;
            self.canvas
                .rect(x - 4, y - 4, 21, (HALF * 2 + 8) as u32, LINE);
            self.canvas.rect(x, y, 13, (HALF * 2) as u32, c);
            self.canvas.rect(x + 5, y + 5, 3, 14, WHITE);
            self.label(310 + side * 180, 16, &court.score[i].to_string(), 6, c);
            self.label(
                110 + side * 580,
                29,
                if i == 0 {
                    "01 / W S"
                } else if g.tape.mode == 3 {
                    "02 / ARROWS"
                } else {
                    MODES[g.tape.mode as usize]
                },
                2,
                c,
            );
        }
        self.label(400, 19, "FIRST TO", 1, GREY);
        self.label(400, 34, &g.tape.goal.to_string(), 3, GOLD);
        for (i, &[x, y]) in g.trail.iter().enumerate().rev() {
            self.canvas.diamond(
                x / U,
                y / U,
                6 - i as u32 / 2,
                if i < 3 { GOLD } else { LINE },
            );
        }
        for (p, age) in &g.sparks {
            if let Some([x, y]) = p.position(*age) {
                self.canvas
                    .rect(x, y, 3, 3, if *age < 8 { WHITE } else { GOLD });
            }
        }
        let [x, y] = court.ball.map(|p| p / U);
        self.canvas
            .cut_rect(Rect::new(x - R, y - R, 12, 12), 3, WHITE);
        self.label(
            400,
            459,
            &format!(
                "RALLY {:02}    P PAUSE    R RESTART    ESC MENU    M AUDIO",
                court.rally
            ),
            2,
            GREY,
        );
        match g.phase {
            Phase::Paused | Phase::Over => {
                self.canvas.rect(158, 183, 484, 150, LINE);
                self.canvas.rect(161, 186, 478, 144, INK);
                let paused = g.phase == Phase::Paused;
                let title = if paused {
                    "PAUSED"
                } else if court.score[0] > court.score[1] {
                    "P1 WINS"
                } else if g.tape.mode == 3 {
                    "P2 WINS"
                } else {
                    "CPU WINS"
                };
                self.label(400, 213, title, 5, GOLD);
                self.label(
                    400,
                    278,
                    if paused {
                        "ENTER RESUME   /   ESC MENU"
                    } else {
                        "R REMATCH   L REPLAY   ESC MENU"
                    },
                    2,
                    WHITE,
                );
            }
            Phase::Replay => self.label(400, 110, "REPLAY", 3, GOLD),
            Phase::Playing if court.wait > 0 => self.label(400, 186, "GET READY", 3, GOLD),
            _ => {}
        }
    }
}
impl View<Game> for Screen {
    fn update(&mut self, g: &Game) -> bool {
        self.canvas.clear(INK);
        for x in (0..800).step_by(40) {
            self.canvas.rect(x, 0, 1, 480, GRID);
        }
        for y in (0..480).step_by(40) {
            self.canvas.rect(0, y, 800, 1, GRID);
        }
        if g.phase == Phase::Menu {
            self.menu(g);
        } else {
            self.arena(g);
        }
        true
    }
    fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }
}
