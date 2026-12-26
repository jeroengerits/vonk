#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use std::{
    env, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitCode, Stdio},
};

const USAGE: &str = "Usage: vonk create [--profile prototype|standard|polished] (\"describe your game\" | --brief FILE) from the Vonk workspace root";
const HELP: &str = "/help: commands; /test: local checks; /quit: exit. Codex receives project context: /review and /balance give advice; /polish and plain edits rebuild and restart. Only run trusted code; local tests and games have your permissions.";
const MAX_BRIEF: usize = 65536;

fn brief(args: &[String]) -> io::Result<String> {
    let invalid = || io::Error::other(USAGE);
    let mut profile = None;
    let mut text = None;
    let mut args = args.iter().map(String::as_str);
    while let Some(arg) = args.next() {
        match arg {
            "--profile" if profile.is_none() => {
                profile = Some(match args.next() {
                    Some("prototype") => "prototype. Demonstrate one mechanic and retry.",
                    Some("standard") => {
                        "standard. Complete a small game with instructions, pause, progression and restart."
                    }
                    Some("polished") => {
                        "polished. Complete a small game with pause, progression and restart. Refine animation, feedback, sound and difficulty. Check readability in busy scenes."
                    }
                    _ => return Err(invalid()),
                });
            }
            "--brief" if text.is_none() => {
                let path = args
                    .next()
                    .filter(|p| !p.starts_with('-'))
                    .ok_or_else(invalid)?;
                if !Path::new(path).is_file() {
                    return Err(io::Error::other("expected a local brief file"));
                }
                let mut bytes = Vec::new();
                fs::File::open(path)?
                    .take(MAX_BRIEF as u64 + 1)
                    .read_to_end(&mut bytes)?;
                text = Some(
                    String::from_utf8(bytes)
                        .map_err(|_| io::Error::other("brief must be UTF-8"))?,
                );
            }
            s if text.is_none() && !s.starts_with('-') => text = Some(s.to_owned()),
            _ => return Err(invalid()),
        }
    }
    let text = text
        .filter(|s| !s.trim().is_empty() && s.len() <= MAX_BRIEF)
        .ok_or_else(invalid)?;
    let profile = profile.unwrap_or(
        "standard. Complete a small game with instructions, pause, progression and restart.",
    );
    Ok(format!("Profile: {profile}\nOriginal brief:\n{text}"))
}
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
        [action, rest @ ..] if action == "create" => brief(rest).and_then(|prompt| create(&prompt)),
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
    eprintln!(
        "Codex receives the brief and edits and may send checkout context to its provider. Generated tests and games run unsandboxed as you."
    );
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
    let mut game = Game::default();
    game.update(
        &project,
        draft.path(),
        prompt,
        "Create a new playable game.",
    )?;
    eprintln!("{HELP}");
    while let Some(edit) = ask("What should change? (/help)")? {
        let result = match edit.as_str() {
            "/quit" => break,
            "" => continue,
            "/help" => {
                eprintln!("{HELP}");
                continue;
            }
            "/test" => {
                check(&project, &project.join("target")).map(|()| eprintln!("Checks passed"))
            }
            "/review" | "/balance" => {
                let scope = if edit == "/balance" {
                    "Focus on tuning, resource budgets and fairness."
                } else {
                    "Review the full game."
                };
                let request = format!(
                    "{}\n{scope}\nSource: {}\n{prompt}",
                    include_str!("../prompts/quality.md"),
                    project.join("src/main.rs").display()
                );
                generate(draft.path(), &request).map(|advice| println!("{}", advice.trim()))
            }
            "/polish" => game.update(
                &project,
                draft.path(),
                prompt,
                "Polish presentation and feedback. Preserve gameplay rules.",
            ),
            s if s.starts_with('/') => Err(io::Error::other("unknown command; try /help")),
            _ => game.update(&project, draft.path(), prompt, &edit),
        };
        if let Err(error) = result {
            eprintln!("Update failed: {error}");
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

#[derive(Default)]
struct Game {
    child: Option<Child>,
    slot: bool,
}

impl Game {
    fn update(
        &mut self,
        project: &Path,
        draft: &Path,
        brief: &str,
        instruction: &str,
    ) -> io::Result<()> {
        let source = project.join("src/main.rs");
        let task = if source.is_file() {
            format!(
                "{}\nCurrent source: {}",
                include_str!("../prompts/refinement.md"),
                source.display()
            )
        } else {
            String::new()
        };
        let request = format!(
            "{}\n{task}\n{brief}\nUser request: {instruction}",
            include_str!("../prompts/generation.md")
        );
        let target = project.join("target");
        let mut feedback = String::new();
        for attempt in 1..=2 {
            eprintln!("Generating game (attempt {attempt})…");
            let output = generate(draft, &format!("{request}\n{feedback}"))?;
            let code = source_code(&output)?;
            fs::write(draft.join("src/main.rs"), code)?;
            match check(draft, &target) {
                Ok(()) => break,
                Err(error) if attempt == 1 => {
                    eprintln!("{error}\nAsking Codex to fix the draft…");
                    feedback = format!(
                        "{}\n{}/src/main.rs:\n{error}",
                        include_str!("../prompts/repair.md"),
                        draft.display()
                    );
                }
                Err(error) => return Err(error),
            }
        }

        let binary = format!("vonk-game{}", env::consts::EXE_SUFFIX);
        let executable = draft.join(format!("play-{}{}", self.slot, env::consts::EXE_SUFFIX));
        fs::copy(target.join("debug").join(binary), &executable)?;
        let child = Command::new(executable.canonicalize()?)
            .current_dir(project)
            .stdin(Stdio::null())
            .spawn()?;
        let mut next = Game {
            child: Some(child),
            slot: !self.slot,
        };
        fs::copy(draft.join("Cargo.lock"), project.join("Cargo.lock"))?;
        fs::rename(draft.join("src/main.rs"), source)?;
        if let Some(child) = &next.child {
            eprintln!("Started game (PID {})", child.id());
        }
        std::mem::swap(self, &mut next);
        Ok(())
    }

    fn stop(&mut self) -> io::Result<()> {
        if let Some(child) = &mut self.child {
            if let Some(status) = child.try_wait()? {
                eprintln!("Game exited with {status}");
            } else {
                child.kill()?;
                child.wait()?;
            }
        }
        self.child = None;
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

fn generate(draft: &Path, request: &str) -> io::Result<String> {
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
    let sent = writeln!(input, "{request}");
    drop(input);
    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Codex failed: {status}. Check `codex login status` and set VONK_MODEL to a model available to your account."
        )));
    }
    sent?;
    fs::read_to_string(response.path())
}

fn source_code(output: &str) -> io::Result<&str> {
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
    Ok(code)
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
