use serde_json::json;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Debug)]
enum Measurement {
    Cpu(Duration),
    Gpu(Duration),
    Memory(u64),
}

#[derive(Debug)]
struct Event {
    name: &'static str,
    at: Duration,
    measurement: Measurement,
}

/// Bounded, single-thread capture of CPU spans and GPU and memory counters.
///
/// # Examples
/// ```
/// use vonk_debug::Profile;
/// let mut profile = Profile::new(32);
/// let vertices = profile.scope("build", |_| vec![1u8; 128]);
/// profile.memory("vertices", vertices.len() as u64);
/// assert!(profile.trace_json().contains("vertices"));
/// ```
#[derive(Debug)]
pub struct Profile {
    origin: Instant,
    limit: usize,
    events: VecDeque<Event>,
    dropped: u64,
}

impl Profile {
    /// Retains the latest `limit` completed events. Zero disables retention.
    pub fn new(limit: usize) -> Self {
        Self {
            origin: Instant::now(),
            limit,
            events: VecDeque::new(),
            dropped: 0,
        }
    }

    fn record(&mut self, name: &'static str, at: Duration, measurement: Measurement) {
        if self.events.len() == self.limit {
            self.dropped = self.dropped.saturating_add(1);
            if self.limit == 0 {
                return;
            }
            self.events.pop_front();
        }
        self.events.push_back(Event {
            name,
            at,
            measurement,
        });
    }

    /// Measures elapsed host time including nested work and waits, returning the closure result.
    pub fn scope<T>(&mut self, name: &'static str, work: impl FnOnce(&mut Self) -> T) -> T {
        let start = Instant::now();
        let result = work(self);
        self.record(
            name,
            start.duration_since(self.origin),
            Measurement::Cpu(start.elapsed()),
        );
        result
    }

    /// Records a device duration at receipt time, without assuming synchronized clocks.
    pub fn gpu(&mut self, name: &'static str, duration: Duration) {
        self.record(name, self.origin.elapsed(), Measurement::Gpu(duration));
    }

    /// Samples a caller-measured live byte count for a named resource group.
    pub fn memory(&mut self, name: &'static str, bytes: u64) {
        self.record(name, self.origin.elapsed(), Measurement::Memory(bytes));
    }

    /// Exports Chrome Trace Event JSON with microsecond timestamps and a dropped-event count.
    pub fn trace_json(&self) -> String {
        let mut events: Vec<_> = self.events.iter().collect();
        events.sort_by_key(|e| e.at);
        let events = events
            .into_iter()
            .map(|e| {
                let mut item =
                    json!({"name":e.name,"ts":e.at.as_secs_f64()*1e6,"pid":1,"tid":1,"ph":"C"});
                match e.measurement {
                    Measurement::Cpu(d) => {
                        item["cat"] = json!("cpu");
                        item["ph"] = json!("X");
                        item["dur"] = json!(d.as_secs_f64() * 1e6);
                    }
                    Measurement::Gpu(d) => {
                        item["cat"] = json!("gpu");
                        item["args"] =
                            json!({"nanoseconds":u64::try_from(d.as_nanos()).unwrap_or(u64::MAX)});
                    }
                    Measurement::Memory(bytes) => {
                        item["cat"] = json!("memory");
                        item["args"] = json!({"bytes":bytes});
                    }
                }
                item
            })
            .collect::<Vec<_>>();
        json!({"traceEvents":events,"dropped":self.dropped}).to_string()
    }
}
