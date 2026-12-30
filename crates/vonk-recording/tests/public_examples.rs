#[path = "../examples/record_replay.rs"]
pub mod record_replay;

#[test]
fn replay_example_reconstructs_the_live_run() {
    assert!(
        include_str!("../README.md")
            .contains("cargo run --locked -p vonk-recording --example record_replay")
    );
    record_replay::main().unwrap();
}
