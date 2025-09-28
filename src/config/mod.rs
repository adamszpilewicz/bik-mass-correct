use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
pub struct DbConfig {
    pub schema: String,
    pub table: String,
}

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub input_csv: String,
    pub output_dir: String,
    pub db: DbConfig,
}

pub fn read_config(path: &str) -> AppConfig {
    let content = fs::read_to_string(path).expect("Failed to read config file");
    serde_yaml::from_str(&content).expect("Failed to parse YAML config")
}
