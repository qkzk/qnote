use std::env::var;

pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub key_path: String,
    pub cert_path: String,
}

impl Config {
    pub fn from_env() -> Result<Self, &'static str> {
        let Ok(database_url) = var("DATABASE_URL") else {
            return Err("DATABASE_URL environement variable isn't set");
        };
        let Ok(port) = var("PORT") else {
            return Err("PORT environement variable isn't set");
        };
        let port = port
            .parse::<u16>()
            .map_err(|_error| "Error parsing the port from PORT environement variable")?;
        let Ok(key_path) = var("KEY_PATH") else {
            return Err("KEY_PATH environement variable isn't set");
        };
        let Ok(cert_path) = var("CERT_PATH") else {
            return Err("CERT_PATH environement variable isn't set");
        };
        Ok(Self {
            database_url,
            port,
            key_path,
            cert_path,
        })
    }
}
