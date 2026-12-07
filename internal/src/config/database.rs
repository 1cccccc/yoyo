use serde::Deserialize;

#[derive(Debug,Deserialize)]
pub enum DBTYPE {
    Mysql,
    PostgresSQL
}

#[derive(Debug,Deserialize)]
pub struct DatabaseConfig {
    pub dbtype: DBTYPE,
    pub host:String,
    pub port:u16,
    pub username:String,
    pub password:String,
    pub database:String,
}