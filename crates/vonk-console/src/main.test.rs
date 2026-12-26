use std::process::Command;

#[test]
fn validate_before_trust() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    std::fs::create_dir_all(dir.join("crates/vonk-core")).unwrap();
    std::fs::write(dir.join("crates/vonk-core/Cargo.toml"), "").unwrap();
    std::fs::write(dir.join("brief"), "dive").unwrap();
    std::fs::write(dir.join("empty"), " ").unwrap();
    std::fs::write(dir.join("binary"), [255]).unwrap();
    std::fs::write(dir.join("huge"), vec![65; 65537]).unwrap();
    for args in [
        &["--profile", "unknown", "game"][..],
        &["--profile", "standard", "--profile", "prototype", "a"],
        &["--brief", "missing"],
        &["--brief", "empty"],
        &["--brief", "huge"],
        &["--brief", "binary"],
        &["--brief", "brief", "extra"],
        &["--brief", "brief", "--brief", "brief"],
        &["--bad"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_vonk"))
            .current_dir(dir)
            .arg("create")
            .args(args)
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(
            !String::from_utf8_lossy(&out.stderr).contains("Trust generated"),
            "{args:?}"
        );
    }
    for profile in ["prototype", "standard", "polished"] {
        let out = Command::new(env!("CARGO_BIN_EXE_vonk"))
            .current_dir(dir)
            .args(["create", "--brief", "brief", "--profile", profile])
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&out.stderr).contains("creation cancelled"));
    }
    assert!(!dir.join("generated").exists());
}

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
    fs::write(core.join("src/lib.rs"), "pub fn value() -> u32 { 42 }").unwrap();
    let generator = root.path().join("codex");
    fs::write(
        &generator,
        r#"#!/bin/sh
set -eu
[ "$2" = "--model" ] && [ "$3" = "test-model" ] || exit 3
while [ "$1" != "-o" ]; do shift; done
request=$(cat)
echo "$request" >> requests
case "$request" in
    *"Review only"*) echo "test advice" > "$2"; exit 0 ;;
    *"repair me"*"Repair the draft"*) version=repaired; expected=42 ;;
    *"repair me"*) echo 'vonk_core #[test]' > "$2"; exit 0 ;;
    *"bad output"*) echo 'not rust' > "$2"; exit 0 ;;
    *"provider error"*) exit 7 ;;
    *"valid edit"*) grep -q 'first' generated/game-1/src/main.rs; version=second; expected=42 ;;
    *"break assertion"*) version=broken; expected=0 ;;
    *"sample brief"*) version=first; expected=42 ;;
    *) exit 2 ;;
esac
cat > "$2" <<EOF
fn main() {
    println!("$version {}", vonk_core::value());
    loop { std::thread::park(); }
}
#[test] fn value() { assert_eq!(vonk_core::value(), $expected); }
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
        .args(["create", "sample brief"])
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
    input.write_all(b"/help\n/test\n/review\n/balance\n/unknown\nbad output\nprovider error\nbreak assertion\nvalid edit\n").unwrap();
    for _ in 0..2 {
        assert_eq!(
            events.recv_timeout(Duration::from_secs(30)).unwrap(),
            "test advice"
        );
    }
    assert_eq!(
        events.recv_timeout(Duration::from_secs(30)).unwrap(),
        "second 42"
    );
    input.write_all(b"repair me\n").unwrap();
    assert_eq!(
        events.recv_timeout(Duration::from_secs(30)).unwrap(),
        "repaired 42"
    );
    input.write_all(b"/quit\n").unwrap();
    let output = child.wait_with_output().unwrap();
    reader.join().unwrap();
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{log}");
    assert_eq!(log.matches("Started").count(), 3, "{log}");
    assert!(
        log.contains("unknown command")
            && log.contains("Codex failed")
            && log.contains("expected Vonk")
    );
    let requests = fs::read_to_string(root.path().join("requests")).unwrap();
    assert_eq!(requests.matches("Repair the draft").count(), 2);
    assert_eq!(requests.matches("Profile: standard").count(), 10);
    assert_eq!(requests.matches("sample brief").count(), 10);
    assert!(!requests.contains("games/"));
    assert!(log.contains("test failed"), "{log}");
    let source = fs::read_to_string(root.path().join("generated/game-1/src/main.rs")).unwrap();
    assert!(source.contains("repaired"));
}
