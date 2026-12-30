use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_runtime::{Application, Controls, Event, advance};

#[path = "../../tests/support/frame.rs"]
mod frame;
use frame::Game;

fn benches(c: &mut Criterion) {
    let game = Game::new();
    c.bench_function("Application/update", |b| {
        b.iter_batched_ref(Game::new, |g| g.update(16_666_667), BatchSize::SmallInput)
    });
    let focus_lost = Event::Focus(false);
    c.bench_function("Application/event", |b| {
        b.iter_batched_ref(Game::new, |g| g.event(focus_lost), BatchSize::SmallInput)
    });
    c.bench_function("Application/shutdown", |b| {
        b.iter_batched_ref(Game::new, Game::shutdown, BatchSize::SmallInput)
    });
    c.bench_function("Application/quitting", |b| {
        b.iter(|| std::hint::black_box(&game).quitting())
    });
    c.bench_function("Application/controls", |b| {
        b.iter(|| std::hint::black_box(&game).controls())
    });
    c.bench_function("Application/audio_context", |b| {
        b.iter(|| std::hint::black_box(&game).audio_context())
    });
    c.bench_function("Application/muted", |b| {
        b.iter(|| std::hint::black_box(&game).muted())
    });
    #[cfg(feature = "audio")]
    c.bench_function("Application/mixer", |b| {
        b.iter_batched_ref(
            Game::new,
            |g| std::hint::black_box(g.mixer()).is_some(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Application/mix", |b| {
        b.iter_batched_ref(
            || (Game::sounding(), [f32::NAN; 480]),
            |(g, samples)| g.mix(samples),
            BatchSize::SmallInput,
        )
    });
    #[cfg(feature = "desktop")]
    desktop(c);
    let events = [Event::Focus(false)];
    c.bench_function("Application/advance", |b| {
        b.iter_batched_ref(
            Game::new,
            |game| advance(game, events, 16_666_667),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Controls/new", |b| b.iter(|| Controls::new(12)));
    c.bench_function("Controls/toggle_mute", |b| {
        b.iter_batched_ref(
            frame::full_controls,
            Controls::toggle_mute,
            BatchSize::SmallInput,
        )
    });
}
#[cfg(feature = "desktop")]
fn desktop(c: &mut Criterion) {
    use frame::Image;
    use vonk_runtime::View;
    let mut game = Game::new();
    game.update(7).unwrap();
    let mut image = Image::blank();
    assert!(image.update(&game));
    c.bench_function("View/update", |b| {
        b.iter_batched_ref(
            Image::blank,
            |frame| frame.update(std::hint::black_box(&game)),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("View/pixels", |b| {
        b.iter(|| std::hint::black_box(&image).pixels())
    });
    let mut window = vonk_window::Window::new("Runtime", 32, 32).unwrap();
    let period = std::time::Duration::from_millis(1);
    c.bench_function("Runtime/run/one_frame", |b| {
        b.iter_batched_ref(
            || (Game::new(), frame::Counter([0; 32 * 32 * 3])),
            |(app, frame)| vonk_runtime::run(&mut window, app, frame, period, Some(1)).unwrap(),
            BatchSize::PerIteration,
        )
    });
    #[cfg(feature = "gpu")]
    {
        use vonk_render::Color;

        drop(window);
        let mut window = vonk_window::Window::new("Scene", 2, 1).unwrap();
        let clear = Color::rgb(1, 2, 3);
        c.bench_function("Runtime/present_scene", |b| {
            b.iter_batched_ref(
                frame::scene,
                |(scene, buffer)| {
                    vonk_runtime::present_scene(&mut window, scene, buffer, clear).unwrap()
                },
                BatchSize::PerIteration,
            )
        });
    }
}
criterion_group!(group, benches);
criterion_main!(group);
