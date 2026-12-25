//! Emberfall desktop entry point and finite gameplay checks.
#![forbid(unsafe_code)]

mod host;
mod session;
mod view;

use host::{Host, Result, STEP};
use session::Session;
use std::{
    env, fs,
    path::{Path, PathBuf},
};
use view::View;
use vonk_core::input::{Button, Key};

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
        _ => Err("usage: emberfall [--headless | --verify-save | --smoke]".into()),
    }
}

fn home() -> Result<PathBuf> {
    let path = env::var_os("EMBERFALL_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .or_else(|| env::var_os("USERPROFILE"))
                .map(|s| PathBuf::from(s).join(".emberfall"))
        })
        .ok_or("set EMBERFALL_HOME to a writable directory")?;
    fs::create_dir_all(&path)?;
    Ok(path)
}

fn tap(host: &mut Host, key: Key) {
    host.button(Button::Key(key), true);
    host.button(Button::Key(key), false);
}

fn start(host: &mut Host) -> Result<()> {
    tap(host, Key::Enter);
    host.frame(0)?;
    for key in [
        Key::Left,
        Key::Left,
        Key::Space,
        Key::Right,
        Key::Up,
        Key::Space,
    ] {
        tap(host, key);
        host.frame(STEP)?;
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
    use host::Screen;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use vonk_core::window::{Event, Window};
    let mut window = Window::new("Emberfall", view::WIDTH, view::HEIGHT)?;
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
    let mut last = Instant::now();
    let mut samples = [0.; 800];
    loop {
        let now = Instant::now();
        let delta = now.duration_since(last).as_nanos();
        last = now;
        let previous = host.screen();
        for event in window.poll() {
            match event {
                Event::Quit => {
                    host.record_best();
                    return Ok(());
                }
                Event::Button(button, down) => host.button(button, down),
                Event::Focus(focused) => host.focus(focused),
                _ => {}
            }
        }
        if host.screen() == Screen::Quit {
            host.record_best();
            break;
        }
        host.frame(u64::try_from(delta).unwrap_or(u64::MAX))?;
        if previous != host.screen() || host.muted() {
            window.clear_audio();
        }
        if !host.muted() && window.queued_samples() < 1600 {
            host.mix(&mut samples);
            window.queue_audio(&samples);
        }
        window.present(view.draw(&host))?;
        if smoke {
            println!(
                "Emberfall: presented title and gameplay at {}x{}",
                view::WIDTH,
                view::HEIGHT
            );
            break;
        }
        std::thread::sleep(Duration::from_nanos(STEP).saturating_sub(now.elapsed()));
    }
    Ok(())
}
