use std::{hint::black_box, time::Duration};
use vonk_event::{ChannelConfig, Event, EventBus, Start, Step, Subscription};

pub(super) fn p95(samples: &mut [Duration]) -> Duration {
    samples.sort_unstable();
    samples[(samples.len() * 95).div_ceil(100) - 1]
}

pub(super) fn register_idle_topics(bus: &mut EventBus) {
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

pub(super) trait Transport<E> {
    fn reset(&mut self) {}
    fn publish(&mut self, input: &[E]);
    fn commit(&mut self, step: Step);
    fn fan_out(&mut self) -> usize;
    fn retained(&self) -> usize;
}

pub(super) struct Bus<E> {
    pub(super) bus: EventBus,
    readers: Vec<Subscription<E>>,
}

impl<E: Event> Bus<E> {
    pub(super) fn new(config: ChannelConfig, readers: usize) -> Self {
        let mut bus = EventBus::new();
        bus.register::<E>(config).unwrap();
        let readers = (0..readers)
            .map(|_| bus.subscribe(Start::Now).unwrap())
            .collect();
        Self { bus, readers }
    }
}

impl<E: Copy + Event> Transport<E> for Bus<E> {
    fn publish(&mut self, input: &[E]) {
        for &event in input {
            self.bus.try_publish(event).unwrap();
        }
    }

    fn commit(&mut self, step: Step) {
        self.bus.commit(step).unwrap();
    }

    fn fan_out(&mut self) -> usize {
        let mut count = 0;
        for reader in &mut self.readers {
            for record in self.bus.read(reader).unwrap() {
                black_box(record.event);
                count += 1;
            }
        }
        count
    }

    fn retained(&self) -> usize {
        self.bus.stats::<E>().unwrap().retained
    }
}

pub(super) struct Vector<E> {
    events: Vec<E>,
    visible: usize,
    cursors: Vec<usize>,
}

impl<E> Vector<E> {
    pub(super) fn new(capacity: usize, readers: usize) -> Self {
        Self {
            events: Vec::with_capacity(capacity),
            visible: 0,
            cursors: vec![0; readers],
        }
    }
}

impl<E: Copy> Transport<E> for Vector<E> {
    fn reset(&mut self) {
        self.events.clear();
        self.visible = 0;
        self.cursors.fill(0);
    }

    fn publish(&mut self, input: &[E]) {
        for &event in input {
            self.events.push(event);
        }
    }

    fn commit(&mut self, _: Step) {
        self.visible = self.events.len();
    }

    fn fan_out(&mut self) -> usize {
        let mut count = 0;
        for cursor in &mut self.cursors {
            for event in &self.events[*cursor..self.visible] {
                black_box(event);
                *cursor += 1;
                count += 1;
            }
        }
        count
    }

    fn retained(&self) -> usize {
        self.visible
    }
}
