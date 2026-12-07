use std::any::Any;
use config::{ConfigError};
use serde::de::DeserializeOwned;
use crate::global::GLOBAL_CONFIG;

pub mod loader;
pub mod system;
pub mod database;

pub fn init<T>(path: Option<&str>) -> Result<(),ConfigError>
where T:DeserializeOwned+Any+Send+Sync
{
    let system = loader::load::<T>(path)?;
    GLOBAL_CONFIG.set(Box::new(system)).map_err(|_|ConfigError::Message("Config initialization failed".into()))
}