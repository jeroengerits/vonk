use vonk_config::{ConfigError, Layer, SettingError, Settings, from_env, from_process, resolve};

#[derive(Debug, Default, PartialEq, Eq)]
struct Rules(u8);

impl Settings for Rules {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), SettingError> {
        if key != "LIMIT" {
            return Err(SettingError::UnknownKey);
        }
        self.0 = value.parse().map_err(|_| SettingError::InvalidValue)?;
        Ok(())
    }

    fn validate(&self) -> Result<(), SettingError> {
        if self.0 == 0 {
            return Err(SettingError::InvalidValue);
        }
        Ok(())
    }
}

#[test]
fn root_exports_support_error_propagation() {
    fn is_error<E: std::error::Error + Send + Sync + 'static>() {}
    is_error::<ConfigError>();
    is_error::<SettingError>();
    assert_eq!(
        from_process::<Rules>(&[], ""),
        Err(ConfigError::InvalidPrefix)
    );
    assert_eq!(
        resolve::<Rules>(&[], &[]),
        Err(ConfigError::Validation(SettingError::InvalidValue))
    );
    assert_eq!(
        resolve::<Rules>(&[("BAD", "1")], &[]),
        Err(ConfigError::Entry {
            layer: Layer::Supplied,
            key: "BAD".into(),
            reason: SettingError::UnknownKey,
        })
    );
}

#[test]
fn diagnostics_preserve_typed_causes_without_leaking_input() {
    use std::error::Error;
    let bad_value = resolve::<Rules>(&[("LIMIT", "private")], &[]).unwrap_err();
    let conflict = ConfigError::Validation(SettingError::InvalidCombination);
    for (error, cause, message) in [
        (
            bad_value,
            SettingError::InvalidValue,
            "supplied LIMIT: invalid value",
        ),
        (
            conflict,
            SettingError::InvalidCombination,
            "configuration validation failed: incompatible settings",
        ),
    ] {
        assert_eq!(error.to_string(), message);
        assert_eq!(
            error.source().unwrap().downcast_ref::<SettingError>(),
            Some(&cause)
        );
    }
    let duplicate = resolve::<Rules>(&[], &[("LIMIT", "private"), ("LIMIT", "42")]).unwrap_err();
    assert_eq!(duplicate.to_string(), "duplicate override key LIMIT");
    for error in [
        duplicate,
        ConfigError::NonUnicode,
        ConfigError::InvalidPrefix,
    ] {
        assert!(error.source().is_none());
        assert!(!error.to_string().contains("private"));
    }
}

#[test]
fn replay_keeps_owned_rules_when_the_next_host_changes() -> Result<(), ConfigError> {
    let supplied = [("LIMIT", "20")];
    let saved = from_env::<Rules>(&supplied, "APP_", [("APP_LIMIT", String::from("30"))])?;
    let next = from_env::<Rules>(&supplied, "APP_", [("APP_LIMIT", "90")])?;
    assert_eq!(next, Rules(90));
    assert_eq!(saved, Rules(30));
    Ok(())
}
