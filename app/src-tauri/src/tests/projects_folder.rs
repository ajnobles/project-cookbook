//! Test helpers for config/projects_folder.rs. Included from there as its `tests` module, so
//! they can set its private fields.

use super::*;

/// The tests make projects folders without a config.json.
impl ProjectsFolder {
    pub fn new(path: &Path, include_subfolders: bool) -> ProjectsFolder {
        ProjectsFolder {
            path: path.to_path_buf(),
            include_subfolders,
        }
    }
}
