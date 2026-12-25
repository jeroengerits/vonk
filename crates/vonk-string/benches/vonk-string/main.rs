//! The text fixture includes a multibyte character, repeated whitespace and
//! punctuation. Slicing and truncation borrow the input, while formatting
//! and reversal include the cost of constructing the output string.
//! Asset queries use a padded frame number in a path with several segments.

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_string::{
    collapse_whitespace, reverse_chars, slice_chars, to_kebab_case, to_snake_case, truncate_chars,
};

/// Registers string operations on inputs with different character and byte lengths.
fn operations(c: &mut Criterion) {
    let label = "  🔥 Fire   Shield / Level 2  ";
    let mut group = c.benchmark_group("str");
    group.bench_function("slice_chars", |b| {
        b.iter(|| slice_chars(black_box(label), 4..8))
    });
    group.bench_function("truncate_chars", |b| {
        b.iter(|| truncate_chars(black_box(label), 8))
    });
    group.bench_function("reverse_chars", |b| {
        b.iter(|| reverse_chars(black_box(label)))
    });
    group.bench_function("collapse_whitespace", |b| {
        b.iter(|| collapse_whitespace(black_box(label)))
    });
    group.bench_function("to_snake_case", |b| {
        b.iter(|| to_snake_case(black_box(label)))
    });
    group.bench_function("to_kebab_case", |b| {
        b.iter(|| to_kebab_case(black_box(label)))
    });
}

/// Measures asset-key operations separately from display-label formatting.
fn assets(c: &mut Criterion) {
    let frame = "sprites/hero/run_009";
    let mut group = c.benchmark_group("str");
    group.bench_function("split_numeric_suffix", |b| {
        b.iter(|| vonk_string::split_numeric_suffix(black_box(frame)))
    });
    group.bench_function("natural_cmp", |b| {
        b.iter(|| vonk_string::natural_cmp(black_box(frame), black_box("sprites/hero/run_10")))
    });
    group.bench_function("matches_wildcard", |b| {
        b.iter(|| vonk_string::matches_wildcard(black_box(frame), black_box("sprites/*/run_???")))
    });
}

/// Measures display-label preparation and substitution on representative templates.
fn labels(c: &mut Criterion) {
    let bindings = [("name", "猫"), ("hp", "42")];
    let mut group = c.benchmark_group("str");
    group.bench_function("ellipsize", |b| {
        b.iter(|| vonk_string::ellipsize(black_box("🔥 Fire Shield"), 8))
    });
    group.bench_function("format_named", |b| {
        b.iter(|| vonk_string::format_named(black_box("{name}: {hp} HP"), black_box(&bindings)))
    });
}

criterion_group!(benches, operations, assets, labels);
criterion_main!(benches);
