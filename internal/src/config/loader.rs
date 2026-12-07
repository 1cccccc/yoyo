use config::{Config, ConfigError, File, FileFormat};
use serde::de::DeserializeOwned;
use crate::config::system::SystemConfig;

pub fn load<T:DeserializeOwned>(path:Option<&str>) -> Result<SystemConfig<T>,ConfigError>{
    let path = path.unwrap_or("config.toml");

    Config::builder().add_source(File::new(path,FileFormat::Toml)).build()?.try_deserialize()
}