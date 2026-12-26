#![forbid(unsafe_code)]
#![doc=include_str!("../README.md")]
mod flight;

use flight::{CAPACITY, Flight, Phase, STEP};
use vonk_core::{
    input::{Button, Key},
    random::Random,
    render::{Canvas, Color, Rect},
    runtime::{self, Application, Event, Result},
    text::{FONT, Font},
};
use vonk_math::{Point2, Vector2};

const TITLE: &str = "Starbounder";
const SPACE: Color = Color::rgb(7, 11, 29);
const NAVY: Color = Color::rgb(18, 30, 58);
const LINE: Color = Color::rgb(49, 70, 106);
const PALE: Color = Color::rgb(156, 183, 216);
const WHITE: Color = Color::rgb(237, 246, 255);
const CYAN: Color = Color::rgb(76, 240, 229);
const GOLD: Color = Color::rgb(255, 191, 77);
const RED: Color = Color::rgb(255, 101, 96);

struct Display {
    canvas: Canvas,
    font: Font,
    #[cfg(feature = "debug-tools")]
    history: vonk_core::debug::Metrics,
    #[cfg(feature = "sprites")]
    fuel: vonk_core::render::Texture,
}

impl Display {
    fn rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color) {
        self.canvas.fill(Rect::new(x, y, w, h), color);
    }

    fn text(&mut self, s: &str, x: i32, y: i32, size: u32, color: Color) {
        let half = (self.font.measure(s, size).0 / 2) as i32;
        self.font
            .draw(&mut self.canvas, s, x - half, y, size, color);
    }

    fn disk(&mut self, x: i32, y: i32, r: i32, color: Color) {
        for dy in -r..=r {
            let dx = ((r * r - dy * dy) as f32).sqrt() as i32;
            self.rect(x - dx, y + dy, dx.unsigned_abs() * 2 + 1, 1, color);
        }
    }

    fn point(&mut self, p: Point2, r: u32, color: Color) {
        self.canvas
            .diamond(p.x.round() as i32, p.y.round() as i32, r, color);
    }

    fn field(&mut self, g: &Flight) {
        self.canvas.clear(SPACE);
        let mut rng = Random::new(g.seed ^ u64::from(g.sector));
        for i in 0..400 {
            let x = (rng.next_u64() % 774) as i32 + 13;
            let y = (rng.next_u64() % 422) as i32 + 63;
            if i % 29 == 0 {
                self.canvas.diamond(x, y, 2, LINE);
                self.rect(x, y, 1, 1, WHITE);
            } else {
                self.rect(x, y, 1, 1, if i % 3 == 0 { PALE } else { LINE });
            }
        }
        #[cfg(feature = "sprites")]
        {
            use vonk_core::render::{Camera, Paint, Scene};
            let camera = Camera::new(
                Rect::new(12, 60, 776, 428),
                [
                    400. + f64::from(g.pos.x - flight::START.x) * 0.1,
                    274. + f64::from(g.pos.y - flight::START.y) * 0.1,
                ],
                1.,
                0.,
            )
            .expect("fixed starfield viewport");
            let mut stars = Scene::default();
            for _ in 0..64 {
                let x = (rng.next_u64() % 880) as i32;
                let y = (rng.next_u64() % 480) as i32 + 34;
                stars.push(0, Rect::new(x - 2, y, 5, 1), Paint::Solid(LINE));
                stars.push(0, Rect::new(x, y - 2, 1, 5), Paint::Solid(LINE));
                stars.push(1, Rect::new(x, y, 1, 1), Paint::Solid(WHITE));
            }
            stars.draw(&mut self.canvas, camera);
        }
        for x in [10, 788] {
            self.rect(x, 58, 2, 432, LINE);
        }
        for y in [58, 488] {
            self.rect(10, y, 780, 2, LINE);
        }
        let gy = g.gate.y as i32;
        for (r, c) in [
            (36, LINE),
            (34, SPACE),
            (30, CYAN),
            (27, NAVY),
            (22, LINE),
            (20, SPACE),
        ] {
            self.disk(736, gy, r, c);
        }
        for i in 0..6 {
            let angle = i as f32 * std::f32::consts::TAU / 6. + g.ticks as f32 * 0.012;
            self.point(g.gate + Vector2::new(35., 0.).rotate(angle), 3, WHITE);
        }
        self.text(">>", 736, gy - 7, 2, CYAN);
        self.text("JUMP", 736, gy + 46, 1, CYAN);
        for (i, rock) in g.rocks.iter().enumerate() {
            let (x, y, r) = (
                rock.pos.x.round() as i32,
                rock.pos.y.round() as i32,
                rock.radius as i32,
            );
            self.disk(x, y, r, Color::rgb(64, 55, 80));
            self.disk(x - 2, y - 3, r - 3, Color::rgb(153, 122, 143));
            self.disk(x, y - 1, r - 4, Color::rgb(104, 87, 117));
            let flip = if i % 2 == 0 { 1 } else { -1 };
            for (dx, dy, size) in [
                (-r / 3, -r / 3, r / 4),
                (r / 3, r / 5, r / 5),
                (-r / 4, r / 2, r / 8),
            ] {
                self.disk(x + dx * flip, y + dy + 1, size, Color::rgb(145, 113, 139));
                self.disk(x + dx * flip, y + dy - 1, size, Color::rgb(69, 60, 88));
            }
        }
        #[cfg(feature = "sprites")]
        {
            use vonk_core::{
                animation::{Mode, frame},
                render::Sprite,
            };
            let index = frame(u64::from(g.ticks), 12, 4, Mode::Repeat);
            let icon = Sprite::new(&self.fuel, Rect::new(index as i32 * 15, 0, 15, 15))
                .expect("four fuel frames");
            for cell in &g.cells {
                self.canvas.blit(
                    icon,
                    Rect::new(
                        cell.x.round() as i32 - 15,
                        cell.y.round() as i32 - 15,
                        30,
                        30,
                    ),
                );
            }
        }
        #[cfg(not(feature = "sprites"))]
        for &cell in &g.cells {
            self.point(cell, 14, GOLD);
            self.point(cell, 11, NAVY);
            self.text(
                "+",
                cell.x.round() as i32,
                cell.y.round() as i32 - 7,
                2,
                GOLD,
            );
        }
    }

    fn ship(&mut self, g: &Flight) {
        #[cfg(feature = "ecs")]
        for (_, &(point, life)) in g.exhaust.query::<(Point2, u8)>() {
            self.point(
                point,
                1 + u32::from(life / 9),
                if life > 12 {
                    WHITE
                } else if life > 6 {
                    GOLD
                } else {
                    RED
                },
            );
        }
        let nose = g.direction();
        let wing = nose.perp();
        for (i, &p) in g.trail.iter().enumerate().rev() {
            self.point(
                p,
                if i < 8 { 2 } else { 1 },
                if i < 8 { CYAN } else { LINE },
            );
        }
        let guide = if g.phase == Phase::Ready {
            nose
        } else {
            g.velocity.normalize_or_zero()
        };
        for i in 0..6 {
            let p = g.pos + guide * (23. + i as f32 * 10.);
            if (14. ..786.).contains(&p.x) && (62. ..486.).contains(&p.y) {
                self.point(p, 1, PALE);
            }
        }
        if g.burning {
            self.point(g.pos - nose * 15., 6, RED);
            self.point(g.pos - nose * 12., 5, GOLD);
        }
        for side in [-1., 1.] {
            for k in 0..10 {
                let p = g.pos + wing * (side * k as f32) + nose * (3. - 1.25 * k as f32);
                self.point(p, 2, if k > 6 { CYAN } else { PALE });
            }
            if g.braking {
                self.point(g.pos + wing * (side * 8.) + nose * 2., 3, GOLD);
            }
        }
        for k in -8..=13 {
            self.point(g.pos + nose * k as f32, if k < 7 { 4 } else { 2 }, WHITE);
        }
        self.point(g.pos + nose * 3., 3, LINE);
        self.point(g.pos + nose * 4., 1, CYAN);
        if g.phase == Phase::Wrecked {
            for i in 0..16 {
                self.point(
                    g.pos + Vector2::new(15. + (i % 3) as f32 * 6., 0.).rotate(i as f32 * 2.4),
                    3,
                    if i % 2 == 0 { GOLD } else { RED },
                );
            }
        }
    }

    fn draw(&mut self, g: &Flight) {
        #[cfg(feature = "debug-tools")]
        let start = std::time::Instant::now();
        self.field(g);
        self.ship(g);
        #[cfg(feature = "debug-tools")]
        if g.tools.collisions {
            use vonk_core::{
                debug::{DrawList, Shape},
                render::Camera,
            };
            let mut list = DrawList::new(g.rocks.len() + g.cells.len() + 2);
            let circle = |p: Point2, r: f32| Shape::Circle([p.x.into(), p.y.into()], r.into());
            list.push(circle(g.pos, flight::SHIP_RADIUS), WHITE);
            list.push(circle(g.gate, flight::GATE_RADIUS), CYAN);
            for rock in &g.rocks {
                list.push(circle(rock.pos, rock.radius), RED);
            }
            for &cell in &g.cells {
                list.push(circle(cell, flight::PICKUP_RADIUS), GOLD);
            }
            list.draw(
                &mut self.canvas,
                Camera::new(Rect::new(12, 60, 776, 428), [400., 274.], 1., 0.)
                    .expect("fixed field viewport"),
            );
        }
        static LOGO: std::sync::LazyLock<String> =
            std::sync::LazyLock::new(|| TITLE.to_ascii_uppercase());
        self.text(&LOGO, 124, 18, 3, WHITE);
        self.text("SECTOR", 306, 11, 1, PALE);
        self.text(&format!("{} / 3", g.sector), 306, 28, 2, CYAN);
        self.text("HULL", 412, 11, 1, PALE);
        for i in 0..3 {
            self.canvas.diamond(
                392 + i * 20,
                35,
                6,
                if i < i32::from(g.hull) { RED } else { LINE },
            );
        }
        if g.fuel == 0 && g.phase == Phase::Flight {
            let seconds = (flight::COAST_TICKS - g.dry_ticks).div_ceil(120);
            self.text(&format!("COAST  {seconds} S"), 567, 11, 1, RED);
        } else {
            self.text("FUEL", 567, 11, 1, PALE);
        }
        self.rect(490, 30, 154, 10, LINE);
        self.rect(
            492,
            32,
            150 * u32::from(g.fuel) / u32::from(CAPACITY),
            6,
            if g.fuel < 180 { RED } else { GOLD },
        );
        self.text("SPEED", 723, 11, 1, PALE);
        self.text(
            &format!("{:03}", (g.velocity.length() * 120.).round() as i32),
            723,
            28,
            2,
            WHITE,
        );
        let status = match g.phase {
            Phase::Ready if g.hit => "HULL HIT   /   SPACE TO RELAUNCH",
            Phase::Ready => "AIM WITH LEFT AND RIGHT   /   SPACE TO LAUNCH",
            Phase::Paused => "PAUSED   /   P TO RESUME",
            Phase::Wrecked => "SHIP LOST   /   SPACE TO RETRY",
            Phase::Stranded => "OUT OF FUEL   /   SPACE TO RETRY",
            Phase::Arrived => "DESTINATION REACHED   /   SPACE TO PLAY AGAIN",
            Phase::Flight if g.fuel == 0 => "EMPTY   /   COAST TO FUEL OR JUMP",
            Phase::Flight => "UP THRUST   /   DOWN BRAKE   /   + FUEL",
        };
        self.text(
            status,
            400,
            499,
            2,
            if g.fuel == 0 || g.hit { RED } else { CYAN },
        );
        self.text(
            &format!(
                "ROUTE {}    R RETRY    S NEW ROUTE    P PAUSE    M SOUND {}    Q QUIT",
                g.seed,
                if g.muted() { "OFF" } else { "ON" }
            ),
            400,
            525,
            1,
            PALE,
        );
        #[cfg(feature = "debug-tools")]
        {
            let mut sample = g.sample;
            sample.draw = start.elapsed().as_nanos() as u64;
            self.history.push(sample);
            if g.tools.overlay || g.tools.paused() {
                vonk_core::debug::overlay(
                    &mut self.canvas,
                    &self.font,
                    &self.history,
                    g.tools.paused() || g.phase == Phase::Paused,
                );
            }
        }
    }
}

