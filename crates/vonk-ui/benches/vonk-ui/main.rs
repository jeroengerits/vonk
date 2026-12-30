use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_ui::{Menu, vertical};

fn benches(c: &mut Criterion) {
    use vonk_ui::widgets::{Input, Theme, Ui, Widget};
    let tree = || {
        Widget::Column(vec![
            Widget::Text(0, "Name".into(), 32),
            Widget::Button(1, "Save".into()),
        ])
    };
    let ready = || {
        let mut ui = Ui::new(tree()).unwrap();
        ui.layout(320, 120);
        ui
    };
    let ui = ready();
    c.bench_function("Ui/new", |b| {
        b.iter_batched(tree, Ui::new, criterion::BatchSize::SmallInput)
    });
    c.bench_function("Ui/layout", |b| {
        b.iter_batched_ref(
            ready,
            |u| u.layout(480, 160),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Ui/input", |b| {
        b.iter_batched_ref(
            ready,
            |u| u.input(Input::Next),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Ui/widget", |b| b.iter(|| ui.widget(black_box(1))));
    c.bench_function("Ui/bounds", |b| b.iter(|| ui.bounds(black_box(1))));
    c.bench_function("Ui/focus", |b| b.iter(|| black_box(&ui).focus()));
    let theme = Theme::default();
    c.bench_function("Ui/paint", |b| b.iter(|| ui.paint(&theme)));
    let rows = vertical::<8>(-5, 0, 20, 24, 10);
    let mut menu = Menu::new(8);
    for index in [0, 1, 3, 4, 7] {
        assert!(menu.set_enabled(index, false));
    }
    let mut last = menu.clone();
    assert!(last.select(6));
    c.bench_function("Menu/new", |b| b.iter(|| Menu::new(black_box(8))));
    c.bench_function("Menu/selected", |b| b.iter(|| black_box(&last).selected()));
    c.bench_function("Menu/activate", |b| b.iter(|| black_box(&last).activate()));
    c.bench_function("Menu/select", |b| {
        b.iter_batched_ref(
            || menu.clone(),
            |m| m.select(5),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Menu/set_enabled", |b| {
        b.iter_batched_ref(
            || last.clone(),
            |m| m.set_enabled(6, false),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Menu/next_item", |b| {
        b.iter_batched_ref(
            || last.clone(),
            |m| m.next_item(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Menu/previous_item", |b| {
        b.iter_batched_ref(
            || menu.clone(),
            |m| m.previous_item(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Menu/hit_test", |b| {
        b.iter(|| menu.hit_test(-5, 60, black_box(&rows)))
    });
    c.bench_function("Menu/vertical", |b| {
        b.iter(|| vertical::<8>(-5, 0, 20, 24, black_box(10)))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
