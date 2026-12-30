mod assets;
mod state;
mod view;

use state::{Editor, Result};
use std::{path::PathBuf, time::Duration};
use view::{HEIGHT, Preview, WIDTH};
use vonk_core::{
    input::{Button, Key},
    window::{Event, UiEvent, Window},
};

fn demonstrate(editor: &mut Editor, preview: &mut Preview, path: PathBuf) -> Result<()> {
    use std::io::Write;
    let press = |key| Event::Button(Button::Key(key), true);
    let edit = preview.frame(editor, "LOCAL TRANSFORMS")?;
    preview.event(editor, Event::Pointer(190, 615))?;
    preview.event(editor, Event::Button(Button::Mouse(1), true))?;
    preview.event(editor, press(Key::Right))?;
    preview.advance_play(editor, 100)?;
    let running = preview.frame(editor, "RIGHT ARROW")?;
    preview.event(editor, press(Key::P))?;
    let paused = preview.frame(editor, "CLOCK FROZEN")?;
    preview.advance_play(editor, 250)?;
    if paused != preview.frame(editor, "CLOCK FROZEN")? {
        return Err("paused pixels changed".into());
    }
    preview.event(editor, press(Key::Left))?;
    preview.event(editor, press(Key::Space))?;
    preview.event(editor, press(Key::Enter))?;
    let stepped = preview.frame(editor, "ONE STEP WITH LEFT AND RUN")?;
    preview.event(editor, press(Key::P))?;
    preview.event(editor, press(Key::Right))?;
    preview.advance_play(editor, 200)?;
    let resumed = preview.frame(editor, "RESUMED FOR TWO TICKS")?;
    preview.event(editor, press(Key::Escape))?;
    let stopped = preview.frame(editor, "LOCAL TRANSFORMS")?;
    if edit != stopped {
        return Err("editor pixels changed".into());
    }
    let changes = |a: &[u8], b: &[u8]| {
        (100..580)
            .map(|y| {
                let start = 3 * (y * WIDTH as usize + 256);
                let range = start..start + 3 * 560;
                a[range.clone()]
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .zip(b[range].as_chunks::<3>().0)
                    .filter(|(p, q)| p != q)
                    .count()
            })
            .sum::<usize>()
    };
    let counts = [
        changes(&running, &paused),
        changes(&paused, &stepped),
        changes(&stepped, &resumed),
    ];
    if counts[0] != 0 || counts[1] == 0 || counts[2] == 0 {
        return Err("expected visible movement when stepping and resuming".into());
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create_new(path)?);
    write!(out, "P6\n{} {}\n255\n", 2 * WIDTH, 3 * HEIGHT)?;
    for (a, b) in [(edit, running), (paused, stepped), (resumed, stopped)] {
        for (left, right) in a
            .as_chunks::<{ 3 * WIDTH as usize }>()
            .0
            .iter()
            .zip(b.as_chunks::<{ 3 * WIDTH as usize }>().0)
        {
            out.write_all(left)?;
            out.write_all(right)?;
        }
    }
    out.flush()?;
    println!(
        "viewport pixels changed on pause, step, resume: {counts:?}; restored all {} RGB bytes",
        3 * WIDTH * HEIGHT
    );
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("scene.json"));
    let mut editor = Editor::open(&path)?;
    let mut preview = Preview::new()?;
    let mut status = String::from("LOCAL TRANSFORMS");
    let output = args.next();
    let mode = args.next();
    if mode.as_deref() == Some(std::ffi::OsStr::new("--world")) {
        let graph = editor.world_recipe().ok_or("Scene has no world graph")?;
        let bytes = graph.encode()?;
        let restored = vonk_core::procedural::Graph::decode(&bytes)?;
        let map = graph.generate()?;
        assert_eq!(map, restored.generate()?);
        let (width, depth) = map.dimensions();
        println!(
            "{} x {} connected fields, {width} x {depth} samples",
            width / 64,
            depth / 64
        );
        preview.world = Some(graph.output);
        let pixels = preview.viewport_pixels(&editor)?;
        let mut changed = restored.clone();
        changed.seed = changed.seed.wrapping_add(1);
        editor.set_world(Some(&changed))?;
        let alternate = preview.viewport_pixels(&editor)?;
        let differences = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .zip(alternate.as_chunks::<4>().0)
            .filter(|(a, b)| a != b)
            .count();
        editor.set_world(Some(&restored))?;
        assert_eq!(pixels, preview.viewport_pixels(&editor)?);
        println!(
            "seed {}: {} nodes, {} JSON bytes, {differences} pixels changed at next seed; restored RGBA matched",
            restored.seed,
            restored.nodes.len(),
            bytes.len()
        );
        status = "WORLD GRAPH".into();
    } else if mode.as_deref() == Some(std::ffi::OsStr::new("--play")) {
        return demonstrate(
            &mut editor,
            &mut preview,
            PathBuf::from(output.ok_or("Supply an output file")?),
        );
    } else if mode.as_deref() == Some(std::ffi::OsStr::new("--cinematic")) {
        let directory = PathBuf::from(output.ok_or("Supply an output directory")?);
        let film = editor.timeline().ok_or("Scene has no timeline")?;
        if film.duration > 60_000 {
            return Err("Export limit is 60 seconds".into());
        }
        std::fs::create_dir(&directory)?;
        let mut player = vonk_core::timeline::Player::default();
        player.playing = true;
        let mut markers = film.markers.iter();
        for i in 0..film.duration.div_ceil(50) {
            let frame = preview.cinematic(&editor, player.time())?;
            let mut image = b"P6\n560 480\n255\n".to_vec();
            for pixel in frame.as_chunks::<4>().0 {
                image.extend_from_slice(&pixel[..3]);
            }
            std::fs::write(directory.join(format!("frame-{i:04}.ppm")), image)?;
            for cue in player.advance(film, 50)? {
                let marker = markers.next().ok_or("unexpected cue")?;
                if marker.name != cue {
                    return Err("out-of-order cue".into());
                }
                println!("{} ms: {cue}", marker.time);
            }
        }
        if markers.next().is_some() {
            return Err("missing cue".into());
        }
        println!("{} frames at 20 fps", film.duration.div_ceil(50));
        return Ok(());
    } else if mode.as_deref() == Some(std::ffi::OsStr::new("--timeline")) {
        preview.sequence = Some(Default::default());
        status = "TIMELINE".into();
    } else if mode.as_deref() == Some(std::ffi::OsStr::new("--ui")) {
        preview.open_designer();
        status = "UI PREVIEW".into();
    } else if mode.as_deref() == Some(std::ffi::OsStr::new("--properties")) {
        preview.open_properties(&editor)?;
    } else if mode.as_deref() == Some(std::ffi::OsStr::new("--graph")) {
        preview.graph = Some(Default::default());
        status = "GRAPH".into();
    }
    let mut pixels = preview.frame(&editor, &status)?;
    if let Some(output) = output {
        use std::io::Write;
        let mut file = std::fs::File::create_new(output)?;
        write!(file, "P6\n{WIDTH} {HEIGHT}\n255\n")?;
        file.write_all(&pixels)?;
        println!(
            "{} nodes, {WIDTH}x{HEIGHT} editor preview",
            editor.rows().len()
        );
        return Ok(());
    }
    let mut window = Window::new(&format!("Vonk Editor | {}", path.display()), WIDTH, HEIGHT)?;
    let mut previous = std::time::Instant::now();
    let start = previous;
    let mut watch = state::Watch::default();
    let mut next_scan = Duration::ZERO;
    loop {
        let mut redraw = false;
        let now = std::time::Instant::now();
        let delta = now.duration_since(previous);
        let elapsed = delta.as_millis().min(250) as u32;
        previous = if delta.as_millis() > 250 {
            now
        } else {
            previous + Duration::from_millis(u64::from(elapsed))
        };
        let running = preview.play.as_ref().is_some_and(|p| !p.paused);
        if let Some(panel) = &mut preview.sequence {
            match panel.tick(&editor, elapsed) {
                Ok(changed) => redraw = changed,
                Err(err) => {
                    panel.player.playing = false;
                    status = err.to_string();
                    redraw = true;
                }
            }
        }
        for event in window.poll_ui() {
            let command = matches!(
                event,
                UiEvent::Platform(Event::Button(_, true) | Event::Focus(false)) | UiEvent::Tab(_)
            ) || preview.dragging()
                || preview
                    .play
                    .as_ref()
                    .is_some_and(|game| !game.widgets.is_empty())
                || preview.sequence.is_some();
            match preview.ui_event(&mut editor, &event) {
                Ok(true) => return Ok(()),
                Ok(false) if command => {
                    status = if preview.play.is_some() {
                        "RUNTIME CHANGES ARE DISCARDED ON STOP"
                    } else if editor.dirty() {
                        "UNSAVED CHANGES"
                    } else {
                        "READY"
                    }
                    .into();
                    redraw = true;
                }
                Err(err) => {
                    status = err.to_string();
                    eprintln!("{status}");
                    redraw = true;
                }
                _ => {}
            }
        }
        if running {
            match preview.advance_play(&editor, elapsed) {
                Ok(changed) => redraw |= changed,
                Err(err) => {
                    status = err.to_string();
                    redraw = true;
                }
            }
        }
        if now.duration_since(start) >= next_scan
            && !preview.dragging()
            && preview.play.is_none()
            && preview.graph.is_none()
            && preview.sequence.is_none()
            && preview.world.is_none()
        {
            let time = now.duration_since(start);
            next_scan = time + Duration::from_millis(100);
            match watch.poll(&mut editor, time, |candidate| {
                preview.viewport_pixels(candidate).map(drop)
            }) {
                Ok(false) => {}
                Ok(true) => {
                    status = "RELOADED FROM DISK".into();
                    redraw = true;
                }
                Err(err) => {
                    status = format!("RELOAD FAILED: {err}");
                    eprintln!("{status}");
                    redraw = true;
                }
            }
        }
        if redraw {
            pixels = preview.frame(&editor, &status)?;
        }
        window.present(&pixels)?;
        std::thread::sleep(Duration::from_millis(16));
    }
}
