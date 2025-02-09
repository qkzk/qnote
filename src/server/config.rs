use std::{fs, path::PathBuf};

use dirs::config_dir;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub key_path: String,
    pub cert_path: String,
}

impl Config {
    pub fn from_file() -> Result<Self, &'static str> {
        let config_path = Config::get_config_path();
        let Ok(contents) = fs::read_to_string(&config_path) else {
            return Err("Coudln't find config path at `$HOME/.config/qnote/config.toml`");
        };
        toml::from_str::<Config>(&contents)
            .map_err(|_| "Error parsing toml content from `$HOME/.config/qnote/config.toml`")
    }

    fn get_config_path() -> PathBuf {
        let mut path = config_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("qnote/config.toml");
        path
    }
}

pub fn get_db_path() -> PathBuf {
    let mut path = config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("qnote/todos.db");
    path
}

pub fn ensure_db_exists(db_str: &str) {
    let db_path = PathBuf::from(db_str);
    if !db_path.exists() {
        println!("Creating database at: {:?}", db_path);
        fs::create_dir_all(db_path.parent().unwrap()).expect("Failed to create config directory");
        fs::File::create(db_path).expect("Failed to create todos.db");
    }
}
