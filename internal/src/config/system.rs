use serde::Deserialize;
use crate::config::database::DatabaseConfig;

#[derive(Debug,Deserialize)]
pub struct SystemConfig<T> {
    pub app: T,
    pub database: DatabaseConfig,
}