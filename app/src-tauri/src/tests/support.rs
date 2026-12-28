//! Helpers shared by the tests in this folder. Only compiled for `cargo test`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::config;
use crate::external_app::ExternalApp;

/// A small Reaper project (sample.rpp, next to this file). include_str! puts the file's text
/// into the test program when it's compiled.
pub const PROJECT: &str = include_str!("sample.rpp");

/// The built-in apps, with no programs set.
pub fn apps() -> Vec<ExternalApp> {
    config::built_in_apps()
}

/// Writes a file, making its folders first.
pub fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A fresh, empty folder for one test, removed when the test ends (even if it fails).
pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new(name: &str) -> TempDir {
        let dir =
            std::env::temp_dir().join(format!("project-cookbook-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
