use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_serialization::{Decoder, Encoder, Migration, decode, encode};
#[path = "../../tests/support/record.rs"]
mod record;

fn benches(c: &mut Criterion) {
    macro_rules! integer {
        ($ty:ident) => {{
            let value = 0xfedc_ba98_7654_32a1_u64 as $ty;
            let bytes = value.to_le_bytes();
            c.bench_function(concat!("Encoder/", stringify!($ty)), |b| {
                b.iter_batched_ref(
                    || Encoder::new(8),
                    |e| e.$ty(black_box(value)),
                    BatchSize::SmallInput,
                )
            });
            c.bench_function(concat!("Decoder/", stringify!($ty)), |b| {
                b.iter_batched_ref(|| Decoder::new(&bytes), |d| d.$ty(), BatchSize::SmallInput)
            });
        }};
    }
    integer!(u8);
    integer!(u16);
    integer!(u32);
    integer!(u64);
    let payload = std::array::from_fn::<_, 128, _>(|i| i as u8);
    let record = record::record();
    let frame = decode(&record, *b"SAVE", 128).unwrap();
    let migration = [Migration {
        from: 1,
        apply: |input, output| output.u64(u64::from(input.u32()?)),
    }];
    let old = encode(*b"SAVE", 1, &[0xa1, 0x32, 0x54, 0xf6], 256).unwrap();
    let old = decode(&old, *b"SAVE", 256).unwrap();
    c.bench_function("Frame/encode", |b| {
        b.iter(|| encode(*b"SAVE", 0x0203, black_box(&payload), 128))
    });
    c.bench_function("Frame/decode", |b| {
        b.iter(|| decode(black_box(&record), *b"SAVE", 128))
    });
    c.bench_function("Frame/upgrade", |b| {
        b.iter(|| old.upgrade(2, black_box(&migration), 8))
    });
    c.bench_function("Encoder/new", |b| b.iter(|| Encoder::new(black_box(256))));
    c.bench_function("Encoder/bytes", |b| {
        b.iter_batched_ref(
            || Encoder::new(256),
            |e| e.bytes(&payload),
            BatchSize::SmallInput,
        )
    });
    let write = || {
        let mut e = Encoder::new(256);
        e.bytes(&payload).unwrap();
        e
    };
    let bytes = &record[8..140];
    c.bench_function("Encoder/finish", |b| {
        b.iter_batched(write, Encoder::finish, BatchSize::SmallInput)
    });
    c.bench_function("Decoder/new", |b| {
        b.iter(|| Decoder::new(black_box(frame.payload)))
    });
    c.bench_function("Decoder/bytes", |b| {
        b.iter_batched_ref(
            || Decoder::new(bytes),
            |d| d.bytes(128),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Decoder/finish", |b| {
        b.iter_batched(
            || {
                let mut d = Decoder::new(bytes);
                d.bytes(128).unwrap();
                d
            },
            Decoder::finish,
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Frame/encoded_size", |b| {
        b.iter(|| vonk_serialization::encoded_size(std::hint::black_box(128)))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
