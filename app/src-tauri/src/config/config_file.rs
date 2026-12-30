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
    /// Where the first start takes the settings from: newproject/config.json.
    first_start_source: PathBuf,
}

impl ConfigFile {
    pub fn new(path: PathBuf) -> ConfigFile {
        ConfigFile {
            path,
            first_start_source: newproject_config_path(),
        }
    }

    /// The first start: if there's no settings file yet, makes it from newproject/config.json,
    /// if that's there. Called once, before any command runs, so two commands can't both make
    /// it. (When newproject goes, so does this.)
    pub fn copy_on_first_start(&self) -> Result<(), String> {
        if self.path.exists() || !self.first_start_source.exists() {
            return Ok(());
        }
        let config = self.read_first_start_source()?;
        self.save(&config)
    }

    /// Reads the settings, without writing anything. With no settings file they come from
    /// newproject/config.json if it's there (the first-start copy failed), else they're empty.
    pub fn load(&self) -> Result<Config, String> {
        if self.path.exists() {
            return read(&self.path).map_err(|e| {
                format!("{e} Fix the file, or delete it to start the settings over.")
            });
        }
        if self.first_start_source.exists() {
            return self.read_first_start_source();
        }
        Config::from_json(Value::Object(Default::default())) // no settings yet
    }

    /// Writes the settings, making the settings folder first if need be.
    pub fn save(&self, config: &Config) -> Result<(), String> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)
                .map_err(|e| format!("Couldn't create {}: {e}", folder.display()))?;
        }
        json_utils::write(&self.path, config)
    }

    fn read_first_start_source(&self) -> Result<Config, String> {
        read(&self.first_start_source).map_err(|e| {
            format!("{e} The app's first start copies its settings from it: fix it, then restart.")
        })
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
