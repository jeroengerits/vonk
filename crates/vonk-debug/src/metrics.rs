use std::collections::VecDeque;
/// One display frame, with durations in nanoseconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sample {
    /// Time since the previous frame.
    pub interval: u64,
    /// Host update duration.
    pub update: u64,
    /// Drawing duration before presentation.
    pub draw: u64,
    /// Completed simulation steps.
    pub ticks: u32,
}
/// Rolling history with a caller-selected frame limit.
pub struct Metrics {
    history: VecDeque<Sample>,
    limit: usize,
}
impl Metrics {
    /// Zero disables collection.
    pub fn new(limit: usize) -> Self {
        Self {
            history: VecDeque::new(),
            limit,
        }
    }
    /// Evicts the oldest entry when full.
    pub fn push(&mut self, s: Sample) {
        if self.limit == 0 {
            return;
        }
        if self.history.len() == self.limit {
            self.history.pop_front();
        }
        self.history.push_back(s);
    }
    /// Frames in chronological order.
    pub fn samples(&self) -> impl DoubleEndedIterator<Item = &Sample> {
        self.history.iter()
    }
    /// Frames divided by total elapsed seconds, or zero without elapsed time.
    pub fn fps(&self) -> f64 {
        let ns = self.samples().map(|s| u128::from(s.interval)).sum::<u128>();
        if ns == 0 {
            0.
        } else {
            self.history.len() as f64 * 1e9 / ns as f64
        }
    }
}
