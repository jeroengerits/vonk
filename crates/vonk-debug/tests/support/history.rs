use vonk_debug::{Metrics, Sample};

pub fn history() -> Metrics {
    let mut metrics = Metrics::new(60);
    for i in 1..=60 {
        metrics.push(Sample {
            interval: if i % 2 == 0 { 30_000_000 } else { 10_000_000 },
            update: i * 5_000,
            draw: i * 8_000,
            ticks: if i % 2 == 0 { 2 } else { 1 },
        });
    }
    metrics
}
