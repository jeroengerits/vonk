use criterion::{BatchSize, Criterion};
use vonk_core::timeline::{Player, Timeline};

pub fn benches(c: &mut Criterion) {
    let scene: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../examples/editor/cinematic.json")).unwrap();
    let json = scene["nodes"][0]["components"]["timeline"].to_string();
    let film = Timeline::decode(json.as_bytes()).unwrap();
    c.bench_function("Timeline/validate", |b| b.iter(|| film.validate()));
    c.bench_function("Timeline/encode", |b| b.iter(|| film.encode()));
    c.bench_function("Timeline/decode", |b| {
        b.iter(|| Timeline::decode(json.as_bytes()))
    });
    c.bench_function("Track/sample", |b| b.iter(|| film.tracks[0].sample(1250)));
    let playing = || {
        let mut p = Player::default();
        p.playing = true;
        p
    };
    let clock = playing();
    c.bench_function("Player/time", |b| {
        b.iter(|| std::hint::black_box(&clock).time())
    });
    c.bench_function("Player/seek", |b| {
        b.iter_batched_ref(playing, |p| p.seek(&film, 1250), BatchSize::SmallInput)
    });
    c.bench_function("Player/stop", |b| {
        b.iter_batched_ref(playing, Player::stop, BatchSize::SmallInput)
    });
    c.bench_function("Player/advance", |b| {
        b.iter_batched_ref(playing, |p| p.advance(&film, 1250), BatchSize::SmallInput)
    });
}
