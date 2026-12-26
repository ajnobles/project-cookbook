//! One entry of config.json's projects_root.

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// A folder projects live in. Read only: its fields are private, read through the methods.
#[derive(Deserialize)]
pub struct ProjectsFolder {
    path: PathBuf,
    /// Also look for projects in its subfolders, at any depth. False when left out.
    #[serde(default)]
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

#[cfg(test)]
#[path = "../tests/projects_folder.rs"]
mod tests;
