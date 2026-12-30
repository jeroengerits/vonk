//! Lead three rangers across flooded islands, disable the relays and reach extraction.

mod game;
mod view;
use game::{Cue, Game, Phase, Point};
use vonk_core::{
    input::{Button, Key},
    window::Event,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Patrol {
    game: Game,
    cursor: Option<Point>,
    focused: bool,
    firing: bool,
    best: i32,
}

impl Patrol {
    fn new() -> Self {
        let mut game = Game::new(0, 0);
        game.phase = Phase::Title;
        Self {
            game,
            cursor: None,
            focused: true,
            firing: false,
            best: 0,
        }
    }
    fn event(&mut self, event: Event) -> bool {
        let g = &mut self.game;
        match event {
            Event::Quit | Event::Button(Button::Key(Key::Escape), true) => return false,
            Event::Focus(active) => {
                self.focused = active;
                if !active && g.phase == Phase::Play {
                    g.next();
                }
                self.firing = false;
                self.cursor = None;
            }
            Event::Pointer(x, y) if self.focused => {
                self.cursor =
                    ((0..768).contains(&x) && (40..456).contains(&y)).then_some(Point(x, y - 40));
                if self.firing {
                    g.aim = self.cursor;
                }
            }
            Event::Button(button, down) if self.focused => {
                match button {
                    Button::Key(Key::Enter | Key::P) if down => g.next(),
                    Button::Key(Key::R)
                        if down && matches!(g.phase, Phase::Play | Phase::Lost | Phase::Paused) =>
                    {
                        g.retry()
                    }
                    Button::Mouse(1) if down && g.phase != Phase::Play => g.next(),
                    Button::Mouse(1) if down => {
                        if let Some(p) = self.cursor {
                            g.order(p);
                        }
                    }
                    Button::Mouse(3) if g.phase == Phase::Play => {
                        self.firing = down;
                        if down {
                            g.aim = self.cursor;
                        }
                    }
                    Button::Key(Key::Space) if down => {
                        if let Some(p) = self.cursor {
                            g.pulse(p);
                        }
                    }
                    _ => {}
                }
                if g.phase != Phase::Play || button == Button::Key(Key::R) {
                    self.firing = false;
                }
            }
            _ => {}
        }
        true
    }
    fn step(&mut self) {
        self.game.tick();
        if self.game.phase != Phase::Play {
            self.firing = false;
        }
        if !self.firing {
            self.game.aim = None;
        }
        self.best = self.best.max(self.game.score);
    }
}

fn sound(cue: Cue) -> Vec<f32> {
    let (pitch, len, noise) = match cue {
        Cue::Order => (880., 1250, 0.),
        Cue::Fire => (340., 1800, 0.65),
        Cue::Blast => (105., 4600, 0.8),
        Cue::Hit => (170., 3700, 0.3),
        Cue::Clear => (1250., 4600, 0.),
    };
    let mut bits = 45781_u32;
    (0..len)
        .map(|i| {
            bits = bits.wrapping_mul(1664525).wrapping_add(1013904223);
            let t = i as f32 / len as f32;
            let wave = (i as f32 * pitch * (1. - 0.33 * t) * std::f32::consts::TAU / 48000.).sin();
            ((1. - noise) * wave + noise * (bits as f32 / u32::MAX as f32 * 2. - 1.))
                * (1. - t)
                * 0.25
        })
        .collect()
}

#[cfg(feature = "desktop")]
fn desktop(mut app: Patrol, mut screen: view::Screen, smoke: bool) -> Result<()> {
    use std::time::{Duration, Instant};
    let mut window = vonk_core::window::Window::new("Reed Patrol", 768, 488)?;
    let mut previous = Instant::now();
    let mut debt = 0;
    loop {
        let now = Instant::now();
        debt += (now - previous).as_nanos().min(100_000_000) * 60;
        previous = now;
        for event in window.poll() {
            if !app.event(event) {
                return Ok(());
            }
            if app.game.phase != Phase::Play {
                window.audio().clear_audio();
                debt = 0;
            }
        }
        while debt >= 1_000_000_000 {
            app.step();
            debt -= 1_000_000_000;
        }
        if let Some(cue) = app.game.cue.take() {
            window.audio().queue_audio(&sound(cue));
        }
        window.present(screen.draw(&app))?;
        if smoke {
            println!("Presented Reed Patrol 768x488");
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(8));
    }
}

fn main() -> Result<()> {
    let mut app = Patrol::new();
    let mut screen = view::Screen::new()?;
    let mut args = std::env::args().skip(1);
    let mode = args.next();
    if matches!(mode.as_deref(), Some("--smoke" | "--preview")) {
        app.event(Event::Button(Button::Key(Key::Enter), true));
        app.event(Event::Pointer(368, 152));
        app.event(Event::Button(Button::Mouse(1), true));
        for _ in 0..53 {
            app.step();
        }
        app.event(Event::Pointer(208, 216));
        app.event(Event::Button(Button::Mouse(3), true));
        app.step();
        let samples = sound(app.game.cue.ok_or("missing action cue")?);
        let pixels = screen.draw(&app);
        println!(
            "{} tick {}: {} RGB bytes, {} sound samples",
            game::NAMES[0],
            app.game.time,
            pixels.len(),
            samples.len()
        );
        if mode.as_deref() == Some("--preview") {
            use std::io::Write;
            let mut file = std::fs::File::create_new(args.next().ok_or("expected output.ppm")?)?;
            file.write_all(b"P6\n768 488\n255\n")?;
            file.write_all(pixels)?;
            return Ok(());
        }
    } else if mode.is_some() {
        return Err("usage: reed-patrol [--smoke | --preview FILE.ppm]".into());
    }
    #[cfg(feature = "desktop")]
    return desktop(app, screen, mode.is_some());
    #[cfg(not(feature = "desktop"))]
    if mode.is_some() {
        Ok(())
    } else {
        Err("enable desktop or use --smoke".into())
    }
}
