use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub address: String,
    pub password: String,
    pub token: String,
    pub account_id: String,
}

fn config_path() -> PathBuf {
    let mut path = dirs::config_dir().expect("could not determine config directory");
    path.push("mail-tm");
    path.push("config.json");
    path
}

pub fn load() -> Option<Config> {
    let path = config_path();
    let data = fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

pub fn save(config: &Config) {
    let path = config_path();
    fs::create_dir_all(path.parent().unwrap()).expect("could not create config directory");
    let data = serde_json::to_string_pretty(config).unwrap();
    fs::write(path, data).expect("could not write config");
}

pub fn clear() {
    let path = config_path();
    if path.exists() {
        fs::remove_file(path).expect("could not remove config");
    }
}
