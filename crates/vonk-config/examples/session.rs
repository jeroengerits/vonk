use vonk_config::{ConfigError, SettingError, Settings, from_process};

struct Rules {
    health: u16,
    capacity: u16,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            health: 20,
            capacity: 100,
        }
    }
}

impl Settings for Rules {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), SettingError> {
        let field = match key {
            "HEALTH" => &mut self.health,
            "CAPACITY" => &mut self.capacity,
            _ => return Err(SettingError::UnknownKey),
        };
        *field = value.parse().map_err(|_| SettingError::InvalidValue)?;
        Ok(())
    }

    fn validate(&self) -> Result<(), SettingError> {
        if self.health == 0 {
            return Err(SettingError::InvalidValue);
        }
        if self.health > self.capacity {
            return Err(SettingError::InvalidCombination);
        }
        Ok(())
    }
}

fn main() -> Result<(), ConfigError> {
    let session = from_process::<Rules>(&[("HEALTH", "30")], "VONK_SESSION_")?;
    println!("Starting health: {}/{}", session.health, session.capacity);
    Ok(())
}
