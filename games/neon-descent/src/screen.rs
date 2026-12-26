use super::{Game, Phase, Result, SHIPS, View, flight::SPACING};
use vonk_core::{
    math::{Matrix4, Point3, Projection3, Radians},
    render::{Canvas3, Color, Vertex3},
    text::{FONT, Font},
};

const NIGHT: Color = Color::rgb(5, 4, 22);
const ICE: Color = Color::rgb(64, 246, 255);
const PINK: Color = Color::rgb(255, 52, 136);
const GOLD: Color = Color::rgb(255, 204, 62);
const WHITE: Color = Color::rgb(245, 248, 255);
const LILAC: Color = Color::rgb(177, 165, 233);
const SECTORS: [(&str, Color, Color); 3] = [
    ("ION", ICE, Color::rgb(49, 46, 137)),
    ("SOL", GOLD, Color::rgb(155, 49, 98)),
    ("ECHO", Color::rgb(100, 255, 170), Color::rgb(41, 95, 142)),
];

pub struct Screen {
    frame: Canvas3,
    projection: Matrix4,
    font: Font,
}

fn point(angle: f32, radius: f32, z: f32) -> Point3 {
    let (sin, cos) = angle.to_radians().sin_cos();
    Point3::new(radius * sin, -radius * cos, -z)
}

impl Screen {
    pub fn new() -> Result<Self> {
        Ok(Self {
            frame: Canvas3::new(640, 400)?,
            projection: Projection3::perspective(Radians::from_degrees(75.), 1.6, 0.2, 96.)
                .ok_or("invalid camera")?
                .to_matrix4(),
            font: Font::decode(FONT)?,
        })
    }

    fn tri(&mut self, points: [Point3; 3], color: Color) {
        self.frame.triangle(
            self.projection,
            points.map(|position| Vertex3 {
                position,
                uv: [0., 0.],
            }),
            color,
            None,
        );
    }

    fn quad(&mut self, [a, b, c, d]: [Point3; 4], color: Color) {
        self.tri([a, b, c], color);
        self.tri([c, d, a], color);
    }

    fn band(&mut self, a: f32, b: f32, inner: f32, outer: f32, z: f32, color: Color) {
        self.quad(
            [
                point(a, inner, z),
                point(b, inner, z),
                point(b, outer, z),
                point(a, outer, z),
            ],
            color,
        );
    }

    fn tunnel(&mut self, travel: u64, light: Color, rail: Color) {
        let shift = (travel % 400) as f32 / 100.;
        let rotation = ((travel / 400) % 90) as f32 * 4.;
        for row in -1..20 {
            let z = 4.25 + row as f32 * 4. - shift;
            let a = rotation + row as f32 * 4.;
            for strip in 0..16 {
                let angle = a + strip as f32 * 22.5;
                let wall = |offset: f32, depth: f32| point(angle + offset + depth, 5.4, z + depth);
                self.quad(
                    [wall(0., 0.), wall(22.5, 0.), wall(22.5, 4.), wall(0., 4.)],
                    if strip % 2 == 0 {
                        Color::rgb(17, 12, 48)
                    } else {
                        Color::rgb(28, 18, 65)
                    },
                );
                self.quad(
                    [
                        point(angle, 5.34, z),
                        point(angle + 0.65, 5.34, z),
                        point(angle + 4.65, 5.34, z + 4.),
                        point(angle + 4., 5.34, z + 4.),
                    ],
                    rail,
                );
                self.band(angle, angle + 22.5, 5.23, 5.38, z, rail);
                if strip % 2 == 0 {
                    self.band(angle + 2., angle + 19., 5.18, 5.27, z, light);
                }
            }
        }
    }

    fn gate(&mut self, angle: f32, half: f32, z: f32) {
        let step = (360. - half * 2.) / 32.;
        for i in 0..32 {
            let a = angle + half + i as f32 * step;
            let b = a + step;
            self.band(
                a,
                b,
                1.9,
                5.31,
                z,
                if i % 2 == 0 {
                    Color::rgb(123, 19, 84)
                } else {
                    Color::rgb(81, 11, 67)
                },
            );
            self.band(a, b, 1.85, 2.01, z - 0.03, PINK);
            self.band(a, b, 4.87, 5.12, z - 0.03, PINK);
            self.band(a + 0.6, b - 0.6, 3.2, 3.42, z - 0.03, PINK);
        }
        for sign in [-1., 1.] {
            let edge = angle + sign * half;
            self.band(edge, edge + sign * 3., 1.86, 5.2, z - 0.05, WHITE);
        }
        let top = point(angle, 3.96, z);
        let bottom = point(angle, 2.66, z);
        let tip = point(angle, 3.32, z - 0.43);
        for (sign, color) in [(-1., GOLD), (1., WHITE)] {
            let side = point(angle + sign * 8., 3.32, z);
            self.tri([top, side, tip], color);
            self.tri(
                [bottom, side, tip],
                if sign < 0. {
                    Color::rgb(255, 111, 25)
                } else {
                    GOLD
                },
            );
        }
    }

