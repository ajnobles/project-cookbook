//! Tests for config/config_file.rs. Included from there as its `tests` module, so they can
//! use its private items too.

use super::*;
use crate::support::TempDir;

/// A settings file in tmp whose first start copies from `source` instead of newproject's.
fn config_file(tmp: &TempDir, source: &str) -> ConfigFile {
    ConfigFile {
        path: tmp.0.join("settings").join("config.json"),
        first_start_source: tmp.0.join(source),
    }
}

#[test]
fn first_start_copies_newprojects_settings_once() {
    let tmp = TempDir::new("first-start");
    fs::write(tmp.0.join("newproject.json"), r#"{"projects_root": [{"path": "A"}]}"#).unwrap();
    let file = config_file(&tmp, "newproject.json");
    // Before the copy, load reads the source and writes nothing
    assert_eq!(file.load().unwrap().projects_folders().len(), 1);
    assert!(!file.path.exists());

    file.copy_on_first_start().unwrap();
    assert!(fs::read_to_string(&file.path).unwrap().contains("projectsFolders"));
    // Once the file is there, the source is never read again
    fs::write(tmp.0.join("newproject.json"), "{ not json").unwrap();
    file.copy_on_first_start().unwrap();
    assert_eq!(file.load().unwrap().projects_folders().len(), 1);
}

#[test]
fn no_source_means_empty_settings() {
    let tmp = TempDir::new("no-source");
    let file = config_file(&tmp, "missing.json");
    file.copy_on_first_start().unwrap();
    assert!(!file.path.exists());
    assert!(file.load().unwrap().projects_folders().is_empty());
}

#[test]
fn broken_settings_say_what_to_do() {
    let tmp = TempDir::new("broken-settings");
    fs::write(tmp.0.join("newproject.json"), "{ not json").unwrap();
    let file = config_file(&tmp, "newproject.json");
    assert!(file.copy_on_first_start().unwrap_err().ends_with("fix it, then restart."));
    assert!(file.load().err().unwrap().ends_with("fix it, then restart."));

    fs::create_dir_all(file.path.parent().unwrap()).unwrap();
    fs::write(&file.path, "{ not json").unwrap();
    assert!(file.load().err().unwrap().ends_with("delete it to start the settings over."));
}
