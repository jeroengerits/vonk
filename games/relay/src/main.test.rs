#[test]
fn verify_completes_a_match_with_dummy_devices() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_relay"))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("--verify")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
