use crate::host::{Host, Impact, MENU_HEIGHT, MENU_WIDTH, MENU_X, Result, Screen};
use emberfall::Game;
use vonk_core::{
    render::{Canvas, Color, Rect},
    text::{FONT, Font},
};

pub const TITLE: &str = "Emberfall";
static LOGO: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| TITLE.to_ascii_uppercase());
pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 480;
const COAL: Color = Color::rgb(18, 15, 29);
const GOLD: Color = Color::rgb(255, 190, 81);
const IVORY: Color = Color::rgb(255, 239, 205);
const ASH: Color = Color::rgb(207, 183, 190);
const COPPER: Color = Color::rgb(193, 81, 49);
const FIRE: Color = Color::rgb(255, 117, 55);
const OXIDE: Color = Color::rgb(116, 56, 59);
const BRICK: Color = Color::rgb(58, 36, 52);
const NIGHT: Color = Color::rgb(12, 12, 25);
const PITCH: i32 = 26;
const X: i32 = 203;
const Y: i32 = 24;
const TILE: [(Color, Color); 6] = [
    (GOLD, Color::rgb(177, 81, 31)),
    (Color::rgb(100, 211, 191), Color::rgb(37, 105, 121)),
    (Color::rgb(243, 98, 101), Color::rgb(148, 48, 71)),
    (FIRE, Color::rgb(157, 51, 35)),
    (Color::rgb(186, 139, 247), Color::rgb(97, 63, 154)),
    (Color::rgb(117, 175, 255), Color::rgb(53, 78, 159)),
];

#[derive(PartialEq, Eq)]
struct Scene {
    #[cfg(feature = "debug-tools")]
    overlay: bool,
    screen: Screen,
    selection: Option<usize>,
    muted: bool,
    has_save: bool,
    message: &'static str,
    best: u64,
    score: u64,
    lines: u32,
    board: [[u8; 9]; 16],
    falling: [(i32, i32, u8); 5],
    next: u8,
    title_phase: i32,
    impact: Option<Impact>,
    progress: Option<usize>,
}

impl Scene {
    fn capture(host: &Host) -> Self {
        let game = host.game();
        let mut falling = [(0, 0, 0); 5];
        for (slot, cell) in falling.iter_mut().zip(game.active_cells()) {
            *slot = cell;
        }
        Self {
            #[cfg(feature = "debug-tools")]
            overlay: host.tools.overlay || host.tools.paused(),
            screen: host.screen(),
            selection: host.selected(),
            muted: host.muted(),
            has_save: host.has_save(),
            message: host.message(),
            best: host.best(),
            score: game.score(),
            lines: game.lines(),
            board: *game.board(),
            falling,
            next: game.preview_cells().next().map_or(0, |c| c.2),
            title_phase: host.title_phase(),
            impact: host.impact().map(|mut effect| {
                effect.age = vonk_core::animation::frame(
                    u64::from(effect.age),
                    3,
                    7,
                    vonk_core::animation::Mode::Once,
                ) as u8;
                effect
            }),
            progress: host.replay_progress(),
        }
    }
}

pub struct View {
    #[cfg(feature = "debug-tools")]
    history: vonk_core::debug::Metrics,
    #[cfg(feature = "sprites")]
    tiles: vonk_core::render::Texture,
    canvas: Canvas,
    font: Font,
    last: Option<Scene>,
    digits: String,
}

impl View {
    /// Prepares the canvas, bitmap font and optional sprite sheet for rendering.
    ///
    /// # Errors
    /// Fails if canvas creation, font decoding or sprite sheet setup fails.
    pub fn new() -> Result<Self> {
        Ok(Self {
            #[cfg(feature = "debug-tools")]
            history: vonk_core::debug::Metrics::new(320),
            #[cfg(feature = "sprites")]
            tiles: Self::tile_sheet()?,
            canvas: Canvas::new(WIDTH, HEIGHT)?,
            font: Font::decode(FONT)?,
            last: None,
            digits: String::with_capacity(24),
        })
    }

    fn text(&mut self, text: &str, x: i32, y: i32, scale: u32, color: Color) {
        self.font.draw(&mut self.canvas, text, x, y, scale, color);
    }

    fn centered(&mut self, text: &str, center: i32, y: i32, scale: u32, color: Color) {
        self.font
            .draw_centered(&mut self.canvas, text, center, y, scale, color);
    }

