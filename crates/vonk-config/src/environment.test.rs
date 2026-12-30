use std::ffi::OsString;
use std::process::Command;
use vonk_config::{ConfigError, Layer, SettingError, Settings, from_env, from_process};

#[derive(Debug, Default, PartialEq, Eq)]
struct Host {
    name: String,
    port: u16,
}

impl Settings for Host {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), SettingError> {
        match key {
            "NAME" => value.clone_into(&mut self.name),
            "PORT" => self.port = value.parse().map_err(|_| SettingError::InvalidValue)?,
            _ => return Err(SettingError::UnknownKey),
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), SettingError> {
        Ok(())
    }
}

#[test]
fn filtering_preserves_unicode_values_and_overrides_only_matching_keys() {
    let pairs = [
        ("GAME_NAME", " 星 "),
        ("game_PORT", "2"),
        ("XGAME_NAME", "x"),
        ("GAMEPORT", "3"),
    ];
    let host = from_env::<Host>(&[("PORT", "1"), ("NAME", "old")], "GAME_", pairs).unwrap();
    assert_eq!(
        host,
        Host {
            name: " 星 ".into(),
            port: 1
        }
    );
}

#[test]
fn strips_the_exact_prefix_once_without_case_folding() {
    for (name, key) in [("GAME_GAME_PORT", "GAME_PORT"), ("GAME_port", "port")] {
        let error = from_env::<Host>(&[], "GAME_", [(name, "1")]).unwrap_err();
        assert_eq!(
            error,
            ConfigError::Entry {
                layer: Layer::Overrides,
                key: key.into(),
                reason: SettingError::UnknownKey,
            }
        );
    }
}

#[test]
fn rejects_empty_or_malformed_prefixes_and_matching_keys() {
    for prefix in ["", "A=", "9X", "A ", "🦀"] {
        assert_eq!(
            from_env::<Host>(&[], prefix, [("PORT", "1")]),
            Err(ConfigError::InvalidPrefix)
        );
    }
    for key in ["GAME_", "GAME_9", "GAME_PORT ", "GAME_="] {
        assert_eq!(
            from_env::<Host>(&[], "GAME_", [(key, "1")]),
            Err(ConfigError::InvalidKey(Layer::Overrides))
        );
    }
}

#[test]
fn duplicate_rejection_is_independent_of_source_order() {
    for values in [["2", "bad"], ["bad", "2"]] {
        let result = from_env::<Host>(&[], "GAME_", values.map(|v| ("GAME_PORT", v)));
        assert_eq!(
            result,
            Err(ConfigError::DuplicateKey {
                layer: Layer::Overrides,
                key: "PORT".into()
            })
        );
    }
}

#[test]
fn first_error_is_stable_across_all_three_entry_permutations() {
    let pairs = [("GAME_Z", "1"), ("GAME_NAME", "new"), ("GAME_PORT", "bad")];
    for i in 0..3 {
        let mut rotated = pairs;
        rotated.rotate_left(i);
        for _ in 0..2 {
            let result = from_env::<Host>(&[], "GAME_", rotated);
            assert_eq!(
                result,
                Err(ConfigError::Entry {
                    layer: Layer::Overrides,
                    key: "PORT".into(),
                    reason: SettingError::InvalidValue,
                })
            );
            rotated.reverse();
        }
    }
}

#[cfg(unix)]
fn invalid_text() -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(vec![0xff])
}

#[cfg(windows)]
fn invalid_text() -> OsString {
    use std::os::windows::ffi::OsStringExt;
    OsString::from_wide(&[0xd800])
}

#[cfg(any(unix, windows))]
#[test]
fn unicode_is_required_only_for_matching_entries() {
    let mut name = OsString::from("GAME_");
    name.push(invalid_text());
    for pair in [(name, "1".into()), ("GAME_NAME".into(), invalid_text())] {
        assert_eq!(
            from_env::<Host>(&[], "GAME_", [pair]),
            Err(ConfigError::NonUnicode)
        );
    }
    let unrelated = [
        (invalid_text(), invalid_text()),
        (OsString::from("OTHER"), invalid_text()),
    ];
    assert_eq!(
        from_env::<Host>(&[], "GAME_", unrelated),
        Ok(Host::default())
    );
}

#[test]
fn diagnostics_identify_the_field_and_omit_values_and_malformed_text() {
    for (name, expected) in [
        ("GAME_PORT", "override PORT: invalid value"),
        ("GAME_MISSING", "override MISSING: unknown key"),
        ("GAME_PORT=private", "invalid override key"),
    ] {
        let error = from_env::<Host>(&[], "GAME_", [(name, "private")]).unwrap_err();
        assert_eq!(error.to_string(), expected);
        assert!(!format!("{error:?}").contains("private"));
    }
}

#[path = "../tests/support/health.rs"]
mod health;
use health::Health;

#[test]
fn health_environment_strips_only_the_selected_prefix() {
    let supplied = [("HEALTH", "30")];
    let vars = [("GAME_HEALTH", "45"), ("OTHER_HEALTH", "invalid")];
    assert_eq!(from_env::<Health>(&supplied, "GAME_", vars), Ok(Health(45)));
    assert_eq!(from_env::<Health>(&supplied, "NONE_", vars), Ok(Health(30)));
}

#[test]
fn child_reads_real_process_overrides() {
    const CHILD: &str = "VONK_CONFIG_CHILD_TEST";
    if std::env::var_os(CHILD).is_some() {
        let result = from_process::<Host>(&[("PORT", "2")], "GAME_").unwrap();
        assert_eq!(result.port, 42);
        assert_eq!(result.name, "child");
        let supplied = [("HEALTH", "30")];
        assert_eq!(
            from_process::<Health>(&supplied, "VONK_BENCH_"),
            Ok(Health(45))
        );
        assert_eq!(from_process::<Health>(&supplied, "NONE_"), Ok(Health(30)));
        println!("verified child settings");
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_reads_real_process_overrides",
            "--nocapture",
        ])
        .env_clear()
        .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|path| ("LLVM_PROFILE_FILE", path)))
        .env(CHILD, "1")
        .env("GAME_PORT", "42")
        .env("GAME_NAME", "child")
        .env("VONK_BENCH_HEALTH", "45")
        .env("OTHER_PORT", "invalid")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("verified child settings"));
}
