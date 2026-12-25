#[path = "../examples/headless.rs"]
pub mod headless;
#[path = "../examples/record_replay.rs"]
pub mod recording;

#[test]
fn documented_public_examples_compile_and_run() {
    let guide = include_str!("../README.md");
    for example in ["headless", "record_replay"] {
        assert!(
            guide.contains(&format!("cargo run -p vonk-event --example {example}")),
            "missing command for {example}"
        );
    }
    headless::main().unwrap();
    recording::run().unwrap();
}
