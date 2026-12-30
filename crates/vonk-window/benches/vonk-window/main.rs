use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_window::Window;

#[path = "../../tests/support/fixtures.rs"]
mod fixtures;

fn benches(c: &mut Criterion) {
    c.bench_function("Window/new", |b| {
        b.iter_batched(
            || (),
            |()| Window::new("Frame", 8, 6).unwrap(),
            BatchSize::PerIteration,
        )
    });
    let mut window = Window::new("Frame", 8, 6).unwrap();
    let rgb = [127; 8 * 6 * 3];
    let events = sdl2::init().unwrap().event().unwrap();
    let enqueue = || {
        for event in fixtures::focus_events() {
            events.push_event(event).unwrap();
        }
    };
    let _ = window.poll();
    c.bench_function("Window/poll", |b| {
        b.iter_batched(enqueue, |()| window.poll(), BatchSize::PerIteration)
    });
    c.bench_function("Window/present", |b| {
        b.iter(|| window.present(&rgb).unwrap())
    });
    #[cfg(feature = "gpu")]
    {
        use vonk_render::Color;

        let clear = Color::rgb(1, 2, 3);
        if window
            .present_scene(&mut fixtures::layers(), clear, None)
            .unwrap()
        {
            c.bench_function("Window/present_scene", |b| {
                b.iter_batched_ref(
                    fixtures::layers,
                    |scene| assert!(window.present_scene(scene, clear, None).unwrap()),
                    BatchSize::PerIteration,
                )
            });
        }
    }
    c.bench_function("Window/audio", |b| b.iter(|| window.audio()));
    let audio = window.audio();
    let samples = vec![0.; 48_000];
    let fill = || {
        audio.clear_audio();
        audio.queue_audio(&samples);
    };
    fill();
    if audio.queued_samples() > 0 {
        c.bench_function("AudioOutput/queued_samples", |b| {
            b.iter_batched(fill, |()| audio.queued_samples(), BatchSize::PerIteration)
        });
        c.bench_function("AudioOutput/queue_audio", |b| {
            b.iter_batched(
                || audio.clear_audio(),
                |()| audio.queue_audio(&samples),
                BatchSize::PerIteration,
            )
        });
        c.bench_function("AudioOutput/clear_audio", |b| {
            b.iter_batched(fill, |()| audio.clear_audio(), BatchSize::PerIteration)
        });
    }
    audio.clear_audio();
    drop(window);
    {
        let mut ui = Window::new("Text", 8, 6).unwrap();
        let _ = ui.poll_ui();
        c.bench_function("Window/poll_ui", |b| {
            b.iter_batched(enqueue, |()| ui.poll_ui(), BatchSize::PerIteration)
        });
    }
    #[cfg(feature = "gpu")]
    {
        c.bench_function("Window/invalidate_renderer", |b| {
            b.iter_batched_ref(
                || Window::new("Reset", 8, 6).unwrap(),
                Window::invalidate_renderer,
                BatchSize::PerIteration,
            )
        });
    }
}
criterion_group!(group, benches);
criterion_main!(group);
