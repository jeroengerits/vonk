use criterion::{BatchSize, Criterion};
use std::io::Cursor;
use vonk_audio::{Emitter, Listener, Sample, StereoMixer, write_wav};

pub fn benches(c: &mut Criterion) {
    let frames = vec![[0.25; 2]; 480];
    let sample = Sample::new(frames.clone()).unwrap();
    let mut wav = Vec::new();
    write_wav(&mut wav, &frames).unwrap();
    let new = || StereoMixer::new(4, 2);
    let emitter = Some(Emitter {
        position: [1., 0., 1.],
        reference: 1.,
    });
    let active = || {
        let mut m = new();
        let id = m.play(&sample, 1, emitter).unwrap();
        (m, id)
    };
    let size = BatchSize::SmallInput;
    c.bench_function("Sample/new", |b| {
        b.iter_batched(|| frames.clone(), Sample::new, size)
    });
    c.bench_function("Sample/wav", |b| {
        b.iter(|| Sample::wav(wav.as_slice(), 480))
    });
    c.bench_function("Sample/write_wav", |b| {
        b.iter_batched_ref(
            || Vec::with_capacity(wav.len()),
            |v| write_wav(v, &frames),
            size,
        )
    });
    c.bench_function("StereoMixer/new", |b| b.iter(new));
    c.bench_function("StereoMixer/set_listener", |b| {
        b.iter_batched_ref(new, |m| m.set_listener(Listener::default()), size)
    });
    c.bench_function("StereoMixer/set_bus", |b| {
        b.iter_batched_ref(new, |m| m.set_bus(1, 0.75), size)
    });
    c.bench_function("StereoMixer/play", |b| {
        b.iter_batched_ref(new, |m| m.play(&sample, 1, emitter), size)
    });
    c.bench_function("StereoMixer/stream", |b| {
        b.iter_batched(
            || (new(), wav.clone()),
            |(mut m, w)| {
                let result = m.stream(Cursor::new(w), 0, None);
                (m, result)
            },
            size,
        )
    });
    c.bench_function("StereoMixer/place", |b| {
        b.iter_batched_ref(active, |(m, id)| m.place(*id, None), size)
    });
    c.bench_function("StereoMixer/stop", |b| {
        b.iter_batched_ref(active, |(m, id)| m.stop(*id), size)
    });
    c.bench_function("StereoMixer/render", |b| {
        b.iter_batched_ref(
            || (active().0, [[0.; 2]; 480]),
            |(m, out)| m.render(out),
            size,
        )
    });
}
