//! Tests for file_utils.rs.

use super::*;
use crate::support::{TempDir, write};
use std::fs;
use std::path::Path;

/// Whether the entry with this name in dir is hidden.
fn hidden(dir: &Path, name: &str) -> bool {
    let entry = fs::read_dir(dir)
        .unwrap()
        .flatten()
        .find(|e| e.file_name() == name)
        .unwrap();
    is_hidden(&entry)
}

#[test]
fn dot_names_are_hidden() {
    let tmp = TempDir::new("hidden-dot");
    write(&tmp.0.join("Song.RPP"), "");
    write(&tmp.0.join("._Song.RPP"), "");
    assert!(!hidden(&tmp.0, "Song.RPP"));
    assert!(hidden(&tmp.0, "._Song.RPP"));
}

// TODO: a macOS test: a file made hidden with `chflags hidden` is hidden.
#[cfg(windows)]
#[test]
fn windows_hidden_attribute_is_hidden() {
    let tmp = TempDir::new("hidden-attribute");
    let file = tmp.0.join("Song.RPP");
    write(&file, "");
    let status = std::process::Command::new("attrib")
        .arg("+h")
        .arg(&file)
        .status()
        .unwrap();
    assert!(status.success());
    assert!(hidden(&tmp.0, "Song.RPP"));
}

#[cfg(windows)]
#[test]
fn native_separators() {
    assert_eq!(
        with_native_separators(Path::new("D:/Audio Projects\\Song")),
        Path::new("D:\\Audio Projects\\Song").as_os_str()
    );
}
