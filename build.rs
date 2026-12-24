use std::fs::{self};

use dirs::{config_dir, data_dir};

const DEFAULT_CONFIG: &str = r#"
# qnote config file

# Where should the database be stored ? 
# Replace `user` by your username or change it completely.
database_url = "/home/user/.config/qnote/todos.db"
# What port does it use ?
port = 4000
# Where is your certificate private key ?
# Replace `example.com` by your domain name
key_path = "/etc/letsencrypt/live/example.com/privkey.pem"
# Where is your certficate full chain ?
# Replace `example.com` by your domain name
cert_path = "/etc/letsencrypt/live/example.com/fullchain.pem"
"#;

fn main() {
    if let Some(mut config_path) = config_dir() {
        config_path.push("qnote");

        if !config_path.exists() {
            println!("Creating config directory: {:?}", config_path);
            fs::create_dir_all(&config_path).expect("Failed to create config directory");
        }

        let config_file = config_path.join("config.toml");
        if !config_file.exists() {
            fs::write(&config_file, DEFAULT_CONFIG).expect("Failed to create default config.toml");
            println!("Created default config at {:?}", config_file);
        }
    }

    if let Some(mut data_path) = data_dir() {
        data_path.push("qnote");

        let database_file = data_path.join("todos.db");
        if !database_file.exists() {
            fs::File::create(&database_file).expect("Failed to create database file.");
            println!("Created database at {:?}", database_file);
        }

        let upload_folder = data_path.join("upload/");

        if !upload_folder.exists() {
            fs::create_dir_all(&upload_folder).expect("Failed to create upload folder");
            println!("Created upload folder at {:?}", upload_folder);
        }
    }
}
