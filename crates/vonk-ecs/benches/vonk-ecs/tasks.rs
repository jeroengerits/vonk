use criterion::{BatchSize, Criterion};
use vonk_ecs::Tasks;

#[path = "../../tests/support/ready.rs"]
mod ready;

pub fn benches(c: &mut Criterion) {
    let setup = || Tasks::<u32>::new(1, 1).unwrap();
    let pending = || {
        let mut jobs = setup();
        jobs.submit(|| 42).unwrap();
        jobs
    };
    c.bench_function("Tasks/new", |b| {
        b.iter_batched(
            || (),
            |()| Tasks::<u32>::new(1, 1).unwrap(),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Tasks/submit", |b| {
        b.iter_batched_ref(setup, |jobs| jobs.submit(|| 42), BatchSize::PerIteration)
    });
    c.bench_function("Tasks/try_next", |b| {
        b.iter_batched_ref(
            ready::completed_first_job,
            Tasks::try_next,
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Tasks/wait_next", |b| {
        b.iter_batched_ref(pending, Tasks::wait_next, BatchSize::PerIteration)
    });
}
