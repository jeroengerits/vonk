#[test]
fn smoke_presents_a_dive_without_writing_a_record() {
    let out = std::process::Command::new(env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))))
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .env(
            concat!(env!("CARGO_PKG_NAME"), "_HOME").to_ascii_uppercase(),
            "",
        )
        .arg("--smoke")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout
            .to_ascii_lowercase()
            .starts_with(concat!(env!("CARGO_PKG_NAME"), ": dive"))
    );
}
