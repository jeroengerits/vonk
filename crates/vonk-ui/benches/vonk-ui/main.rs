use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_ui::Menu;

fn menu() -> Menu {
    let mut menu = Menu::new(4);
    menu.set_enabled(1, false);
    menu
}

fn bench(c: &mut Criterion) {
    c.bench_function("Menu/vertical", |b| {
        b.iter(|| vonk_ui::vertical::<6>(10, black_box(50), 100, 24, 32))
    });
    c.bench_function("Menu/new", |b| b.iter(|| Menu::new(black_box(4))));
    let items = menu();
    c.bench_function("Menu/selected", |b| b.iter(|| black_box(&items).selected()));
    c.bench_function("Menu/activate", |b| b.iter(|| black_box(&items).activate()));
    let rows = [
        (0..80, 0..20),
        (0..80, 20..40),
        (0..80, 40..60),
        (0..80, 60..80),
    ];
    c.bench_function("Menu/hit_test", |b| {
        b.iter(|| items.hit_test(black_box(10), black_box(65), black_box(&rows)));
    });
    c.bench_function("Menu/select", |b| {
        b.iter_batched_ref(menu, |m| m.select(black_box(2)), BatchSize::SmallInput);
    });
    c.bench_function("Menu/set_enabled", |b| {
        b.iter_batched_ref(
            menu,
            |m| m.set_enabled(black_box(0), false),
            BatchSize::SmallInput,
        );
    });
    c.bench_function("Menu/next_item", |b| {
        b.iter_batched_ref(menu, Menu::next_item, BatchSize::SmallInput);
    });
    c.bench_function("Menu/previous_item", |b| {
        b.iter_batched_ref(menu, Menu::previous_item, BatchSize::SmallInput);
    });
}

criterion_group!(operations, bench);
criterion_main!(operations);
