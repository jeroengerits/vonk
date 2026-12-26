#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod game;

use game::{Bonus, Game, Phase, STEP};
use vonk_core::{
    input::{Button, Key},
    render::{Canvas, Color, Rect},
    runtime::{self, Application, Event, Result},
    text::{FONT, Font},
};

const TITLE: &str = "Ricochet";
const INK: Color = Color::rgb(10, 14, 34);
const STEEL: Color = Color::rgb(42, 54, 93);
const WHITE: Color = Color::rgb(242, 248, 255);
const MINT: Color = Color::rgb(76, 248, 209);
const GOLD: Color = Color::rgb(255, 208, 92);
const MUTED: Color = Color::rgb(159, 178, 219);
const ROWS: [Color; 6] = [
    Color::rgb(255, 93, 123),
    Color::rgb(255, 144, 82),
    GOLD,
    MINT,
    Color::rgb(88, 174, 255),
    Color::rgb(175, 128, 255),
];

struct Screen {
    canvas: Canvas,
    font: Font,
    #[cfg(feature = "sprites")]
    texture: vonk_core::render::Texture,
    #[cfg(feature = "debug-tools")]
    history: vonk_core::debug::Metrics,
}

impl Screen {
    fn label(&mut self, text: &str, cx: i32, y: i32, size: u32, color: Color) {
        let half = (self.font.measure(text, size).0 / 2) as i32;
        self.font
            .draw(&mut self.canvas, text, cx - half, y, size, color);
    }

    fn bar(&mut self, x: i32, y: i32, w: u32, h: u32, ink: Color) {
        self.canvas.cut_rect(Rect::new(x, y + 3, w, h), 3, STEEL);
        self.canvas.cut_rect(Rect::new(x, y, w, h), 3, ink);
        self.canvas.fill(Rect::new(x + 4, y + 2, w - 8, 1), WHITE);
    }

