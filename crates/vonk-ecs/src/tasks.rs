//! Background jobs with bounded outstanding work and ordered delivery to ECS systems.

use std::{
    collections::VecDeque,
    fmt, io,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
    thread::{self, JoinHandle},
};

/// A submission or result collection failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskError {
    /// Collect a result before submitting another job.
    Full,
    /// The job unwound. Its position in the result queue has been consumed.
    Panicked,
    /// The worker channel closed unexpectedly.
    Disconnected,
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Full => "task capacity reached",
            Self::Panicked => "task panicked",
            Self::Disconnected => "task worker disconnected",
        })
    }
}
impl std::error::Error for TaskError {}

type Job = Box<dyn FnOnce() + Send>;

/// Fixed workers with a shared limit on queued, running and uncollected jobs.
///
/// Store this queue in game resources. Jobs own their inputs; apply outputs
/// from the schedule thread. Completion timing varies, so record the application
/// tick for replay or wait at a deterministic boundary. Dropping the queue
/// waits for accepted jobs and discards results. Jobs must finish independently
/// of the thread dropping the queue.
///
/// ```
/// use vonk_ecs::Tasks;
/// let mut jobs = Tasks::new(2, 4)?;
/// jobs.submit(|| 6 * 7)?;
/// assert_eq!(jobs.wait_next()?, Some(42));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Tasks<T> {
    sender: Option<Sender<Job>>,
    workers: Vec<JoinHandle<()>>,
    pending: VecDeque<Receiver<Result<T, TaskError>>>,
    capacity: usize,
}

impl<T: Send + 'static> Tasks<T> {
    /// Creates up to `workers` threads, capped by the number of outstanding jobs.
    ///
    /// # Errors
    /// Rejects zero limits and propagates worker creation failures.
    pub fn new(workers: usize, capacity: usize) -> io::Result<Self> {
        if workers == 0 || capacity == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "worker count and capacity must be positive",
            ));
        }
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut tasks = Self {
            sender: Some(sender),
            workers: Vec::new(),
            pending: VecDeque::new(),
            capacity,
        };
        for _ in 0..workers.min(capacity) {
            let queue = Arc::clone(&receiver);
            tasks.workers.push(thread::Builder::new().spawn(move || {
                loop {
                    let job = queue.lock().unwrap_or_else(|e| e.into_inner()).recv();
                    let Ok(job) = job else { break };
                    job();
                }
            })?);
        }
        Ok(tasks)
    }

    /// Enqueues owned work without waiting for capacity.
    ///
    /// # Errors
    /// Returns [`TaskError::Full`] or [`TaskError::Disconnected`] without accepting the job.
    pub fn submit(&mut self, job: impl FnOnce() -> T + Send + 'static) -> Result<(), TaskError> {
        if self.pending.len() >= self.capacity {
            return Err(TaskError::Full);
        }
        let (send, result) = mpsc::channel();
        self.sender
            .as_ref()
            .ok_or(TaskError::Disconnected)?
            .send(Box::new(move || {
                let value = catch_unwind(AssertUnwindSafe(job)).map_err(|_| TaskError::Panicked);
                let _ = send.send(value);
            }))
            .map_err(|_| TaskError::Disconnected)?;
        self.pending.push_back(result);
        Ok(())
    }

    /// Collects the oldest job, returning `None` when empty or still running.
    ///
    /// # Errors
    /// Consumes the oldest slot and reports an unwind or lost worker.
    pub fn try_next(&mut self) -> Result<Option<T>, TaskError> {
        let Some(first) = self.pending.front() else {
            return Ok(None);
        };
        let result = match first.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return Ok(None),
            Err(TryRecvError::Disconnected) => Err(TaskError::Disconnected),
        };
        self.pending.pop_front();
        result.map(Some)
    }

    /// Waits for the oldest job, returning `None` immediately for an empty queue.
    ///
    /// # Errors
    /// Consumes the oldest slot and reports an unwind or lost worker.
    pub fn wait_next(&mut self) -> Result<Option<T>, TaskError> {
        let Some(first) = self.pending.pop_front() else {
            return Ok(None);
        };
        first.recv().map_err(|_| TaskError::Disconnected)?.map(Some)
    }
}

impl<T> Drop for Tasks<T> {
    fn drop(&mut self) {
        drop(self.sender.take());
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}
