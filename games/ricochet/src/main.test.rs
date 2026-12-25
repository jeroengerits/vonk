#[test]
fn desktop_presents_frames_and_exits() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_ricochet"))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("--smoke")
        .status()
        .unwrap();
    assert!(status.success());
}
