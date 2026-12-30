use vonk_debug::*;
#[path = "../tests/support/history.rs"]
mod history;

#[test]
fn alternating_intervals_evict_only_the_oldest_sample() {
    let mut history = history::history();
    assert_eq!(history.fps(), 50.);
    assert_eq!(history.samples().count(), 60);
    for (i, s) in history.samples().enumerate() {
        assert_eq!(s.update, (i as u64 + 1) * 5000);
        assert_eq!(s.ticks, if i % 2 == 0 { 1 } else { 2 });
    }
    let next = Sample {
        interval: 16_666_667,
        update: 100_000,
        draw: 250_000,
        ticks: 1,
    };
    history.push(next);
    let intervals: Vec<_> = history.samples().map(|s| s.interval).collect();
    assert_eq!(intervals.len(), 60);
    assert_eq!(intervals[0], 30_000_000);
    assert_eq!(intervals[59], 16_666_667);
    assert_eq!(history.samples().next().unwrap().update, 10_000);
    assert_eq!(history.samples().next_back().unwrap().draw, 250_000);
    let mut disabled = Metrics::new(0);
    disabled.push(next);
    assert!(disabled.samples().next().is_none());
    assert_eq!(disabled.fps(), 0.);
    let mut fresh = Metrics::new(60);
    assert!(fresh.samples().next().is_none());
    for ticks in 0..=60 {
        fresh.push(Sample { ticks, ..next });
    }
    assert!(fresh.samples().map(|s| s.ticks).eq(1..=60));
}
#[test]
fn weighted_fps_wraps() {
    let mut m = Metrics::new(2);
    for (ns, expected) in [(0, 0.), (10_000_000, 200.), (30_000_000, 50.)] {
        m.push(Sample {
            interval: ns,
            ..Default::default()
        });
        assert_eq!(m.fps(), expected);
    }
    assert_eq!(m.samples().count(), 2);
}
