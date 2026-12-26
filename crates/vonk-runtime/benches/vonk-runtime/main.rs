use criterion::{Criterion, criterion_group, criterion_main};
use vonk_runtime::Controls;
fn benches(c: &mut Criterion) {
    c.bench_function("Controls/new", |b| b.iter(|| Controls::new(12)));
    let mut controls = Controls::new(12);
    c.bench_function("Controls/toggle_mute", |b| {
        b.iter(|| controls.toggle_mute())
    });
}
criterion_group!(group, benches);
criterion_main!(group);
