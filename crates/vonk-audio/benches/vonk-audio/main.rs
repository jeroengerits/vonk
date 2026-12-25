use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_audio::{Cue, Mixer};

fn active_mixer() -> Mixer {
    let mut mixer = Mixer::new(3);
    mixer.play(Cue::Lock);
    mixer.play(Cue::Clear);
    mixer.play(Cue::GameOver);
    mixer
}

fn bench(c: &mut Criterion) {
    use vonk_audio::Tone;
    c.bench_function("Mixer/sweep", |b| {
        b.iter_batched_ref(
            || Mixer::new(1),
            |m| m.sweep(480, 440., 220., 0.1),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Tone/new", |b| b.iter(|| Tone::new(black_box(440.), 480)));
    c.bench_function("Tone/mix", |b| {
        b.iter_batched_ref(
            || (Tone::new(440., 480).unwrap(), [0.; 480]),
            |(tone, buf)| tone.mix(buf),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Mixer/new", |b| b.iter(|| Mixer::new(black_box(3))));
    c.bench_function("Mixer/play", |b| {
        b.iter_batched_ref(
            || Mixer::new(3),
            |m| m.play(black_box(Cue::Lock)),
            BatchSize::SmallInput,
        );
    });
    c.bench_function("Mixer/set_volume", |b| {
        b.iter_batched_ref(
            || Mixer::new(3),
            |m| m.set_volume(black_box(0.5)),
            BatchSize::SmallInput,
        );
    });
    c.bench_function("Mixer/clear", |b| {
        b.iter_batched_ref(active_mixer, Mixer::clear, BatchSize::SmallInput);
    });
    c.bench_function("Mixer/render/overlap", |b| {
        b.iter_batched_ref(
            || (active_mixer(), [0.0; 480]),
            |(mixer, samples)| {
                mixer.render(samples);
                black_box(samples);
            },
            BatchSize::LargeInput,
        );
    });
}

criterion_group!(operations, bench);
criterion_main!(operations);