    fn number(&mut self, value: impl std::fmt::Display, cx: i32, y: i32, scale: u32, color: Color) {
        use std::fmt::Write;
        self.digits.clear();
        let _ = write!(self.digits, "{value}");
        let scale = scale.min(27 / self.digits.len() as u32).max(1);
        self.font
            .draw_centered(&mut self.canvas, &self.digits, cx, y, scale, color);
    }

    fn diamond(&mut self, x: i32, y: i32, r: u32, ink: Color) {
        self.canvas.diamond(x, y, r, ink);
    }

    fn line(&mut self, cx: i32, y: i32) {
        self.canvas.rect(cx - 68, y, 136, 1, OXIDE);
        self.diamond(cx, y, 4, COPPER);
        self.diamond(cx, y, 2, GOLD);
    }

    fn pine(&mut self, x: i32, y: i32, size: i32, ink: Color) {
        self.canvas.rect(
            x - size / 2,
            y + 4 * size,
            size.cast_unsigned(),
            (12 * size).cast_unsigned(),
            ink,
        );
        for layer in 0..4 {
            for row in 0..=layer + 3 {
                let half = (row * size + 1) / 2;
                self.canvas.rect(
                    x - half,
                    y + (layer * 2 + row) * size,
                    (2 * half + 1).cast_unsigned(),
                    size.cast_unsigned(),
                    ink,
                );
            }
        }
    }

    fn sunset(&mut self) {
        let bands = [
            (0, Color::rgb(26, 19, 44)),
            (32, Color::rgb(41, 25, 55)),
            (68, Color::rgb(63, 33, 64)),
            (96, Color::rgb(96, 42, 69)),
            (124, Color::rgb(148, 54, 68)),
            (144, Color::rgb(209, 74, 56)),
            (164, FIRE),
            (184, GOLD),
        ];
        for (i, &(y, ink)) in bands.iter().enumerate() {
            let bottom = bands.get(i + 1).map_or(268, |b| b.0);
            self.canvas
                .rect(0, y, WIDTH, (bottom - y).cast_unsigned(), ink);
        }
        for i in 0..54 {
            let x = (97 * i + 21) % 640;
            let y = (41 * i * i + 17) % 128;
            self.diamond(
                x,
                y,
                u32::from(i % 7 == 0),
                if i % 3 == 0 { GOLD } else { ASH },
            );
        }
        for (x, y, w) in [
            (0, 136, 68),
            (81, 151, 87),
            (185, 161, 46),
            (417, 146, 78),
            (509, 151, 44),
            (552, 132, 88),
        ] {
            self.canvas.rect(x, y, w, 4, COPPER);
            self.canvas.rect(x + 12, y - 4, w / 2, 4, COPPER);
        }
        for dy in (-36_i32..=36).step_by(2) {
            let half = (36 * 36 - dy * dy).isqrt();
            self.canvas.rect(
                430 - half,
                172 + dy,
                (2 * half).cast_unsigned(),
                2,
                Color::rgb(255, 215, 119),
            );
        }
    }

    fn mountain(&mut self) {
        for i in 0..160_i32 {
            let x = i * 4;
            let d = (i - 80).abs();
            let ridge = 147 + (i * 13 % 47 - 24).abs() / 4 + (i % 37 - 18).abs() * 3;
            self.canvas.rect(x, ridge, 4, 115, Color::rgb(159, 58, 64));
            let slope = 150 + (d - 4).max(0) * 2 + (i * 7 % 4) * 2;
            self.canvas.rect(x, slope, 4, 116, Color::rgb(83, 37, 61));
            let peak = 154 + (d - 5).max(0) * 3 + (i * 7 % 5);
            self.canvas.rect(x, peak, 4, 108, BRICK);
            let bank = 248 - d + ((i * 11) % 7);
            self.canvas.rect(x, bank, 4, 190, Color::rgb(42, 25, 46));
            self.canvas.rect(x, 244 - d / 2 + (i * 5 % 9), 4, 280, COAL);
        }
        let bends = [0, -1, -1, 0, 1, 1, 2, 2, 1, 0, -1, -1, -2, -2, -2, -1, 0];
        for (j, bend) in (0..).zip(bends) {
            let y = 154 + j * 3;
            for (x, w) in [
                (315 + bend * 3, 7),
                (302 - j * 2 - bend, 3),
                (333 + j * 2 + bend, 4),
            ] {
                self.canvas.rect(x - 2, y, w + 4, 3, COPPER);
                self.canvas
                    .rect(x, y, w, 3, if j < 5 { GOLD } else { FIRE });
            }
        }
        self.canvas.rect(296, 152, 52, 4, GOLD);
        self.canvas.rect(304, 150, 34, 3, IVORY);
    }

