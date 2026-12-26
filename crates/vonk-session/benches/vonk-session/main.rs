use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_session::CommandTape;
fn benches(c: &mut Criterion) {
    let tape = || CommandTape::from_bytes(&[1; 128]);
    let commands = tape();
    c.bench_function("CommandTape/from_bytes", |b| b.iter(tape));
    c.bench_function("CommandTape/bytes", |b| b.iter(|| commands.bytes()));
    c.bench_function("CommandTape/len", |b| b.iter(|| commands.len()));
    c.bench_function("CommandTape/is_empty", |b| b.iter(|| commands.is_empty()));
    c.bench_function("CommandTape/remaining", |b| b.iter(|| commands.remaining()));
    c.bench_function("CommandTape/push", |b| {
        b.iter_batched_ref(tape, |t| t.push(2), BatchSize::SmallInput)
    });
    c.bench_function("CommandTape/step", |b| {
        b.iter_batched_ref(tape, CommandTape::step, BatchSize::SmallInput)
    });
    c.bench_function("CommandTape/rewind", |b| {
        b.iter_batched_ref(
            || {
                let mut t = tape();
                t.step();
                t
            },
            CommandTape::rewind,
            BatchSize::SmallInput,
        )
    });
    c.bench_function("CommandTape/restore", |b| {
        b.iter(|| {
            commands.restore(0u32, |sum, code| {
                *sum += u32::from(code);
                Ok::<_, ()>(())
            })
        })
    });
}
criterion_group!(group, benches);
criterion_main!(group);
