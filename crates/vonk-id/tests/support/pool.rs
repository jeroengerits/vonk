use vonk_id::{HandlePoolSnapshot, SlotState};

pub fn image() -> HandlePoolSnapshot {
    use SlotState::{Free, Occupied, Retired};
    HandlePoolSnapshot {
        slots: vec![Free(4), Occupied(7), Free(2), Free(5), Retired],
        free: vec![2, 0, 3],
    }
}
