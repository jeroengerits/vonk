use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use emberfall::{Command, Game};
use std::hint::black_box;

fn simulation(c: &mut Criterion) {
    c.bench_function("Game/new", |b| b.iter(|| Game::new(black_box(7))));
    for (name, commands) in [("empty", &[][..]), ("drop", &[Command::Drop][..])] {
        c.bench_function(&format!("Game/tick/{name}"), |b| {
            b.iter_batched_ref(
                || Game::new(7),
                |g| g.tick(black_box(commands)),
                BatchSize::SmallInput,
            );
        });
    }
    let g = Game::new(7);
    macro_rules! read {
        ($($method:ident),*) => {$(
            c.bench_function(concat!("Game/", stringify!($method)), |b| b.iter(|| black_box(&g).$method()));
        )*};
    }
    read!(
        active, landing, preview, board, score, level, lines, is_over
    );
}

criterion_group!(benches, simulation);
criterion_main!(benches);
