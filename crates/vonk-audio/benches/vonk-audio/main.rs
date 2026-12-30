use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_audio::{Cue, Mixer, Tone};
mod stereo;

fn benches(c: &mut Criterion) {
    stereo::benches(c);
    let rising = || {
        let mut m = Mixer::new(2);
        assert!(m.play(Cue::Rise));
        m
    };
    let active = || {
        let mut m = rising();
        assert!(m.play(Cue::Impact));
        m.render(&mut [0.; 2701]);
        m
    };
    let half_gain = || {
        let mut m = active();
        assert!(m.set_volume(0.5));
        m
    };
    c.bench_function("Tone/new", |b| b.iter(|| Tone::new(black_box(440.), 480)));
    c.bench_function("Tone/mix", |b| {
        b.iter_batched_ref(
            || {
                let mut tone = Tone::new(440., 480).unwrap();
                assert!(tone.mix(&mut [0.; 64]));
                (tone, [0.98; 480])
            },
            |(tone, out)| tone.mix(black_box(out)),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Mixer/new", |b| b.iter(|| Mixer::new(black_box(2))));
    c.bench_function("Mixer/play", |b| {
        b.iter_batched_ref(
            rising,
            |m| m.play(Cue::Impact),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Mixer/sweep", |b| {
        b.iter_batched_ref(
            || Mixer::new(2),
            |m| m.sweep(480, 1000., 0., 0.125),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Mixer/set_volume", |b| {
        b.iter_batched_ref(
            active,
            |m| m.set_volume(0.5),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Mixer/clear", |b| {
        b.iter_batched_ref(half_gain, |m| m.clear(), criterion::BatchSize::SmallInput)
    });
    c.bench_function("Mixer/render", |b| {
        b.iter_batched_ref(
            || (half_gain(), [f32::NAN; 480]),
            |(m, out)| m.render(black_box(out)),
            criterion::BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
