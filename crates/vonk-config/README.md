# vonk-config

`resolve` starts with the game's defaults, applies supplied entries and
then applies overrides. The game's `Settings` implementation parses each
value and validates the result before `resolve` returns it.

```rust
use vonk_config::{ConfigError, SettingError, Settings, from_env};

struct Rules {
    health: u16,
}

impl Default for Rules {
    fn default() -> Self {
        Self { health: 20 }
    }
}

impl Settings for Rules {
    fn apply(&mut self, key: &str, value: &str) -> Result<(), SettingError> {
        match key {
            "HEALTH" => self.health = value.parse().map_err(|_| SettingError::InvalidValue)?,
            _ => return Err(SettingError::UnknownKey),
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), SettingError> {
        if self.health == 0 {
            return Err(SettingError::InvalidValue);
        }
        Ok(())
    }
}

let supplied = [("HEALTH", "25")];
let environment = [("GAME_HEALTH", "30"), ("OTHER_HEALTH", "invalid")];
let rules = from_env::<Rules>(&supplied, "GAME_", environment)?;
assert_eq!(rules.health, 30);
# Ok::<(), ConfigError>(())
```

Use `resolve::<Rules>(&supplied, &[])` for supplied settings alone or
`from_process::<Rules>(&supplied, "GAME_")` to read the current environment.
Only `from_process` reads the host. None of these functions modify it.

Resolve settings once at the application boundary. Persist the resolved
gameplay values with the run so a replay can bypass machine-specific overrides.

## Resolution rules

- Keys and prefixes match `[A-Za-z_][A-Za-z0-9_]*`. Prefix matching is
  literal and case-sensitive. Include the separator in the prefix.
  A matching name must have a valid key after stripping the prefix once.
  Matching names and values must be Unicode. Values reach the parser unchanged.
- Each layer rejects duplicates and applies entries in ascending key order.
  A key may occur once in each layer. Both values must parse. The game
  validates the final candidate once, even when both layers are empty.
- Errors identify the source and key when applicable. They omit values and
  malformed key text. Keep sensitive data in values. Keep `apply` local to
  the candidate and replace live settings only after successful resolution.

## Replay

Store the resolved gameplay fields with the initial session state. Restore
those fields and validate them directly when replaying. Reading the new
host's environment would allow a different machine to change the simulation.
Keep unrelated host preferences and secrets outside the recording.

## Integration and checks

For `vonk_core::config`, enable `data` on `vonk-core`.

```sh
cargo test --locked -p vonk-config
```