    fn draw(&mut self, g: &Game) {
        #[cfg(feature = "debug-tools")]
        let start = std::time::Instant::now();
        self.canvas.clear(INK);
        #[cfg(feature = "sprites")]
        self.background(g);
        #[cfg(not(feature = "sprites"))]
        for y in (68..456).step_by(16) {
            for x in (32..620).step_by(16) {
                self.canvas.fill(Rect::new(x, y, 1, 1), STEEL);
            }
        }
        for x in [14, 620] {
            self.canvas.fill(Rect::new(x, 52, 6, 400), STEEL);
            for y in (66..452).step_by(48) {
                self.canvas.fill(Rect::new(x + 2, y, 2, 12), MINT);
            }
        }
        self.canvas.fill(Rect::new(14, 52, 612, 4), STEEL);
        static LOGO: std::sync::LazyLock<String> =
            std::sync::LazyLock::new(|| TITLE.to_ascii_uppercase());
        self.label(&LOGO, 96, 15, 3, MINT);
        self.label("SCORE", 275, 9, 1, MUTED);
        self.label(&format!("{:06}", g.score), 275, 24, 2, WHITE);
        self.label("STAGE", 424, 9, 1, MUTED);
        self.label(&format!("{} / 3", g.stage), 424, 24, 2, WHITE);
        self.label("LIVES", 561, 9, 1, MUTED);
        for i in 0..3 {
            self.canvas.diamond(
                541 + 20 * i,
                31,
                6,
                if i < i32::from(g.lives) { GOLD } else { STEEL },
            );
        }
        for b in &g.bricks {
            self.bar(b.x, b.y, 54, 18, ROWS[b.row]);
            if let Some(kind) = b.bonus {
                self.label(symbol(kind), b.x + 27, b.y + 6, 1, INK);
            }
        }
        let bx = g.bumper.round() as i32;
        self.bar(bx - 38, 246, 76, 12, MUTED);
        for dx in (-24..=24).step_by(8) {
            for k in 0..6 {
                self.canvas.fill(Rect::new(bx + dx - k, 250 + k, 3, 1), INK);
            }
        }
        for &(p, kind) in &g.drops {
            let (x, y) = (p.x.round() as i32, p.y.round() as i32);
            self.canvas
                .diamond(x, y, 10, if kind == Bonus::Wide { MINT } else { GOLD });
            self.label(symbol(kind), x, y - 3, 1, INK);
        }
        if g.shield {
            self.canvas.fill(Rect::new(20, 464, 600, 3), GOLD);
        }
        let px = g.paddle.round() as i32;
        let half = g.half_width() as i32;
        self.bar(px - half, 432, 2 * half.unsigned_abs(), 10, MINT);
        for x in [px - half + 5, px + half - 12] {
            self.canvas.fill(Rect::new(x, 435, 7, 5), INK);
        }
        if g.wide > 0 {
            self.canvas
                .fill(Rect::new(px - half, 447, g.wide * 152 / 1200, 2), MINT);
        }
        for (i, p) in g.trail.iter().enumerate().rev() {
            self.canvas.diamond(
                p.x as i32,
                p.y as i32,
                4 - i as u32 / 2,
                if i < 3 { MINT } else { STEEL },
            );
        }
        #[cfg(feature = "ecs")]
        for (_, (p, life)) in g.sparks.query::<(vonk_math::Point2, u8)>() {
            self.canvas
                .diamond(p.x as i32, p.y as i32, u32::from(*life) / 8, GOLD);
        }
        #[cfg(feature = "sprites")]
        {
            use vonk_core::{
                animation::{Mode, frame},
                render::Atlas,
            };
            let atlas = Atlas::new(
                &self.texture,
                &[Rect::new(0, 0, 4, 4), Rect::new(4, 0, 4, 4)],
            )
            .expect("two ball frames");
            let index = frame(g.ticks, 8, 2, Mode::Repeat);
            self.canvas.blit(
                atlas.frame(index as usize).expect("bounded animation"),
                Rect::new(
                    g.ball.x.round() as i32 - 4,
                    g.ball.y.round() as i32 - 4,
                    8,
                    8,
                ),
            );
        }
        #[cfg(not(feature = "sprites"))]
        self.canvas.cut_rect(
            Rect::new(
                g.ball.x.round() as i32 - 4,
                g.ball.y.round() as i32 - 4,
                8,
                8,
            ),
            2,
            WHITE,
        );
        #[cfg(feature = "debug-tools")]
        self.inspect(g);
        let message = match g.phase {
            Phase::Ready => Some(("SPACE TO LAUNCH", "MOVE WITH ARROWS OR MOUSE")),
            Phase::Paused => Some(("PAUSED", "P TO RESUME")),
            Phase::Won => Some(("ALL CLEAR", "SPACE TO PLAY AGAIN")),
            Phase::Lost => Some(("GAME OVER", "SPACE TO RETRY")),
            Phase::Playing => None,
        };
        if let Some((title, hint)) = message {
            self.canvas
                .cut_rect(Rect::new(166, 293, 308, 73), 10, STEEL);
            self.canvas.cut_rect(Rect::new(168, 295, 304, 69), 9, INK);
            self.label(title, 320, 307, 3, WHITE);
            self.label(hint, 320, 343, 1, MINT);
        }
        self.label("W WIDE    S SHIELD", 105, 455, 1, MUTED);
        self.label("P PAUSE    Q QUIT", 530, 455, 1, MUTED);
        self.label(
            if g.muted() {
                "M SOUND OFF"
            } else {
                "M SOUND ON"
            },
            320,
            455,
            1,
            MUTED,
        );
        #[cfg(feature = "debug-tools")]
        {
            let mut sample = g.sample;
            sample.draw = start.elapsed().as_nanos() as u64;
            self.history.push(sample);
            if g.tools.overlay {
                vonk_core::debug::overlay(
                    &mut self.canvas,
                    &self.font,
                    &self.history,
                    g.tools.paused() || g.phase == Phase::Paused,
                );
            }
        }
    }

