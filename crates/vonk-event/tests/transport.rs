#![forbid(unsafe_code)]

use stats_alloc::{INSTRUMENTED_SYSTEM, Region, Stats, StatsAlloc};
use std::alloc::System;
use vonk_event::{ChannelConfig, EventBus, Start, Step};

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[test]
fn steady_state_transport_reuses_capacity() {
    let input = [11_u64, 21, 31, 41, 51, 61, 71];
    let config = ChannelConfig {
        max_pending: input.len(),
        history: 17,
    };
    let setup = Region::new(ALLOCATOR);
    let mut bus = EventBus::new();
    bus.register::<u64>(config).unwrap();
    let mut readers = std::array::from_fn::<_, 8, _>(|_| bus.subscribe::<u64>(Start::Now).unwrap());
    register_idle_topics(&mut bus);
    let reserved = setup.change();
    assert!(reserved.allocations > 0);

    for tick in 0..4_096 {
        let step = Step::new(tick, 0);
        let traffic = Region::new(ALLOCATOR);
        for event in input {
            bus.try_publish(event).unwrap();
        }
        bus.commit(step).unwrap();
        for reader in &mut readers {
            let events = bus.read(reader).unwrap().map(|record| *record.event);
            assert!(events.eq(input));
            assert_eq!(bus.read(reader).unwrap().count(), 0);
        }
        let measured = traffic.change();
        let stats = bus.stats::<u64>().unwrap();
        assert_eq!(stats.retained, config.history.min((tick as usize + 1) * 7));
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

fn register_idle_topics(bus: &mut EventBus) {
    struct Idle<const N: usize>;
    let config = ChannelConfig {
        max_pending: 1,
        history: 1,
    };
    macro_rules! register {
        ($($n:literal),*) => {
            $(bus.register::<Idle<$n>>(config).unwrap();)*
        };
    }
    register!(
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31
    );
}
