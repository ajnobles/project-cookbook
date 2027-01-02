//! Where the settings file is, and reading and writing it.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

use super::Config;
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

    /// Reads the settings, without writing anything. With no settings file yet they're empty.
    pub fn load(&self) -> Result<Config, String> {
        if !self.path.exists() {
            return Config::from_json(Value::Object(Default::default()));
        }
        read(&self.path)
            .map_err(|e| format!("{e} Fix the file, or delete it to start the settings over."))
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

#[cfg(test)]
#[path = "../tests/config_file.rs"]
mod tests;
