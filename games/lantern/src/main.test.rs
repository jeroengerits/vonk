use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn escape_save_and_replay_across_processes() {
    let dir = tempfile::tempdir().unwrap();
    let play = |script: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_lantern"))
            .env("LANTERN_HOME", dir.path())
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
    assert!(play("lwwdddd").contains("Escaped in 12 turns"));
    assert!(play("r").contains("Replay matched: 6 turns"));
    assert!(play("........").contains("Caught"));
    assert!(play("q").contains("Best: 12"));
}
