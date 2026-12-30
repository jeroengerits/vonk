#[path = "../examples/rollback.rs"]
mod arena;

#[test]
fn corrected_ecs_snapshots_and_outcomes_match_uninterrupted_execution() {
    arena::main().unwrap();
}