    fn ship(&mut self, angle: f32, model: usize, boost: bool, travel: u64) {
        let accent = [ICE, GOLD, PINK][model];
        let nose = point(angle, 3.35, 7.65);
        let spine = point(angle, 3., 5.86);
        let tail = point(angle, 3.46, 5.78);
        let width = [12., 17., 10.][model];
        for s in [-1., 1.] {
            let wing = point(angle + s * width, 3.47, [5.7, 6.1, 5.35][model]);
            let jet = point(angle + s * 5., 3.43, 5.7);
            self.tri([nose, wing, jet], accent);
            self.tri([nose, jet, spine], if s < 0. { WHITE } else { LILAC });
            self.tri([spine, jet, tail], Color::rgb(53, 42, 110));
            let plume = point(
                angle + s * 4.,
                3.44,
                if boost {
                    4.61
                } else {
                    5.16 + (travel % 11) as f32 * 0.02
                },
            );
            self.tri([jet, tail, plume], if boost { GOLD } else { ICE });
            self.tri([jet, point(angle + s * 3., 3.45, 5.65), plume], WHITE);
        }
    }

    fn text(&mut self, x: i32, y: i32, label: &str, size: u32, color: Color) {
        let canvas = self.frame.overlay();
        self.font
            .draw_centered(canvas, label, x + 1, y + 2, size, NIGHT);
        self.font.draw_centered(canvas, label, x, y, size, color);
    }

    fn hud(&mut self, g: &Game, sector: &str, light: Color) {
        let f = &g.flight;
        if g.phase == Phase::Hangar {
            self.frame.overlay().rect(108, 96, 424, 172, NIGHT);
            self.frame.overlay().rect(108, 96, 424, 3, ICE);
            self.frame.overlay().rect(108, 265, 424, 3, PINK);
            self.text(320, 111, "NEON", 4, ICE);
            self.text(320, 146, "DESCENT", 7, PINK);
            self.text(320, 208, "ENTER TO LAUNCH", 2, WHITE);
            self.text(320, 236, "LEFT / RIGHT   STEER     SPACE   BOOST", 1, LILAC);
            self.text(
                320,
                251,
                "FLY THROUGH GAPS   COLLECT GOLD CRYSTALS",
                1,
                GOLD,
            );
            self.text(320, 23, &format!("BEST  {:06}", g.best), 2, WHITE);
            self.text(320, 289, &format!("<  {}  >", SHIPS[g.ship].0), 2, ICE);
            if let Some((name, cost)) = SHIPS.iter().find(|(_, cost)| g.best < *cost) {
                self.text(320, 314, &format!("{name} AT {cost} POINTS"), 1, WHITE);
            }
            self.text(320, 383, "P PAUSE    M SOUND    Q QUIT", 1, WHITE);
            return;
        }
        self.frame.overlay().rect(0, 0, 640, 34, NIGHT);
        self.text(78, 10, &format!("{:06}", f.score), 2, WHITE);
        self.text(
            320,
            10,
            &format!("{}  /  {:02}", sector, f.gates + 1),
            2,
            light,
        );
        self.text(555, 10, &format!("{} KM/H", f.speed() * 6), 2, WHITE);
        self.frame.overlay().rect(0, 370, 640, 30, NIGHT);
        self.text(43, 381, "HULL", 1, WHITE);
        self.text(480, 381, "BOOST", 1, WHITE);
        for i in 0..3 {
            let bar = |n: u8, color| {
                if i < i32::from(n) {
                    color
                } else {
                    Color::rgb(48, 41, 80)
                }
            };
            self.frame
                .overlay()
                .rect(73 + i * 32, 379, 28, 10, bar(f.hull, PINK));
            self.frame
                .overlay()
                .rect(513 + i * 32, 379, 28, 10, bar(f.charge, GOLD));
        }
        if f.boost > 0 {
            self.text(320, 379, "SHIELD ACTIVE", 1, GOLD);
        } else if f.charge == 3 {
            self.text(320, 379, "SPACE TO BOOST", 1, GOLD);
        } else if f.flash > 0 {
            self.text(320, 379, "HULL HIT", 1, PINK);
        }
        if matches!(g.phase, Phase::Paused | Phase::Wreck) {
            self.frame.overlay().rect(126, 133, 388, 134, NIGHT);
            let lost = g.phase == Phase::Wreck;
            self.text(
                320,
                150,
                if lost { "SIGNAL LOST" } else { "PAUSED" },
                4,
                if lost { PINK } else { ICE },
            );
            self.text(
                320,
                196,
                &format!("SCORE {}   BEST {}", f.score, g.best),
                2,
                WHITE,
            );
            self.text(
                320,
                232,
                if lost {
                    "ENTER  RETRY     ESC  HANGAR"
                } else {
                    "P  RESUME     ESC  HANGAR"
                },
                2,
                LILAC,
            );
        }
    }
}

impl View<Game> for Screen {
    fn update(&mut self, g: &Game) -> bool {
        let f = &g.flight;
        let (sector, light, rail) = SECTORS[((f.gates / 6) % 3) as usize];
        let travel = if g.phase == Phase::Hangar {
            u64::from(g.intro) * 6
        } else {
            f.distance
        };
        self.frame.clear(NIGHT);
        self.tunnel(travel, if f.boost > 0 { WHITE } else { light }, rail);
        if g.phase != Phase::Hangar {
            for (i, gate) in f.course.iter().enumerate() {
                let z = 6. + (f.remaining + i as i32 * SPACING) as f32 / 100.;
                self.gate(gate.angle as f32, gate.half as f32, z);
            }
        }
        self.ship(f.angle as f32, g.ship, f.boost > 0, travel);
        if f.flash > 12 {
            self.frame.overlay().rect(0, 34, 6, 336, PINK);
            self.frame.overlay().rect(634, 34, 6, 336, PINK);
        }
        self.hud(g, sector, light);
        true
    }
    fn pixels(&self) -> &[u8] {
        self.frame.canvas().pixels()
    }
}
