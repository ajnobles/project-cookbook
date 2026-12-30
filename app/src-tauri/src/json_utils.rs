//! Reading and writing JSON files, with a message for the user when that fails.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};

/// Reads a JSON file into any type serde can build from JSON: a struct such as Config, or
/// serde_json::Value for JSON of any shape.
pub fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} has a problem: {e}", path.display()))
}

/// Writes any value serde can turn into JSON, indented, with a newline at the end.
/// The text goes to a temporary file next to it first, which then replaces the file in one
/// step: if the app stops halfway, the old file is still whole.
pub fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let failed = |e: &dyn Display| format!("Couldn't save {}: {e}", path.display());
    let text = serde_json::to_string_pretty(value).map_err(|e| failed(&e))?;
    let temporary = temporary_path(path);
    // On failure the temporary file is removed, so a half-written one isn't left behind (it
    // would also stop a new project's folder from being removed again)
    let remove_temporary = |e: std::io::Error| {
        let _ = fs::remove_file(&temporary);
        failed(&e)
    };
    fs::write(&temporary, text + "\n").map_err(remove_temporary)?;
    fs::rename(&temporary, path).map_err(remove_temporary)
}

/// The file's path with ".tmp" added ("project.json.tmp").
fn temporary_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    PathBuf::from(name)
}

#[cfg(test)]
#[path = "tests/json_utils.rs"]
mod tests;
