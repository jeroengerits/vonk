use vonk_event::{ChannelConfig, EventBus, Start, Step, Subscription, diagnostics::Inspector};

pub fn lagged() -> (EventBus, Subscription<u8>, Inspector<u8>) {
    let mut bus = EventBus::new();
    bus.register::<u8>(ChannelConfig {
        max_pending: 2,
        history: 2,
    })
    .unwrap();
    let cursor = bus.subscribe(Start::Now).unwrap();
    let inspector = Inspector::new(&bus, Start::Now, 2).unwrap();
    for (tick, value) in [(1, 10u8), (2, 20), (3, 30)] {
        bus.try_publish(value).unwrap();
        bus.commit(Step::new(tick, 0)).unwrap();
    }
    (bus, cursor, inspector)
}
