#[test]
fn smoke_presents_a_dive_without_writing_a_record() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_abyss"))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .env("ABYSS_HOME", "")
        .arg("--smoke")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("Abyss: dive"));
}
