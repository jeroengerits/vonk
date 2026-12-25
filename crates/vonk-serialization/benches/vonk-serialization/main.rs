use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_serialization::{Decoder, Encoder, Migration, decode, encode};

fn fields(c: &mut Criterion) {
    c.bench_function("Encoder/new", |b| b.iter(|| Encoder::new(black_box(64))));
    c.bench_function("Decoder/new", |b| {
        b.iter(|| Decoder::new(black_box(&[1; 64])))
    });
    c.bench_function("Encoder/finish", |b| {
        b.iter_batched(|| Encoder::new(64), Encoder::finish, BatchSize::SmallInput)
    });
    c.bench_function("Decoder/finish", |b| {
        b.iter_batched(|| Decoder::new(&[]), Decoder::finish, BatchSize::SmallInput)
    });

    macro_rules! field {
        ($method:ident,$value:expr,$($arg:expr)?)=>{
            c.bench_function(concat!("Encoder/", stringify!($method)), |b|b.iter_batched_ref(
                ||Encoder::new(64),|out|out.$method(black_box($value)).unwrap(),BatchSize::SmallInput));
            let mut out=Encoder::new(64);
            out.$method($value).unwrap();
            let data=out.finish();
            c.bench_function(concat!("Decoder/", stringify!($method)), |b|b.iter_batched_ref(
                || Decoder::new(&data),|input|input.$method($($arg)?).unwrap(),BatchSize::SmallInput));
        }
    }
    field!(u8, 42,);
    field!(u16, 42,);
    field!(u32, 42,);
    field!(u64, 42,);
    field!(bytes, b"checkpoint", 64);
}

fn frames(c: &mut Criterion) {
    let bytes = [42; 1024];
    let encoded = encode(*b"DEMO", 1, &bytes, 1024).unwrap();
    c.bench_function("Frame/encode/1k", |b| {
        b.iter(|| encode(*b"DEMO", 1, black_box(&bytes), 1024).unwrap())
    });
    c.bench_function("Frame/decode/1k", |b| {
        b.iter(|| decode(black_box(&encoded), *b"DEMO", 1024).unwrap())
    });
    let old = encode(*b"STAT", 1, &[18], 2).unwrap();
    let frame = decode(&old, *b"STAT", 2).unwrap();
    let steps = [Migration {
        from: 1,
        apply: |input, out| out.u16(input.u8()?.into()),
    }];
    c.bench_function("Frame/upgrade", |b| {
        b.iter(|| black_box(&frame).upgrade(2, &steps, 2).unwrap())
    });
}

criterion_group!(benches, fields, frames);
criterion_main!(benches);
