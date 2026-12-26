#[test]
fn desktop_run_presents_frames_until_crash() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_neon-descent"))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("--verify")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("Completed run:"));
}
