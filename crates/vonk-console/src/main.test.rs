use std::process::Command;

#[test]
fn rejects_empty_requests() {
    let output = Command::new(env!("CARGO_BIN_EXE_vonk"))
        .args(["create", "  "])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("vonk create"));
}

#[cfg(unix)]
#[test]
fn checks_each_edit_and_restarts_only_after_success() {
    use std::{
        fs,
        io::{BufRead, BufReader, Write},
        os::unix::fs::PermissionsExt,
        process::Stdio,
        sync::mpsc,
        thread,
        time::Duration,
    };
    let root = tempfile::tempdir().unwrap();
    let core = root.path().join("crates/vonk-core");
    fs::create_dir_all(core.join("src")).unwrap();
    fs::write(
        core.join("Cargo.toml"),
        "[package]\nname='vonk-core'\nversion='0.1.0'\n[features]\ndesktop=[]\n",
    )
    .unwrap();
    fs::write(core.join("src/lib.rs"), "pub fn score() -> u32 { 42 }").unwrap();
    let generator = root.path().join("codex");
    fs::write(
        &generator,
        r#"#!/bin/sh
set -eu
[ "$2" = "--model" ] && [ "$3" = "test-model" ] || exit 3
while [ "$1" != "-o" ]; do shift; done
request=$(cat)
case "$request" in
    *"add stars"*) grep -q 'first' generated/game-1/src/main.rs; version=second; score=42 ;;
    *"break scoring"*) version=broken; score=0 ;;
    *"falling moons"*) version=first; score=42 ;;
    *) exit 2 ;;
esac
cat > "$2" <<EOF
fn main() {
    println!("$version {}", vonk_core::score());
    loop { std::thread::park(); }
}
#[test] fn score() { assert_eq!(vonk_core::score(), $score); }
EOF
"#,
    )
    .unwrap();
    fs::set_permissions(&generator, fs::Permissions::from_mode(0o755)).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vonk"))
        .current_dir(root.path())
        .env("VONK_MODEL", "test-model")
        .env(
            "PATH",
            format!(
                "{}:{}",
                root.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .args(["create", "falling moons"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (sender, events) = mpsc::channel();
    let reader = thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            sender.send(line.unwrap()).unwrap();
        }
    });
    input.write_all(b"yes\n").unwrap();
    assert_eq!(
        events.recv_timeout(Duration::from_secs(30)).unwrap(),
        "first 42"
    );
    input.write_all(b"break scoring\nadd stars\n").unwrap();
    assert_eq!(
        events.recv_timeout(Duration::from_secs(30)).unwrap(),
        "second 42"
    );
    input.write_all(b"/quit\n").unwrap();
    let output = child.wait_with_output().unwrap();
    reader.join().unwrap();
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{log}");
    assert_eq!(log.matches("Started").count(), 2, "{log}");
    assert!(log.contains("test failed"), "{log}");
    let source = fs::read_to_string(root.path().join("generated/game-1/src/main.rs")).unwrap();
    assert!(source.contains("second"));
}
