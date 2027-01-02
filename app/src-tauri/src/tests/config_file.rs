//! Tests for config/config_file.rs. Included from there as its `tests` module, so they can
//! use its private items too.

use super::*;
use crate::support::TempDir;

#[test]
fn no_settings_file_means_empty_settings() {
    let tmp = TempDir::new("no-settings");
    let file = ConfigFile::new(tmp.0.join("settings").join("config.json"));
    assert!(file.load().unwrap().projects_folders().is_empty());
    assert!(!file.path.exists()); // reading writes nothing
}

#[test]
fn broken_settings_say_what_to_do() {
    let tmp = TempDir::new("broken-settings");
    let file = ConfigFile::new(tmp.0.join("config.json"));
    fs::write(&file.path, "{ not json").unwrap();
    assert!(file.load().err().unwrap().ends_with("delete it to start the settings over."));
}
