use std::any::Any;
use std::sync::OnceLock;

pub static GLOBAL_CONFIG: OnceLock<Box<dyn Any+Send+Sync>> = OnceLock::new();

pub static GLOBAL_DATABASE: OnceLock<sea_orm::DatabaseConnection> = OnceLock::new();
