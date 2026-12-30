use vonk_config::{SettingError, Settings};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Health(pub u16);

impl Settings for Health {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), SettingError> {
        if key != "HEALTH" {
            return Err(SettingError::UnknownKey);
        }
        self.0 = value.parse().map_err(|_| SettingError::InvalidValue)?;
        Ok(())
    }

    fn validate(&self) -> Result<(), SettingError> {
        if self.0 == 0 {
            Err(SettingError::InvalidValue)
        } else {
            Ok(())
        }
    }
}
