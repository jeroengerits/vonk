#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitCode, Stdio},
};

const USAGE: &str = "Usage: vonk create \"describe your game\" (from the Vonk workspace root)";
const MANIFEST: &str = r#"[workspace]

[package]
name = "vonk-game"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
vonk-core = { path = "../../crates/vonk-core", features = ["desktop"] }
"#;

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let result = match args.as_slice() {
        [help] if matches!(help.as_str(), "-h" | "--help") => {
            println!("{USAGE}");
            Ok(())
        }
        [action, prompt] if action == "create" && !prompt.trim().is_empty() => create(prompt),
        _ => Err(io::Error::other(USAGE)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vonk: {error}");
            ExitCode::FAILURE
        }
    }
}

fn ask(question: &str) -> io::Result<Option<String>> {
    eprint!("{question} ");
    io::stderr().flush()?;
    let mut line = String::new();
    Ok((io::stdin().read_line(&mut line)? != 0).then(|| line.trim().to_owned()))
}

fn create(prompt: &str) -> io::Result<()> {
    if !Path::new("crates/vonk-core/Cargo.toml").is_file() {
        return Err(io::Error::other(
            "run vonk create from the Vonk workspace root",
        ));
    }
    eprintln!("Codex can read this checkout. Generated tests and games run unsandboxed as you.");
    if !matches!(
        ask("Trust generated code for this session? [y/N]")?.as_deref(),
        Some("yes" | "y")
    ) {
        return Err(io::Error::other("creation cancelled"));
    }
    let project = new_project()?;
    eprintln!("Project: {}", project.display());
    let draft = tempfile::tempdir_in("generated")?;
    fs::create_dir(draft.path().join("src"))?;
    fs::write(draft.path().join("Cargo.toml"), MANIFEST)?;
    let mut game = Game(None);
    game.update(&project, draft.path(), prompt)?;
    while let Some(edit) = ask("What should change? (/quit to stop)")? {
        match edit.as_str() {
            "/quit" => break,
            "" => continue,
            _ => {
                if let Err(error) = game.update(&project, draft.path(), &edit) {
                    eprintln!("Update failed: {error}");
                }
            }
        }
    }
    game.stop()
}

fn new_project() -> io::Result<PathBuf> {
    fs::create_dir_all("generated")?;
    for id in 1_u64.. {
        let project = env::current_dir()?.join(format!("generated/game-{id}"));
        match fs::create_dir(&project) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            result => result?,
        }
        fs::create_dir(project.join("src"))?;
        fs::write(project.join("Cargo.toml"), MANIFEST)?;
        return Ok(project);
    }
    Err(io::Error::other("no available game directory"))
}

struct Game(Option<Child>);

impl Game {
    fn update(&mut self, project: &Path, draft: &Path, instruction: &str) -> io::Result<()> {
        let source = project.join("src/main.rs");
        let task = if source.is_file() {
            format!(
                "Read {} and revise it, preserving unrelated behavior.",
                source.display()
            )
        } else {
            "Create a new playable game.".to_owned()
        };
        let request = format!("{task} User request: {instruction}");
        let target = project.join("target");
        let mut feedback = String::new();
        for attempt in 1..=2 {
            eprintln!("Generating game (attempt {attempt})…");
            let code = generate(draft, &request, &feedback)?;
            fs::write(draft.join("src/main.rs"), code)?;
            match check(draft, &target) {
                Ok(()) => break,
                Err(error) if attempt == 1 => {
                    eprintln!("{error}\nAsking Codex to fix the draft…");
                    feedback = format!(
                        "Repair the draft at {}/src/main.rs:\n{error}",
                        draft.display()
                    );
                }
                Err(error) => return Err(error),
            }
        }

        let binary = format!("vonk-game{}", env::consts::EXE_SUFFIX);
        let executable = draft.join(format!("play{}", env::consts::EXE_SUFFIX));
        let next = draft.join("next");
        fs::copy(target.join("debug").join(binary), &next)?;
        fs::copy(draft.join("Cargo.lock"), project.join("Cargo.lock"))?;
        self.stop()?;
        fs::rename(next, &executable)?;
        fs::rename(draft.join("src/main.rs"), source)?;
        let child = Command::new(executable.canonicalize()?)
            .current_dir(project)
            .stdin(Stdio::null())
            .spawn()?;
        eprintln!("Started game (PID {})", child.id());
        self.0 = Some(child);
        Ok(())
    }

    fn stop(&mut self) -> io::Result<()> {
        if let Some(child) = &mut self.0 {
            if let Some(status) = child.try_wait()? {
                eprintln!("Game exited with {status}");
            } else {
                child.kill()?;
                child.wait()?;
            }
        }
        self.0 = None;
        Ok(())
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        if let Err(error) = self.stop() {
            eprintln!("Could not stop game: {error}");
        }
    }
}

fn generate(draft: &Path, request: &str, feedback: &str) -> io::Result<String> {
    let response = tempfile::NamedTempFile::new_in(draft)?;
    let mut command = Command::new("codex");
    command.arg("exec");
    if let Some(model) = env::var_os("VONK_MODEL").filter(|value| !value.is_empty()) {
        command.arg("--model").arg(model);
    }
    let mut child = command
        .args(["--sandbox", "read-only", "-o"])
        .arg(response.path())
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|error| {
            io::Error::other(format!(
                "could not start codex; install Codex CLI and sign in: {error}"
            ))
        })?;
    let mut input = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("missing Codex input"))?;
    let sent = writeln!(input, "Return ONLY complete Rust 2024 src/main.rs, no markdown. Do not edit files or run builds.
Use only std and vonk_core with desktop enabled. Inspect games/ricochet/src/main.rs and crates/vonk-runtime/src for actual APIs.
Make an original, self-contained graphical game using vonk_core::runtime::run, keyboard controls, visible instructions and procedural graphics.
Include meaningful headless #[test] gameplay tests. No external assets, unsafe code, filesystem, network, subprocesses or stdin.
{request}
{feedback}");
    drop(input);
    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Codex failed: {status}. Check `codex login status` and set VONK_MODEL to a model available to your account."
        )));
    }
    sent?;
    let output = fs::read_to_string(response.path())?;
    let code = output.trim();
    let code = code
        .strip_prefix("```rust")
        .or_else(|| code.strip_prefix("```"))
        .and_then(|body| body.strip_suffix("```"))
        .unwrap_or(code)
        .trim();
    if !code.contains("vonk_core") || !code.contains("#[test]") {
        return Err(io::Error::other(
            "expected Vonk game source with gameplay tests from Codex",
        ));
    }
    Ok(code.to_owned())
}

fn check(draft: &Path, target: &Path) -> io::Result<()> {
    for step in ["build", "test"] {
        eprintln!("cargo {step}…");
        let output = Command::new("cargo")
            .current_dir(draft)
            .args([step, "--bin", "vonk-game", "--target-dir"])
            .arg(target)
            .output()?;
        if !output.status.success() {
            let report = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stderr),
                String::from_utf8_lossy(&output.stdout)
            );
            let tail = report.ceil_char_boundary(report.len().saturating_sub(8000));
            return Err(io::Error::other(format!(
                "cargo {step} failed: {}\n{}",
                output.status,
                &report[tail..]
            )));
        }
        if step == "test"
            && !String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line.starts_with("test ") && line.ends_with(" ... ok"))
        {
            return Err(io::Error::other(
                "cargo test failed: no passing gameplay tests",
            ));
        }
    }
    Ok(())
}