    fn forest(&mut self) {
        self.canvas.rect(0, 222, WIDTH, HEIGHT - 222, COAL);
        for i in 0..39_i32 {
            let x = (i * 79) % 640;
            let edge = (320 - x).abs();
            let size = 2 + i % 4;
            self.pine(x, 247 - edge / 5 - size * 10, size, COAL);
        }
        for (x, y, s) in [
            (0, 109, 14),
            (51, 151, 11),
            (99, 204, 8),
            (608, 126, 14),
            (551, 199, 9),
            (494, 227, 6),
            (143, 233, 6),
        ] {
            self.pine(x, y, s, NIGHT);
        }
        for i in 0..160_i32 {
            let x = i * 4;
            let bank = 277 - (i - 80).abs() / 2 + i * 11 % 7;
            self.canvas.rect(x, bank, 4, HEIGHT, NIGHT);
        }
    }

    fn title(&mut self, phase: i32) {
        self.sunset();
        self.mountain();
        self.forest();
        for i in 0..48 {
            let x = (i * 137 + 23) % 640;
            let ember = vonk_core::particle::Particle {
                origin: [x, 426],
                velocity: [0, -1],
                lifetime: 240,
            };
            let Some([x, y]) = ember.repeating(
                (phase * (1 + i % 3)).cast_unsigned().into(),
                (i * 37).cast_unsigned(),
            ) else {
                continue;
            };
            if (191..449).contains(&x) {
                continue;
            }
            self.canvas.rect(
                x,
                y,
                2,
                if i % 3 == 0 { 5 } else { 2 },
                if i % 4 == 0 { GOLD } else { COPPER },
            );
        }
        for i in 0..16 {
            let rise = (i * 19 + phase) % 30;
            self.canvas.rect(
                297 + i * 3 + (rise / 4) * (i % 3 - 1),
                150 - rise,
                2,
                3,
                IVORY,
            );
        }
        self.logo();
        self.centered("FILL THE ROWS. FEED THE FIRE.", 320, 229, 2, IVORY);
    }