#[cfg(feature = "desktop")]
impl runtime::View<Flight> for Display {
    fn update(&mut self, game: &Flight) -> bool {
        self.draw(game);
        true
    }
    fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }
}

fn smoke(g: &mut Flight) -> Result<()> {
    let press = |key, down| Event::Button(Button::Key(key), down);
    let turn = if g.gate.y < g.pos.y {
        Key::Left
    } else {
        Key::Right
    };
    for _ in 0..10 {
        if g.direction().perp_dot((g.gate - g.pos).normalize()).abs() < 0.017 {
            break;
        }
        runtime::advance(g, [press(turn, true)], STEP)?;
    }
    runtime::advance(
        g,
        [
            press(turn, false),
            press(Key::Space, true),
            press(Key::Up, true),
        ],
        STEP,
    )?;
    for i in 0..450 {
        if i == 48 {
            g.event(press(Key::Up, false));
        }
        if g.phase != Phase::Flight {
            break;
        }
        runtime::advance(g, [], STEP)?;
    }
    if g.sector != 2 || g.hull != 3 {
        return Err("first jump failed".into());
    }
    println!(
        "{TITLE}: sector {}, hull {}, fuel {}, {} flight ticks",
        g.sector, g.hull, g.fuel, g.ticks
    );
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut check = false;
    let mut seed = 42;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--smoke" => check = true,
            "--seed" => seed = args.next().ok_or("missing route number")?.parse()?,
            _ => {
                return Err(concat!(
                    "usage: ",
                    env!("CARGO_PKG_NAME"),
                    " [--seed NUMBER] [--smoke]"
                )
                .into());
            }
        }
    }
    let mut g = Flight::new(seed)?;
    let mut display = Display {
        canvas: Canvas::new(800, 540)?,
        font: Font::decode(FONT)?,
        #[cfg(feature = "debug-tools")]
        history: vonk_core::debug::Metrics::new(320),
        #[cfg(feature = "sprites")]
        fuel: {
            let mut bytes = Vec::with_capacity(60 * 15 * 4);
            for y in -7i32..=7 {
                for frame in 0..4 {
                    for x in -7i32..=7 {
                        let radius = x.abs() + y.abs();
                        bytes.extend(match radius {
                            8.. => [0; 4],
                            6.. if x + 7 == frame * 4 => [255, 255, 255, 255],
                            6.. => [255, 191, 77, 255],
                            _ if x.min(y) >= -3 && x.max(y) <= 3 && (x == 0 || y == 0) => {
                                [255, 239, 177, 255]
                            }
                            _ => [18, 30, 58, 255],
                        });
                    }
                }
            }
            vonk_core::render::Texture::new(60, 15, bytes).ok_or("invalid fuel texture")?
        },
    };
    display.draw(&g);
    if check {
        smoke(&mut g)?;
        display.draw(&g);
    }
    #[cfg(feature = "desktop")]
    {
        let mut window = vonk_core::window::Window::new(TITLE, 800, 540)?;
        runtime::run(
            &mut window,
            &mut g,
            &mut display,
            std::time::Duration::from_nanos(STEP),
            check.then_some(3),
        )?;
    }
    #[cfg(not(feature = "desktop"))]
    if !check {
        return Err("enable desktop to play or pass --smoke".into());
    }
    Ok(())
}
