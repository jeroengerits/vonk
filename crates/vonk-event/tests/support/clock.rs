use vonk_event::scheduler::{ScheduleHandle, TickScheduler};

pub fn at_four() -> TickScheduler<u8> {
    let mut scheduler = TickScheduler::new(16);
    scheduler.advance_to(4).unwrap();
    scheduler
}

pub fn pending() -> (TickScheduler<u8>, ScheduleHandle) {
    let mut scheduler = at_four();
    scheduler.schedule_at(9, 30).unwrap();
    let first = scheduler.schedule_at(7, 10).unwrap();
    scheduler.schedule_at(7, 20).unwrap();
    let removed = scheduler.schedule_at(8, 40).unwrap();
    scheduler.cancel(&removed).unwrap();
    (scheduler, first)
}
