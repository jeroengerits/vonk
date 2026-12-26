use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_window::Window;
fn benches(c: &mut Criterion) {
    let window = Window::new("Audio", 32, 32).unwrap();
    c.bench_function("Window/audio", |b| b.iter(|| window.audio()));
    let audio = window.audio();
    let samples = [0.; 800];
    c.bench_function("AudioOutput/queued_samples", |b| {
        b.iter(|| audio.queued_samples())
    });
    c.bench_function("AudioOutput/queue_audio", |b| {
        b.iter_batched(
            || audio.clear_audio(),
            |()| audio.queue_audio(&samples),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("AudioOutput/clear_audio", |b| {
        b.iter_batched(
            || audio.queue_audio(&samples),
            |()| audio.clear_audio(),
            BatchSize::PerIteration,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
