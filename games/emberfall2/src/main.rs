//! Emberfall 2 desktop entry point and finite gameplay checks.
#![forbid(unsafe_code)]

mod host;
mod session;
mod view;

use host::{Host, Result, STEP};
use session::Session;
use std::{
    env,
    path::{Path, PathBuf},
};
use view::View;
use vonk_core::input::{Button, Key};
use vonk_core::runtime::{self, Application, Event};

impl Application for Host {
    fn event(&mut self, event: Event) {
        match event {
            Event::Button(button, down) => self.button(button, down),
            Event::Pointer(x, y) => self.pointer(x, y),
            Event::Focus(focused) => self.focus(focused),
            Event::Quit | Event::Resized(..) => {}
        }
    }
    fn quitting(&self) -> bool {
        self.screen() == host::Screen::Quit
    }
    fn shutdown(&mut self) {
        self.record_best();
    }
    fn update(&mut self, ns: u64) -> Result<()> {
        self.frame(ns)
    }
    fn audio_context(&self) -> u64 {
        self.screen() as u64
    }
    fn muted(&self) -> bool {
        Host::muted(self)
    }
    fn mix(&mut self, output: &mut [f32]) {
        Host::mix(self, output);
    }
}

#[cfg(feature = "desktop")]
impl runtime::View<Host> for View {
    fn update(&mut self, host: &Host) -> bool {
        View::update(self, host)
    }
    fn pixels(&self) -> &[u8] {
        View::pixels(self)
    }
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let mode = args.next();
    if args.next().is_some() {
        return Err("expected at most one mode".into());
    }
    match mode.as_deref() {
        Some("--headless") => headless(),
        Some("--verify-save") => verify(&home()?.join("smoke.vonkreplay")),
        Some("--smoke") => desktop(true),
        None => desktop(false),
        _ => Err(concat!(
            "usage: ",
            env!("CARGO_PKG_NAME"),
            " [--headless | --verify-save | --smoke]"
        )
        .into()),
    }
}

fn home() -> Result<PathBuf> {
    Ok(vonk_core::storage::directory(
        &concat!(env!("CARGO_PKG_NAME"), "_HOME").to_ascii_uppercase(),
        concat!(".", env!("CARGO_PKG_NAME")),
    )?)
}

fn tap(host: &mut Host, key: Key) {
    host.button(Button::Key(key), true);
    host.button(Button::Key(key), false);
}

fn start(host: &mut Host) -> Result<()> {
    host.pointer(320, host.screen().menu_top() + 16);
    host.button(Button::Mouse(1), true);
    host.button(Button::Mouse(1), false);
    runtime::advance(host, [], 0)?;
    for key in [
        Key::Left,
        Key::Left,
        Key::Space,
        Key::Right,
        Key::Up,
        Key::Space,
    ] {
        tap(host, key);
        runtime::advance(host, [], STEP)?;
    }
    Ok(())
}

fn headless() -> Result<()> {
    let directory = home()?;
    let mut host = Host::new(&directory, 7)?;
    let mut view = View::new()?;
    let title = view.draw(&host).to_vec();
    start(&mut host)?;
    host.focus(false);
    host.focus(true);
    tap(&mut host, Key::Escape);
    let mut samples = [0.; 800];
    host.mix(&mut samples);
    let frame = view.draw(&host);
    assert_ne!(frame, title);
    assert!(frame.windows(2).any(|p| p[0] != p[1]));
    let path = directory.join("smoke.vonkreplay");
    host.export(&path)?;
    assert_eq!(Session::load(&path)?.game(), host.game());
    println!("{} RGB bytes, two clusters dropped", frame.len());
    if let Some(dir) = env::var_os("EMBERFALL2_CAPTURE") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir)?;
        for (name, data) in [("title.ppm", title.as_slice()), ("kiln.ppm", frame)] {
            std::fs::write(
                dir.join(name),
                [b"P6\n640 480\n255\n".as_slice(), data].concat(),
            )?;
        }
    }
    #[cfg(feature = "gpu")]
    println!("GPU active: {}", view.accelerated());
    verify(&path)
}

fn verify(path: &Path) -> Result<()> {
    let session = Session::load(path)?;
    let mut replay = session.replay()?;
    while replay.step() {}
    if session.game() != replay.game() || !session.game().board().iter().flatten().any(|&v| v != 0)
    {
        return Err("save did not reproduce a populated board".into());
    }
    println!(
        "replay matched, board occupied, score {}",
        session.game().score()
    );
    Ok(())
}

#[cfg(not(feature = "desktop"))]
fn desktop(_: bool) -> Result<()> {
    Err("desktop support disabled; run with --headless".into())
}

#[cfg(feature = "desktop")]
fn desktop(smoke: bool) -> Result<()> {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use vonk_core::window::Window;
    let mut window = Window::new(view::TITLE, view::WIDTH, view::HEIGHT)?;
    let seed = if smoke {
        7
    } else {
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as u64
    };
    let mut host = Host::new(&home()?, seed)?;
    let mut view = View::new()?;
    window.present(view.draw(&host))?;
    if smoke {
        start(&mut host)?;
    }
    runtime::run(
        &mut window,
        &mut host,
        &mut view,
        Duration::from_nanos(STEP),
        smoke.then_some(1),
    )?;
    if smoke {
        println!(
            "{}: presented title and gameplay at {}x{}",
            view::TITLE,
            view::WIDTH,
            view::HEIGHT
        );
    }
    Ok(())
}
