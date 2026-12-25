#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod environment;
mod settings;

pub use environment::{from_env, from_process};
pub use settings::{ConfigError, Layer, SettingError, Settings, resolve};
