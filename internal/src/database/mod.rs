pub mod mysql;

use std::error::Error;
use sea_orm::{Database, DatabaseConnection};
use crate::config::database::{DatabaseConfig, DBTYPE};
use url::Url;
use crate::global::{GLOBAL_DATABASE};

pub async fn connect(config: &DatabaseConfig) -> Result<(), Box<dyn Error + Send + Sync>> {
    let base = match &config.dbtype {
        DBTYPE::Mysql=> "mysql://localhost",
        DBTYPE::PostgresSQL => "postgresql://localhost",
    };

    let mut url = Url::parse(base)?;
    url.set_host(Some(&config.host))?;
    url.set_port(Some(config.port)).map_err(|_|"数据库端口无效")?;
    url.set_username(&config.username).map_err(|_|"数据库用户名无效")?;
    url.set_password(Some(&config.password)).map_err(|_|"数据库密码无效")?;
    url.path_segments_mut().map_err(|_|"数据库地址无效")?.clear().push(&config.database);

    let connection = Database::connect(url.as_str()).await?;

    GLOBAL_DATABASE.set(connection).map_err(|_|"数据库初始化失败")?;

    Ok(())
}

