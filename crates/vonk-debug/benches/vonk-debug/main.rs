use criterion::BatchSize;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_debug::*;
use vonk_render::*;
use vonk_session::{Session, Simulation};
struct Counter;
impl Simulation for Counter {
    type Game = u64;
    type Command = u8;
    type Outcome = ();
    const GAME: u64 = 3;
    const SCHEMA: u64 = 4;
    fn start(seed: u64) -> u64 {
        seed
    }
    fn encode(c: &u8) -> u8 {
        *c
    }
    fn decode(code: u8) -> Option<u8> {
        Some(code)
    }
    fn tick(g: &mut u64, c: &[u8]) {
        *g += c.len() as u64;
    }
}
fn measure(c: &mut Criterion) {
    let mut s = Session::<Counter>::new(0).unwrap();
    s.tick(&[1]).unwrap();
    let replay = s.replay().unwrap();
    let bytes = diagnostics(&replay, &[1]).unwrap();
    let make = || Inspector::new(s.replay().unwrap(), Some(&bytes), |v| *v);
    let i = make();
    let list = || DrawList::new(32);
    let marker = Shape::Marker([1., 1.]);
    let white = Color::rgb(255, 255, 255);
    let mut d = list();
    d.push(marker, white);
    let canvas = || Canvas::new(160, 90).unwrap();
    let camera = Camera::new(Rect::new(0, 0, 160, 90), [0., 0.], 1., 0.).unwrap();
    let font = vonk_text::Font::decode(vonk_text::FONT).unwrap();
    let mut m = Metrics::new(64);
    m.push(Sample {
        interval: 16_666_667,
        ..Sample::default()
    });
    macro_rules! read {
        ($name:literal,$expr:expr) => {
            c.bench_function($name, |b| b.iter(|| black_box($expr)));
        };
    }
    macro_rules! change {
        ($name:literal,$setup:expr,$op:expr) => {
            c.bench_function($name, |b| {
                b.iter_batched_ref($setup, $op, BatchSize::SmallInput)
            });
        };
    }
    read!("Replay/diagnostics", diagnostics(&replay, &[1]));
    c.bench_function("Inspector/new", |b| {
        b.iter_batched(
            || s.replay().unwrap(),
            |p| Inspector::new(p, Some(&bytes), |v| *v),
            BatchSize::SmallInput,
        )
    });
    read!("Inspector/comparing", black_box(&i).comparing());
    read!("Inspector/game", black_box(&i).game());
    read!("Inspector/progress", black_box(&i).progress());
    read!("Inspector/mismatch", black_box(&i).mismatch());
    change!("Inspector/seek", make, |i| i.seek(1));
    let seeking = || {
        let mut i = make();
        i.seek(1);
        i
    };
    change!("Inspector/cancel", seeking, |i| i.cancel());
    change!("Inspector/advance", seeking, |i| i.advance(1));
    read!("Metrics/new", Metrics::new(64));
    read!("Metrics/fps", black_box(&m).fps());
    read!("Metrics/samples", black_box(&m).samples().count());
    change!("Metrics/push", || Metrics::new(64), |m| m
        .push(Sample::default()));
    change!("Overlay/overlay", canvas, |f| overlay(f, &font, &m, false));
    read!("DrawList/new", list());
    read!("DrawList/dropped", black_box(&d).dropped());
    change!(
        "DrawList/clear",
        || {
            let mut l = list();
            l.push(Shape::Marker([0., 0.]), white);
            l
        },
        |l| l.clear()
    );
    change!("DrawList/push", list, |l| l
        .push(Shape::Marker([0., 0.]), white));
    change!("DrawList/draw", canvas, |f| d.draw(f, camera));
    read!("Controls/paused", black_box(Controls::default()).paused());
    change!("Controls/apply", Controls::default, |x| x
        .apply(Action::Pause));
    change!("Controls/advance", Controls::default, |x| x
        .advance(16_666_667));
}
criterion_group!(benches, measure);
criterion_main!(benches);
