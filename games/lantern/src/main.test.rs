use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn escape_save_and_replay_across_processes() {
    let dir = tempfile::tempdir().unwrap();
    let play = |script: &str| {
        let mut child = Command::new(env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))))
            .env(
                concat!(env!("CARGO_PKG_NAME"), "_HOME").to_ascii_uppercase(),
                dir.path(),
            )
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{script}").unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    };
    assert!(play("ddssddp").contains("Saved"));
    #[cfg(feature = "debug-tools")]
    {
        let inspect = || {
            let result = Command::new(env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))))
                .env(
                    concat!(env!("CARGO_PKG_NAME"), "_HOME").to_ascii_uppercase(),
                    dir.path(),
                )
                .arg("--inspect=e<")
                .output()
                .unwrap();
            assert!(result.status.success());
            String::from_utf8(result.stdout).unwrap()
        };
        let text = inspect();
        assert!(text.contains("Tick 5/6") && !text.contains("unavailable"));
        let path = dir.path().join("mine.vdg");
        let mut bytes = std::fs::read(&path).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        std::fs::write(&path, bytes).unwrap();
        assert!(inspect().contains("tick: 6"));
        std::fs::remove_file(path).unwrap();
        assert!(inspect().contains("Comparison unavailable"));
    }
    assert!(play("lwwdddd").contains("Escaped in 12 turns"));
    assert!(play("r").contains("Replay matched: 6 turns"));
    assert!(play("........").contains("Caught"));
    assert!(play("q").contains("Best: 12"));
}
