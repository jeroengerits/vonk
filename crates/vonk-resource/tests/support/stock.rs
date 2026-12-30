use vonk_resource::ResourceStore;

pub const INPUTS: [(i32, u64); 2] = [(0, 10), (0, 20)];
pub const OUTPUTS: [(&str, [(i32, u64); 3]); 3] = [
    ("success", [(1, 2), (0, 5), (1, 3)]),
    ("exact_capacity", [(1, 2), (0, 5), (1, 8)]),
    ("rollback", [(1, 2), (0, 5), (1, 10)]),
];

pub fn store() -> ResourceStore<i32> {
    let mut store = ResourceStore::new();
    store.declare(0, "g", 100).unwrap();
    store.declare(1, "bar", 10).unwrap();
    store.produce(0, 50).unwrap();
    store
}
