use std::sync::mpsc;
use vonk_ecs::Tasks;

pub fn completed_first_job() -> Tasks<u32> {
    let mut jobs = Tasks::new(1, 2).unwrap();
    let (started, second_job) = mpsc::channel();
    jobs.submit(|| 42).unwrap();
    jobs.submit(move || {
        started.send(()).unwrap();
        99
    })
    .unwrap();
    second_job.recv().unwrap();
    jobs
}
