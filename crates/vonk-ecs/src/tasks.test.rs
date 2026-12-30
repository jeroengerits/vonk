use std::sync::mpsc;
use vonk_ecs::{TaskError, Tasks};

#[test]
fn worker_errors_distinguish_backpressure_from_failure() {
    assert_eq!(TaskError::Full.to_string(), "task capacity reached");
    assert_eq!(TaskError::Panicked.to_string(), "task panicked");
    assert_eq!(
        TaskError::Disconnected.to_string(),
        "task worker disconnected"
    );
}

#[test]
fn capacity_includes_uncollected_results_and_delivery_is_ordered() {
    let mut jobs = Tasks::new(2, 2).unwrap();
    let (release, gate) = mpsc::channel();
    let (done, signal) = mpsc::channel();
    jobs.submit(move || {
        gate.recv().unwrap();
        1
    })
    .unwrap();
    jobs.submit(move || {
        done.send(()).unwrap();
        2
    })
    .unwrap();
    signal.recv().unwrap();
    assert_eq!(jobs.try_next(), Ok(None));
    assert_eq!(jobs.submit(|| 3), Err(TaskError::Full));
    release.send(()).unwrap();
    assert_eq!(jobs.wait_next(), Ok(Some(1)));
    assert_eq!(jobs.wait_next(), Ok(Some(2)));
    assert_eq!(jobs.wait_next(), Ok(None));
}

#[test]
fn panic_releases_capacity_and_shutdown_finishes_accepted_jobs() {
    assert!(Tasks::<()>::new(0, 1).is_err());
    assert!(Tasks::<()>::new(1, 0).is_err());
    let mut jobs = Tasks::new(1, 1).unwrap();
    jobs.submit(|| panic!("import failed")).unwrap();
    assert_eq!(jobs.wait_next(), Err(TaskError::Panicked));
    let (sent, received) = mpsc::channel();
    jobs.submit(move || sent.send(4).unwrap()).unwrap();
    drop(jobs);
    assert_eq!(received.recv().unwrap(), 4);
}

#[path = "../tests/support/ready.rs"]
mod ready;

#[test]
fn single_slot_reopens_after_waiting_for_the_accepted_job() {
    for (workers, capacity) in [(0, 1), (1, 0)] {
        assert!(matches!(
            Tasks::<u32>::new(workers, capacity),
            Err(error) if error.kind() == std::io::ErrorKind::InvalidInput
        ));
    }
    let mut jobs = Tasks::<u32>::new(1, 1).unwrap();
    assert_eq!(jobs.wait_next(), Ok(None));
    assert_eq!(jobs.submit(|| 42), Ok(()));
    assert_eq!(jobs.submit(|| 99), Err(TaskError::Full));
    assert_eq!(jobs.wait_next(), Ok(Some(42)));
    assert_eq!(jobs.wait_next(), Ok(None));
    assert_eq!(jobs.submit(|| 7), Ok(()));
    assert_eq!(jobs.wait_next(), Ok(Some(7)));
}

#[test]
fn polling_a_completed_job_frees_exactly_one_slot_in_submission_order() {
    let mut jobs = ready::completed_first_job();
    assert_eq!(jobs.submit(|| 7), Err(TaskError::Full));
    assert_eq!(jobs.try_next(), Ok(Some(42)));
    assert_eq!(jobs.submit(|| 7), Ok(()));
    assert_eq!(jobs.submit(|| 8), Err(TaskError::Full));
    assert_eq!(jobs.wait_next(), Ok(Some(99)));
    assert_eq!(jobs.wait_next(), Ok(Some(7)));
    assert_eq!(jobs.try_next(), Ok(None));
}