    #[cfg(feature = "sprites")]
    fn background(&mut self, g: &Game) {
        use vonk_core::render::{Camera, Paint, Scene};
        let camera = Camera::new(
            Rect::new(20, 56, 600, 396),
            [320. + (g.ticks / 4 % 16) as f64, 254.],
            1.,
            0.,
        )
        .expect("fixed viewport");
        let mut scene = Scene::default();
        for y in (68..456).step_by(16) {
            for x in (32..640).step_by(16) {
                scene.push(0, Rect::new(x, y, 1, 1), Paint::Solid(STEEL));
            }
        }
        scene.draw(&mut self.canvas, camera);
    }
    #[cfg(feature = "debug-tools")]
    fn inspect(&mut self, g: &Game) {
        use vonk_core::{
            debug::{DrawList, Shape},
            render::Camera,
        };
        let mut list = DrawList::new(256);
        if g.tools.spatial {
            for &(x, y) in &g.candidates {
                list.push(
                    Shape::Bounds([x as f64, y as f64], [(x + 54) as f64, (y + 18) as f64]),
                    GOLD,
                );
            }
        }
        if g.tools.collisions {
            let (x, y) = (f64::from(g.ball.x), f64::from(g.ball.y));
            list.push(Shape::Bounds([x - 4., y - 4.], [x + 4., y + 4.]), GOLD);
            let (p, r) = (f64::from(g.paddle), f64::from(g.half_width()));
            list.push(Shape::Bounds([p - r, 432.], [p + r, 442.]), WHITE);
            if let Some((point, n)) = g.contact {
                let p = [f64::from(point.x), f64::from(point.y)];
                list.push(Shape::Marker(p), GOLD);
                list.push(
                    Shape::Line(
                        p,
                        [p[0] + f64::from(n.x) * 24., p[1] + f64::from(n.y) * 24.],
                    ),
                    WHITE,
                );
            }
        }
        list.draw(
            &mut self.canvas,
            Camera::new(Rect::new(0, 0, 640, 480), [320., 240.], 1., 0.).expect("fixed viewport"),
        );
    }
}

fn symbol(kind: Bonus) -> &'static str {
    match kind {
        Bonus::Wide => "W",
        Bonus::Shield => "S",
    }
}

#[cfg(feature = "desktop")]
impl runtime::View<Game> for Screen {
    fn update(&mut self, g: &Game) -> bool {
        self.draw(g);
        true
    }
    fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }
}

fn main() -> Result<()> {
    let smoke = std::env::args().nth(1).as_deref() == Some("--smoke");
    let mut game = Game::new()?;
    let mut screen = Screen {
        canvas: Canvas::new(640, 480)?,
        font: Font::decode(FONT)?,
        #[cfg(feature = "debug-tools")]
        history: vonk_core::debug::Metrics::new(320),
        #[cfg(feature = "sprites")]
        texture: {
            let bytes = (0..4)
                .flat_map(|y| {
                    (0..8).flat_map(move |x| {
                        let edge = matches!(x % 4, 0 | 3) && matches!(y, 0 | 3);
                        if edge {
                            [0; 4]
                        } else if x == 1 || x == 6 {
                            [76, 248, 209, 255]
                        } else {
                            [242, 248, 255, 255]
                        }
                    })
                })
                .collect();
            vonk_core::render::Texture::new(8, 4, bytes).ok_or("invalid ball texture")?
        },
    };
    screen.draw(&game);
    if smoke {
        #[cfg(not(feature = "sprites"))]
        if vonk_checksum::crc32c(0, screen.canvas.pixels()) != 0x9d71_d99f {
            return Err("initial RGB frame changed".into());
        }
        runtime::advance(&mut game, [Event::Button(Button::Key(Key::Space), true)], 0)?;
        for _ in 0..180 {
            runtime::advance(&mut game, [], STEP)?;
            if game.score > 0 {
                break;
            }
        }
        if game.score == 0 {
            return Err("serve missed the brick field".into());
        }
        screen.draw(&game);
        println!(
            "{TITLE}: score {}, {} bricks left, {} RGB bytes",
            game.score,
            game.bricks.len(),
            screen.canvas.pixels().len()
        );
    }
    #[cfg(feature = "desktop")]
    {
        let mut window = vonk_core::window::Window::new(TITLE, 640, 480)?;
        runtime::run(
            &mut window,
            &mut game,
            &mut screen,
            std::time::Duration::from_nanos(STEP),
            smoke.then_some(3),
        )?;
    }
    #[cfg(not(feature = "desktop"))]
    if !smoke {
        return Err("enable desktop to play or pass --smoke".into());
    }
    Ok(())
}
