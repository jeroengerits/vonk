use vonk_config::{ConfigError, Layer, SettingError, Settings, resolve};

#[derive(Debug)]
struct Limits {
    low: u8,
    high: u8,
    order: Vec<String>,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            low: 1,
            high: 5,
            order: Vec::new(),
        }
    }
}

impl Settings for Limits {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), SettingError> {
        let field = match key {
            "LOW" => &mut self.low,
            "HIGH" => &mut self.high,
            _ => return Err(SettingError::UnknownKey),
        };
        *field = value.parse().map_err(|_| SettingError::InvalidValue)?;
        self.order.push(key.to_owned());
        Ok(())
    }

    fn validate(&self) -> Result<(), SettingError> {
        if self.low > self.high {
            return Err(SettingError::InvalidCombination);
        }
        Ok(())
    }
}

#[test]
fn parsing_and_cross_field_validation_are_separate() {
    let mut settings = Limits::default();
    settings.apply("LOW", "6").unwrap();
    assert_eq!(settings.validate(), Err(SettingError::InvalidCombination));
    settings.apply("LOW", "3").unwrap();
    assert_eq!(settings.validate(), Ok(()));
    assert_eq!(settings.apply("LOW", "x"), Err(SettingError::InvalidValue));
    assert_eq!(settings.low, 3);
}

#[test]
fn overrides_repair_an_intermediate_conflict_before_validation() {
    let result = resolve::<Limits>(&[("LOW", "6")], &[("LOW", "3")]).unwrap();
    assert_eq!((result.low, result.high), (3, 5));
    assert_eq!(result.order, ["LOW", "LOW"]);
}

#[test]
fn final_conflict_leaves_previous_settings_in_use() {
    let current = resolve::<Limits>(&[], &[]).unwrap();
    let replacement = resolve::<Limits>(&[("HIGH", "8")], &[("LOW", "9")]);
    assert_eq!(
        replacement.unwrap_err(),
        ConfigError::Validation(SettingError::InvalidCombination)
    );
    assert_eq!((current.low, current.high), (1, 5));
    assert!(current.order.is_empty());
}

#[test]
fn a_valid_override_cannot_hide_a_parse_error() {
    let error = resolve::<Limits>(&[("LOW", "no")], &[("LOW", "3")]).unwrap_err();
    assert_eq!(
        error,
        ConfigError::Entry {
            layer: Layer::Supplied,
            key: "LOW".into(),
            reason: SettingError::InvalidValue,
        }
    );
}

#[test]
fn duplicate_detection_precedes_parsing_in_each_layer() {
    let entries = [("LOW", "bad"), ("LOW", "3")];
    for (layer, error) in [
        (
            Layer::Supplied,
            resolve::<Limits>(&entries, &[]).unwrap_err(),
        ),
        (
            Layer::Overrides,
            resolve::<Limits>(&[], &entries).unwrap_err(),
        ),
    ] {
        assert_eq!(
            error,
            ConfigError::DuplicateKey {
                layer,
                key: "LOW".into()
            }
        );
    }
}

#[test]
fn each_layer_applies_in_key_order() {
    let a = [("LOW", "2"), ("HIGH", "4")];
    let b = [("HIGH", "4"), ("LOW", "2")];
    for supplied in [a, b] {
        for overrides in [b, a] {
            let result = resolve::<Limits>(&supplied, &overrides).unwrap();
            assert_eq!(result.order, ["HIGH", "LOW", "HIGH", "LOW"]);
        }
    }
}

#[test]
fn malformed_keys_never_reach_the_schema() {
    for key in ["", "4X", "A-B", "A=B", " A", "A ", "🦀", "A\0"] {
        let error = resolve::<Limits>(&[(key, "1")], &[]).unwrap_err();
        assert_eq!(error, ConfigError::InvalidKey(Layer::Supplied));
    }
}

#[path = "../tests/support/health.rs"]
mod health;
use health::Health;

#[test]
fn health_parsing_preserves_the_previous_value_on_error() {
    let mut rules = Health::default();
    rules.apply("HEALTH", "30").unwrap();
    assert_eq!(rules, Health(30));
    assert_eq!(rules.apply("health", "45"), Err(SettingError::UnknownKey));
    assert_eq!(
        rules.apply("HEALTH", "65536"),
        Err(SettingError::InvalidValue)
    );
    assert_eq!(rules, Health(30));
    rules.apply("HEALTH", "65535").unwrap();
    assert_eq!(rules, Health(u16::MAX));
}

#[test]
fn health_validation_runs_after_the_last_override() {
    let mut rules = Health(30);
    assert_eq!(rules.validate(), Ok(()));
    assert_eq!(rules.apply("HEALTH", "0"), Ok(()));
    assert_eq!(rules.validate(), Err(SettingError::InvalidValue));
    let supplied = [("HEALTH", "30")];
    let overrides = [("HEALTH", "45")];
    assert_eq!(resolve::<Health>(&supplied, &[]), Ok(Health(30)));
    assert_eq!(resolve::<Health>(&supplied, &overrides), Ok(Health(45)));
    assert_eq!(
        resolve::<Health>(&[("HEALTH", "0")], &overrides),
        Ok(Health(45))
    );
    assert_eq!(
        resolve::<Health>(&supplied, &[("HEALTH", "0")]),
        Err(ConfigError::Validation(SettingError::InvalidValue))
    );
    let error = resolve::<Health>(&supplied, &[("HEALTH", "private")]).unwrap_err();
    assert_eq!(
        error,
        ConfigError::Entry {
            layer: Layer::Overrides,
            key: "HEALTH".into(),
            reason: SettingError::InvalidValue,
        }
    );
    assert!(!error.to_string().contains("private"));
    assert!(!format!("{error:?}").contains("private"));
}
