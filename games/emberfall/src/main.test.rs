use std::process::Command;

#[cfg(feature = "desktop")]
#[test]
fn desktop_presents_both_screens_and_exits() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_emberfall"))
        .env("EMBERFALL_HOME", dir.path())
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("--smoke")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("presented title and gameplay at 640x480")
    );
}

#[test]
fn another_process_can_resume_a_recording() {
    let dir = tempfile::tempdir().unwrap();
    for mode in ["--headless", "--verify-save"] {
        let output = Command::new(env!("CARGO_BIN_EXE_emberfall"))
            .env("EMBERFALL_HOME", dir.path())
            .arg(mode)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let message = String::from_utf8(output.stdout).unwrap();
        assert!(message.contains("replay matched"), "{message}");
        assert!(message.contains("board occupied"), "{message}");
    }
}

#[test]
fn unrecognized_arguments_do_not_start_interactive_play() {
    assert!(
        !Command::new(env!("CARGO_BIN_EXE_emberfall"))
            .arg("--invalid")
            .output()
            .unwrap()
            .status
            .success()
    );
}
