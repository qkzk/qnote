use std::{env, fs, path::PathBuf, process::exit};

use dirs::config_dir;
use serde::Deserialize;

#[derive(Default)]
pub struct Arguments {
    help: bool,
    version: bool,
    config: Option<String>,
}

impl Arguments {
    /// Parse the command line arguments and return the provided config file path, if any.
    /// If the program was started with :
    /// -c or --config <FILE> returns this FILE as an `Option<String>`.
    /// -h or --help : displays help and exits.
    /// -v or --version : displays version and exits.
    /// any other argument : displays an error message and exits.
    pub fn parse() -> Self {
        let mut args = env::args().skip(1);
        let mut help = false;
        let mut version = false;
        let mut config = None;
        if let Some(arg) = args.next() {
            match arg.as_str() {
                "-h" | "--help" => {
                    help = true;
                }
                "-v" | "--version" => {
                    version = true;
                }
                "-c" | "--config" => {
                    if let Some(arg_config) = args.next() {
                        config = Some(arg_config.to_owned());
                    }
                }
                _ => {
                    eprintln!("Unknown argument {}", arg);
                }
            }
        }
        Self {
            help,
            version,
            config,
        }
    }
}

pub fn early_exit(args: &Arguments) {
    if args.help {
        println!("{help}", help = help());
        exit(0)
    } else if args.version {
        let (version, name) = version();
        println!("{name} {version}");
        exit(0)
    }
}

fn version() -> (&'static str, &'static str) {
    (env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_NAME"))
}

fn help() -> &'static str {
    "qnote: a simple note taking & todo server

Once started, visit https://localhost:4000

usage:
qnote -v, --version         print version & exit
qnote -h, --help            print help & exit
qnote -c, --config <path>   use <path> as config file. Defaults to $HOME/.config/qnote/config.toml
"
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub key_path: String,
    pub cert_path: String,
}

impl Config {
    pub fn from_file(args: Arguments) -> Result<Self, &'static str> {
        let config_path = Config::get_config_path(args.config);
        let Ok(contents) = fs::read_to_string(&config_path) else {
            return Err("Coudln't find config path at `$HOME/.config/qnote/config.toml`");
        };
        toml::from_str::<Config>(&contents)
            .map_err(|_| "Error parsing toml content from `$HOME/.config/qnote/config.toml`")
    }

    fn get_config_path(config_file: Option<String>) -> PathBuf {
        if let Some(config_file) = config_file {
            let path = PathBuf::from(config_file);
            if !path.exists() {
                eprintln!("Couldn't find config file {path}", path = path.display());
                exit(2);
            } else {
                println!("Found config file {path}", path = path.display());
            }
            path
        } else {
            let mut path = config_dir().unwrap_or_else(|| PathBuf::from("."));
            path.push("qnote/config.toml");
            println!("Using default config file {path}", path = path.display());
            path
        }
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
