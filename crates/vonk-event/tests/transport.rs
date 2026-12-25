#![forbid(unsafe_code)]

#[path = "../benches/vonk-event/live.rs"]
mod live;

use live::{Bus, Transport, Vector};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, Stats, StatsAlloc};
use std::{alloc::System, time::Duration};
use vonk_event::{ChannelConfig, Step};

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[test]
fn steady_state_transport_reuses_capacity() {
    let mut batches = (1..=20).rev().map(Duration::from_nanos).collect::<Vec<_>>();
    assert_eq!(live::p95(&mut batches), Duration::from_nanos(19));
    assert_eq!(
        live::p95(&mut [Duration::from_nanos(7)]),
        Duration::from_nanos(7)
    );

    let input = [11_u64, 21, 31, 41, 51, 61, 71];
    let config = ChannelConfig {
        max_pending: input.len(),
        history: 17,
    };
    let mut vector = Vector::new(input.len(), 8);
    let setup = Region::new(ALLOCATOR);
    let mut bus = Bus::new(config, 8);
    live::register_idle_topics(&mut bus.bus);
    let reserved = setup.change();
    assert!(reserved.allocations > 0);

    for tick in 0..4_096 {
        let step = Step::new(tick, 0);
        vector.reset();
        let traffic = Region::new(ALLOCATOR);
        bus.publish(&input);
        bus.commit(step);
        let deliveries = bus.fan_out();
        let measured = traffic.change();
        vector.publish(&input);
        vector.commit(step);
        assert_eq!(vector.fan_out(), 56);
        assert_eq!(deliveries, 56);
        assert_eq!(bus.fan_out(), 0);
        assert_eq!(vector.fan_out(), 0);
        assert_eq!(bus.retained(), config.history.min((tick as usize + 1) * 7));
        let stats = bus.bus.stats::<u64>().unwrap();
        assert_eq!(stats.high_water, 7);
        assert_eq!(stats.pending, 0);
        assert_eq!(stats.evicted, ((tick + 1) * 7).saturating_sub(17));
        if tick >= 8 {
            assert_eq!(measured, Stats::default(), "tick {tick}");
            let now = setup.change();
            assert_eq!(
                now.bytes_allocated - now.bytes_deallocated,
                reserved.bytes_allocated - reserved.bytes_deallocated,
                "tick {tick}"
            );
        }
    }
}
