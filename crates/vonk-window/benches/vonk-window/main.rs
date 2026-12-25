mod window;

use criterion::{criterion_group, criterion_main};

criterion_group!(benches, window::measure);
criterion_main!(benches);
