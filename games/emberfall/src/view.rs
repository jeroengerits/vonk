use crate::host::{Host, Result, Screen};
use vonk_core::{
    asset::Assets,
    render::{Canvas, Color, Rect},
    text::{FONT, Font},
};

pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 480;
const COAL: Color = Color::rgb(20, 18, 30);
const GOLD: Color = Color::rgb(255, 194, 94);
const IVORY: Color = Color::rgb(255, 235, 201);
const ASH: Color = Color::rgb(191, 171, 183);
const COPPER: Color = Color::rgb(206, 93, 56);
const FIRE: Color = Color::rgb(253, 120, 60);
const OXIDE: Color = Color::rgb(96, 54, 57);
const BRICK: Color = Color::rgb(56, 38, 51);
const PITCH: i32 = 26;
const X: i32 = 344;
const Y: i32 = 32;

pub struct View {
    canvas: Canvas,
    font: Font,
}

impl View {
    pub fn new() -> Result<Self> {
        let mut assets = Assets::new(65536);
        assets.insert("kiln", FONT)?;
        let font = Font::decode(assets.get("kiln").ok_or("missing typeface")?)?;
        Ok(Self {
            canvas: Canvas::new(WIDTH, HEIGHT)?,
            font,
        })
    }

    fn rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color) {
        self.canvas.fill(Rect::new(x, y, w, h), color);
    }

    fn text(&mut self, text: &str, x: i32, y: i32, scale: u32, color: Color) {
        self.font.draw(&mut self.canvas, text, x, y, scale, color);
    }

    fn centered(&mut self, text: &str, center: i32, y: i32, scale: u32, color: Color) {
        let width = self.font.measure(text, scale).0;
        self.text(text, center - (width / 2) as i32, y, scale, color);
    }

    fn ember(&mut self, x: i32, y: i32, kind: u8) {
        let fill = [
            FIRE,
            GOLD,
            Color::rgb(208, 77, 66),
            Color::rgb(237, 149, 86),
            Color::rgb(191, 110, 93),
        ][usize::from(kind) % 5];
        self.rect(x + 1, y + 1, 24, 24, OXIDE);
        self.rect(x + 1, y + 1, 24, 20, fill);
        self.rect(x + 2, y + 2, 21, 2, IVORY);
        self.rect(x + 1, y + 4, 2, 16, GOLD);
        self.rect(x + 9, y + 8, 7, 7, OXIDE);
        self.rect(x + 11, y + 10, 3, 3, IVORY);
    }

    fn kiln(&mut self, host: &Host) {
        let game = host.game();
        self.rect(X - 10, Y - 10, 254, 436, BRICK);
        for side in [X - 8, X + 236] {
            for row in 0..16 {
                self.rect(side, Y + row * PITCH, 6, 24, OXIDE);
                self.rect(side, Y + row * PITCH, 6, 3, COPPER);
            }
        }
        self.rect(X - 2, Y - 2, 238, 420, COAL);
        for (row, cells) in game.board().iter().enumerate() {
            for (col, &cell) in cells.iter().enumerate() {
                let x = X + col as i32 * PITCH;
                let y = Y + row as i32 * PITCH;
                if cell == 0 {
                    self.rect(x + 1, y + 1, 24, 24, Color::rgb(35, 28, 43));
                    self.rect(x + 12, y + 12, 2, 2, BRICK);
                } else {
                    self.ember(x, y, cell);
                }
            }
        }
        if !game.is_over() {
            for (x, y) in game.landing() {
                let (x, y) = (X + x * PITCH, Y + y * PITCH);
                self.rect(x + 2, y + 2, 22, 22, COPPER);
                self.rect(x + 4, y + 4, 18, 18, COAL);
            }
            for (x, y) in game.active() {
                if y >= 0 {
                    self.ember(X + x * PITCH, Y + y * PITCH, 1);
                }
            }
        }
        for i in 0..9 {
            self.rect(X + i * 26 + 2, 451, 22, 3, FIRE);
        }
    }

    fn flame(&mut self) {
        for (row, pattern) in [
            "       r   ",
            "      rr   ",
            "     rrr   ",
            "  r rror   ",
            "  rrooorr  ",
            " rrooyoorr ",
            " rooyyyor r",
            "rooyyyyoorr",
            "royywwyyyor",
            "roywwwwyyor",
            " roowwwyor ",
            "  rrooorr  ",
        ]
        .iter()
        .enumerate()
        {
            for (column, pixel) in pattern.bytes().enumerate() {
                let color = match pixel {
                    b'r' => COPPER,
                    b'o' => FIRE,
                    b'y' => GOLD,
                    b'w' => IVORY,
                    _ => continue,
                };
                self.rect(129 + column as i32 * 7, 49 + row as i32 * 7, 7, 7, color);
            }
        }
    }

    fn hud(&mut self, host: &Host) {
        let game = host.game();
        self.text("SCORE", 40, 91, 2, ASH);
        let score = game.score().to_string();
        self.text(&score, 40, 114, if score.len() > 10 { 2 } else { 4 }, IVORY);
        self.text("LEVEL", 40, 172, 2, ASH);
        self.text(&game.level().to_string(), 40, 198, 2, GOLD);
        self.text("ROWS", 170, 172, 2, ASH);
        self.text(&game.lines().to_string(), 170, 198, 2, GOLD);
        self.text("NEXT", 40, 246, 2, ASH);
        for (x, y) in game.preview() {
            self.ember(40 + x * 26, 272 + y * 26, 1);
        }
        self.text("ARROWS  MOVE", 174, 270, 1, IVORY);
        self.text("UP      ROTATE", 174, 287, 1, IVORY);
        self.text("SPACE   DROP", 174, 304, 1, IVORY);
        self.text("ESC     PAUSE", 174, 321, 1, IVORY);
        self.text("S SAVE   L LOAD", 174, 338, 1, ASH);
        self.text("P REPLAY", 174, 355, 1, ASH);
    }

    pub fn draw(&mut self, host: &Host) -> &[u8] {
        self.canvas.clear(COAL);
        for i in 0..38 {
            let x = (i * 89 + 12) % 640;
            let y = (i * i * 31 + 20) % 480;
            self.rect(x, y, 2, 3, OXIDE);
        }
        self.kiln(host);
        let screen = host.screen();
        if screen == Screen::Title {
            self.flame();
            self.centered("EMBERFALL", 168, 154, 5, OXIDE);
            self.centered("EMBERFALL", 168, 150, 5, IVORY);
            self.centered("FILL THE ROWS. FEED THE FIRE.", 168, 208, 1, GOLD);
        } else {
            self.text("EMBERFALL", 40, 35, 3, GOLD);
            match screen {
                Screen::Playing | Screen::Replay => self.hud(host),
                Screen::Paused => self.text("PAUSED", 40, 96, 4, IVORY),
                Screen::Over => {
                    self.text("GAME OVER", 40, 96, 4, IVORY);
                    self.text(&format!("SCORE {}", host.game().score()), 40, 154, 1, GOLD);
                }
                _ => {}
            }
        }
        for (index, label) in screen.choices().iter().enumerate() {
            let y = if screen == Screen::Paused { 157 } else { 244 } + index as i32 * 33;
            let selected = Some(index) == host.selected();
            if selected {
                self.rect(49, y - 7, 238, 28, GOLD);
            }
            self.centered(label, 168, y, 2, if selected { COAL } else { IVORY });
        }
        if !screen.choices().is_empty() {
            self.centered("UP DOWN  SELECT     ENTER  CHOOSE", 168, 364, 1, ASH);
        }
        self.text(&format!("BEST {}", host.best()), 40, 389, 1, IVORY);
        self.text(
            if host.muted() {
                "M  SOUND OFF"
            } else {
                "M  SOUND ON"
            },
            204,
            389,
            1,
            ASH,
        );
        let message = if screen == Screen::Replay {
            "REPLAY   ESC TO RETURN"
        } else {
            host.message()
        };
        self.text(message, 40, 412, 1, GOLD);
        self.text("F11  FULLSCREEN                 Q  QUIT", 40, 443, 1, ASH);
        self.canvas.pixels()
    }
}
