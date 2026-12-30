use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_string::*;

fn benches(c: &mut Criterion) {
    let text = "aé中e\u{301}🚀Z";
    c.bench_function("String/slice_chars", |b| {
        b.iter(|| slice_chars(black_box(text), 1..5))
    });
    c.bench_function("String/truncate_chars", |b| {
        b.iter(|| truncate_chars(black_box(text), 4))
    });
    c.bench_function("String/reverse_chars", |b| {
        b.iter(|| reverse_chars(black_box(text)))
    });
    c.bench_function("String/ellipsize", |b| {
        b.iter(|| ellipsize(black_box(text), 5))
    });
    let bindings = &[("name", "猫{n}"), ("n", "42"), ("n", "0")];
    c.bench_function("String/format_named", |b| {
        b.iter(|| format_named("{name}: {n}/{max} ({n})", black_box(bindings)))
    });
    let label = "\tÉté--TopBar \u{2003}\n猫２ / 12!  ";
    c.bench_function("String/collapse_whitespace", |b| {
        b.iter(|| collapse_whitespace(black_box(label)))
    });
    c.bench_function("String/to_snake_case", |b| {
        b.iter(|| to_snake_case(black_box(label)))
    });
    c.bench_function("String/to_kebab_case", |b| {
        b.iter(|| to_kebab_case(black_box(label)))
    });
    c.bench_function("String/split_numeric_suffix", |b| {
        b.iter(|| split_numeric_suffix(black_box("猫２_run007")))
    });
    c.bench_function("String/natural_cmp", |b| {
        b.iter(|| natural_cmp(black_box("猫2_run9"), "猫2_run12"))
    });
    c.bench_function("String/matches_wildcard", |b| {
        b.iter(|| matches_wildcard(black_box("ui/icon/猫.png"), "ui/*/?.png"))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