    fn logo(&mut self) {
        let word = LOGO.as_str();
        for (dx, dy, ink) in [
            (-4, 0, NIGHT),
            (4, 0, NIGHT),
            (-4, 10, NIGHT),
            (4, 10, NIGHT),
            (0, -4, NIGHT),
            (0, 14, NIGHT),
            (0, 10, OXIDE),
            (0, 6, COPPER),
        ] {
            self.centered(word, 320 + dx, 42 + dy, 10, ink);
        }
        for (i, ch) in word.bytes().enumerate() {
            let start = 3 + (ch - b' ') as usize * 7;
            for (row, &bits) in FONT[start..start + 7].iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) == 0 {
                        continue;
                    }
                    let x = 55 + i as i32 * 60 + col * 10;
                    let y = 42 + row as i32 * 10;
                    self.canvas.rect(
                        x,
                        y,
                        10,
                        10,
                        [
                            IVORY,
                            IVORY,
                            Color::rgb(255, 224, 153),
                            GOLD,
                            GOLD,
                            Color::rgb(255, 157, 63),
                            FIRE,
                        ][row],
                    );
                    if row == 0 || FONT[start + row - 1] & (16 >> col) == 0 {
                        self.canvas.rect(x, y, 10, 2, Color::rgb(255, 255, 225));
                    }
                }
            }
        }
    }

    fn paint_tile(canvas: &mut Canvas, x: i32, y: i32, kind: u8, lit: bool) {
        let (fill, shade) = TILE[usize::from(kind - 1)];
        canvas.fill(
            Rect::new(x + 1, y + 1, 24, 24),
            if lit { IVORY } else { shade },
        );
        canvas.fill(Rect::new(x + 3, y + 3, 20, 20), shade);
        canvas.fill(Rect::new(x + 3, y + 3, 20, 17), fill);
        canvas.fill(Rect::new(x + 4, y + 3, 17, 2), IVORY);
        canvas.fill(Rect::new(x + 3, y + 5, 2, 9), IVORY);
        canvas.diamond(x + 13, y + 12, 5, shade);
        canvas.diamond(x + 13, y + 11, if lit { 4 } else { 2 }, IVORY);
    }

    #[cfg(feature = "sprites")]
    fn tile_sheet() -> Result<vonk_core::render::Texture> {
        let width = TILE.len() as u32 * 24;
        let mut sheet = Canvas::new(width, 48)?;
        for kind in 1..=TILE.len() as u8 {
            for lit in [false, true] {
                Self::paint_tile(
                    &mut sheet,
                    i32::from(kind - 1) * 24 - 1,
                    i32::from(lit) * 24 - 1,
                    kind,
                    lit,
                );
            }
        }
        let rgba = sheet
            .pixels()
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| [r, g, b, 255])
            .collect();
        vonk_core::render::Texture::new(width, 48, rgba).ok_or_else(|| "invalid ember tiles".into())
    }

    fn ember(&mut self, x: i32, y: i32, kind: u8, lit: bool) {
        #[cfg(feature = "sprites")]
        {
            let source = Rect::new(i32::from(kind - 1) * 24, i32::from(lit) * 24, 24, 24);
            let tile =
                vonk_core::render::Sprite::new(&self.tiles, source).expect("known tile color");
            self.canvas.blit(tile, Rect::new(x + 1, y + 1, 24, 24));
        }
        #[cfg(not(feature = "sprites"))]
        Self::paint_tile(&mut self.canvas, x, y, kind, lit);
    }

    fn kiln(&mut self, game: &Game, effect: Option<Impact>) {
        let danger = game.board()[..4].iter().flatten().any(|&v| v != 0);
        let edge = if danger { FIRE } else { COPPER };
        self.canvas.rect(X - 11, Y - 10, 256, 436, BRICK);
        for x in [X - 11, X + 236] {
            for row in 0..16 {
                let y = Y + row * PITCH;
                self.canvas.rect(x, y, 9, 25, OXIDE);
                self.canvas.rect(x, y, 9, 3, edge);
                self.canvas.rect(x + 3, y + 9, 3, 4, BRICK);
            }
        }
        for y in [Y - 10, Y + 418] {
            self.canvas.rect(X - 11, y, 256, 2, edge);
            for x in [X - 7, X + 240] {
                self.diamond(x, y + 3, 5, COPPER);
                self.diamond(x, y + 3, 2, GOLD);
            }
        }
        self.canvas.rect(X - 2, Y - 2, 238, 420, NIGHT);
        for (row, cells) in game.board().iter().enumerate() {
            for (col, &kind) in cells.iter().enumerate() {
                let x = X + col as i32 * PITCH;
                let y = Y + row as i32 * PITCH;
                if kind == 0 {
                    self.canvas
                        .rect(x + 1, y + 1, 24, 24, Color::rgb(32, 26, 43));
                    self.canvas
                        .rect(x + 12, y + 12, 2, 2, Color::rgb(61, 44, 61));
                } else {
                    self.ember(x, y, kind, false);
                }
            }
        }
        let mut projected = [0_u8; 16];
        for (x, y) in game.landing_cells() {
            projected[y.cast_unsigned() as usize] += 1;
            let (x, y) = (X + x * PITCH, Y + y * PITCH);
            self.canvas.rect(x + 2, y + 2, 22, 22, GOLD);
            self.canvas.rect(x + 4, y + 4, 18, 18, BRICK);
            self.diamond(x + 13, y + 13, 2, COPPER);
        }
        for (x, y, k) in game.active_cells() {
            self.ember(X + x * PITCH, Y + y * PITCH, k, true);
        }
        for (row, count) in projected.into_iter().enumerate() {
            if count > 0
                && game.board()[row].iter().filter(|&&c| c == 0).count() == usize::from(count)
            {
                let top = Y + row as i32 * PITCH;
                for x in [X - 7, X + 240] {
                    self.diamond(x, top + 13, 6, GOLD);
                    self.diamond(x, top + 13, 3, IVORY);
                }
                self.canvas.rect(X, top, 234, 1, GOLD);
                self.canvas.rect(X, top + 25, 234, 1, GOLD);
            }
        }
        for i in 0..9 {
            let x = X + i * PITCH;
            self.canvas.rect(x + 2, Y + 421, 22, 3, FIRE);
            if let Some(e) = effect.filter(|e| e.age < 6) {
                let dy = i32::from(e.age) * (3 + i % 3);
                self.canvas.rect(x + 3, Y + 420, 20, 4, IVORY);
                if e.rows > 0 {
                    for side in [X - 16, X + 248] {
                        self.canvas.rect(side, Y + 390 - i * 42 - dy, 3, 7, GOLD);
                    }
                }
            }
        }
        if danger && !game.is_over() {
            self.centered("KILN NEARLY FULL", 320, 459, 2, GOLD);
        }
    }

    fn hud(&mut self, game: &Game, scene: &Scene) {
        let left = 96;
        let right = 544;
        self.centered(&LOGO, left, 29, 3, GOLD);
        self.line(left, 68);
        self.centered("SCORE", left, 95, 2, ASH);
        self.number(scene.score, left, 121, 4, IVORY);
        if let Some(effect) = scene.impact {
            self.number(
                format_args!("+{}", effect.points),
                left,
                173 - i32::from(effect.age) * 2,
                2,
                GOLD,
            );
            let label = match (effect.level_up, effect.rows) {
                (true, _) => "LEVEL UP!",
                (_, 0) => "",
                (_, 1) => "ROW CLEAR!",
                _ => "MULTI CLEAR!",
            };
            self.centered(label, left, 187, 2, FIRE);
        }
        self.centered("BEST", left, 222, 2, ASH);
        self.number(scene.best, left, 245, 2, IVORY);
        self.line(left, 285);
        self.centered("LEVEL", left, 313, 2, ASH);
        self.number(game.level(), left, 339, 3, GOLD);
        for i in 0..5 {
            let x = left - 62 + i * 26;
            self.canvas.rect(x, 376, 20, 7, OXIDE);
            if i < (game.lines() % 5) as i32 {
                self.canvas.rect(x, 376, 20, 7, GOLD);
            }
        }
        self.number(format_args!("{} ROWS", game.lines()), left, 400, 2, IVORY);
        self.preview(game, right);
        self.controls(scene, right);
    }

    fn preview(&mut self, game: &Game, right: i32) {
        self.centered("NEXT", right, 32, 2, ASH);
        let (w, h) = game
            .preview_cells()
            .fold((0, 0), |(w, h), (x, y, _)| (w.max(x + 1), h.max(y + 1)));
        for (x, y, k) in game.preview_cells() {
            self.ember(
                right - PITCH * w / 2 + x * PITCH,
                108 - PITCH * h / 2 + y * PITCH,
                k,
                true,
            );
        }
        self.line(right, 171);
    }

    fn controls(&mut self, scene: &Scene, right: i32) {
        if let Some(percent) = scene.progress {
            self.centered("REPLAY", right, 205, 3, GOLD);
            self.number(format_args!("{percent}%"), right, 254, 2, IVORY);
            self.canvas.rect(right - 60, 286, 120, 5, OXIDE);
            self.canvas
                .rect(right - 60, 286, (percent * 120 / 100) as u32, 5, GOLD);
            self.centered("ESC TO EXIT", right, 325, 2, IVORY);
        } else if matches!(scene.screen, Screen::Paused | Screen::Over) {
            self.centered("SCORING", right, 199, 2, GOLD);
            for (i, label) in ["5 PER CELL", "100 PER ROW", "+75 PER PAIR"]
                .iter()
                .enumerate()
            {
                self.centered(label, right, 238 + i as i32 * 28, 2, IVORY);
            }
            self.centered("CLEAR ADJACENT ROWS", right, 338, 1, ASH);
            self.centered("FOR THE PAIR BONUS", right, 352, 1, ASH);
            self.centered("X LEVEL", right, 389, 2, GOLD);
        } else {
            for (i, (key, label)) in [
                ("", "MOVE"),
                ("UP", "ROTATE"),
                ("DOWN", "LOWER"),
                ("SPACE", "DROP"),
                ("ESC", "PAUSE"),
            ]
            .iter()
            .enumerate()
            {
                let y = 198 + i as i32 * 34;
                self.canvas.rect(468, y - 5, 66, 24, BRICK);
                if key.is_empty() {
                    for direction in [-1, 1] {
                        let x = 501 + direction * 13;
                        self.canvas.rect(x - 7, y + 6, 15, 3, GOLD);
                        for offset in 0..4 {
                            let tip = x + direction * (7 - 2 * offset);
                            self.canvas.rect(tip - 1, y + 6 - offset * 2, 3, 3, GOLD);
                            self.canvas.rect(tip - 1, y + 6 + offset * 2, 3, 3, GOLD);
                        }
                    }
                } else {
                    self.centered(key, 501, y, 2, GOLD);
                }
                self.text(label, 544, y, 2, IVORY);
            }
            self.text("S SAVE     L LOAD", 487, 381, 1, ASH);
            self.centered("P  REPLAY", right, 405, 1, ASH);
        }
    }

    fn menu(&mut self, scene: &Scene) {
        let bounds = scene.screen.bounds();
        if scene.screen != Screen::Title {
            self.canvas.rect(188, 63, 264, 354, NIGHT);
            self.canvas.rect(191, 66, 258, 348, COPPER);
            self.canvas.rect(193, 68, 254, 344, COAL);
            if scene.screen == Screen::Paused {
                self.centered("PAUSED", 320, 91, 4, IVORY);
            } else {
                self.centered("GAME OVER", 320, 94, 4, FIRE);
                self.number(format_args!("SCORE {}", scene.score), 320, 147, 2, IVORY);
                self.number(format_args!("{} ROWS", scene.lines), 320, 176, 2, GOLD);
            }
        }
        for (i, &label) in scene.screen.choices().iter().enumerate() {
            let y = bounds[i].1.start;
            let selected = Some(i) == scene.selection;
            let empty = scene.screen.load_index() == Some(i) && !scene.has_save;
            let ink = if selected {
                GOLD
            } else if empty {
                COAL
            } else {
                BRICK
            };
            self.canvas
                .cut_rect(Rect::new(MENU_X, y, MENU_WIDTH, MENU_HEIGHT), 4, ink);
            if selected {
                self.canvas.rect(MENU_X + 4, y, MENU_WIDTH - 8, 3, IVORY);
                self.canvas
                    .rect(MENU_X + 4, y + 29, MENU_WIDTH - 8, 3, COPPER);
                for x in [MENU_X + 20, MENU_X + MENU_WIDTH as i32 - 21] {
                    self.diamond(x, y + 15, 4, COAL);
                }
            }
            self.centered(
                if empty { "NO SAVE" } else { label },
                320,
                y + 9,
                2,
                if selected {
                    COAL
                } else if empty {
                    ASH
                } else {
                    IVORY
                },
            );
        }
        if scene.screen == Screen::Title {
            self.number(format_args!("BEST  {}", scene.best), 320, 390, 2, GOLD);
        }
        self.centered(
            "UP / DOWN   SELECT     ENTER   CHOOSE",
            320,
            if scene.screen == Screen::Title {
                421
            } else {
                391
            },
            1,
            ASH,
        );
    }

    pub fn update(&mut self, host: &Host) -> bool {
        #[cfg(feature = "debug-tools")]
        let start = std::time::Instant::now();
        let scene = Scene::capture(host);
        #[cfg(feature = "debug-tools")]
        let refresh = scene.overlay;
        #[cfg(not(feature = "debug-tools"))]
        let refresh = false;
        if !refresh && self.last.as_ref() == Some(&scene) {
            #[cfg(feature = "debug-tools")]
            self.history.push(host.sample);
            return false;
        }
        self.canvas.clear(COAL);
        if scene.screen == Screen::Title {
            self.title(scene.title_phase);
        } else {
            self.kiln(host.game(), scene.impact);
            self.hud(host.game(), &scene);
        }
        if !scene.screen.choices().is_empty() {
            self.menu(&scene);
        }
        self.centered(
            if scene.muted {
                "M  SOUND OFF"
            } else {
                "M  SOUND ON"
            },
            96,
            457,
            1,
            ASH,
        );
        self.centered("F11  FULLSCREEN    Q  QUIT", 544, 457, 1, ASH);
        if !scene.message.is_empty() {
            self.canvas.rect(174, 451, 292, 28, NIGHT);
            self.centered(scene.message, 320, 458, 2, GOLD);
        }
        #[cfg(feature = "debug-tools")]
        {
            let mut sample = host.sample;
            sample.draw = start.elapsed().as_nanos() as u64;
            self.history.push(sample);
            if scene.overlay {
                vonk_core::debug::overlay(
                    &mut self.canvas,
                    &self.font,
                    &self.history,
                    host.tools.paused() || scene.screen == Screen::Paused,
                );
            }
        }
        self.last = Some(scene);
        true
    }

    pub fn draw(&mut self, host: &Host) -> &[u8] {
        self.update(host);
        self.pixels()
    }

    pub fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }
}
