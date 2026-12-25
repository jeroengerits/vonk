use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_runtime::{Application, Event, Result, advance};
struct App(u64);
impl Application for App {
    fn update(&mut self, ns: u64) -> Result<()> {
        self.0 += ns;
        Ok(())
    }
}
fn measure(c: &mut Criterion) {
    c.bench_function("Runtime/advance", |b| {
        b.iter_batched_ref(
            || App(0),
            |app| advance(app, [Event::Focus(true)], 16_666_667).unwrap(),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
