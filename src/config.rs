use serde::Deserialize;

#[derive(Debug,Deserialize)]
pub struct AppConfig {
    pub url: String,   
}