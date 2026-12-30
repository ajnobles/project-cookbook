//! Where the settings file is, and reading and writing it.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

use super::{Config, newproject_config_path};
use crate::json_utils;

/// The app's settings file. Made once at start-up, when Tauri can tell where the user's app
/// settings folder is, and handed to the commands by Tauri (see main.rs).
pub struct ConfigFile {
    path: PathBuf,
}

impl ConfigFile {
    pub fn new(path: PathBuf) -> ConfigFile {
        ConfigFile { path }
    }

    /// Reads the settings. Before the file exists (the first start) they come from
    /// newproject/config.json if it's there, and are saved to the file; else they're empty.
    pub fn load(&self) -> Result<Config, String> {
        if self.path.exists() {
            return read(&self.path);
        }
        let newproject = newproject_config_path();
        if !newproject.exists() {
            return Config::from_json(Value::Object(Default::default())); // no settings yet
        }
        let config = read(&newproject)?;
        self.save(&config)?;
        Ok(config)
    }

    /// Writes the settings, making the settings folder first if need be.
    pub fn save(&self, config: &Config) -> Result<(), String> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)
                .map_err(|e| format!("Couldn't create {}: {e}", folder.display()))?;
        }
        json_utils::write(&self.path, config)
    }
}

/// A settings file's Config, with the file's path in any message.
fn read(path: &Path) -> Result<Config, String> {
    let json = json_utils::read(path)?;
    Config::from_json(json).map_err(|e| format!("{}: {e}", path.display()))
}
