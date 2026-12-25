#[path = "../examples/arena.rs"]
mod arena;
#[test]
fn replay_and_restore() {
    arena::main();
}
