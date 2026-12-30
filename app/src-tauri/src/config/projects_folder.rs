//! One entry of the settings' projectsFolders.

use serde::{Deserialize, Deserializer, Serialize};
use std::path::{Path, PathBuf};

use crate::file_utils;

/// A folder projects live in. The same shape in the settings file and for the window. Its
/// fields are private, read through the methods.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ProjectsFolder {
    /// With the OS's own separators, whichever the settings or the window use.
    #[serde(deserialize_with = "native_path")]
    path: PathBuf,
    /// Also look for projects in its subfolders, at any depth. False when left out. The alias
    /// accepts newproject's name for it.
    #[serde(default, alias = "include_subfolders")]
    include_subfolders: bool,
}

impl ProjectsFolder {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn include_subfolders(&self) -> bool {
        self.include_subfolders
    }
}

/// Reads a path and gives it the OS's own separators: "D:/Projects" becomes "D:\Projects" on
/// Windows, so a project folder made from it ("D:\Projects\Song") and the messages that show
/// it don't mix "/" and "\". serde calls this for the `path` field; `'de` is the lifetime of
/// the JSON being read.
fn native_path<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PathBuf, D::Error> {
    let path = PathBuf::deserialize(deserializer)?;
    Ok(file_utils::with_native_separators(&path))
}

#[cfg(test)]
#[path = "../tests/projects_folder.rs"]
mod tests;
