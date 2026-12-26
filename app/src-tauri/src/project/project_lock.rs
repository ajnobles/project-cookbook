//! A lock on one project folder while its project.json is saved, so two saves of the same
//! project (two clicks, two copies of the app, or two people on a file server) can't overlap.
//!
//! The lock is a file, project.json.lock, that exists only while a save holds it: it's
//! created only if it isn't there already, and deleted when the save is done.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The lock file in each project folder.
pub const LOCK_FILE: &str = "project.json.lock";

/// A lock file older than this was left by a save that never finished (the app crashed), so
/// it's removed. A save takes milliseconds.
const STALE_AFTER: Duration = Duration::from_secs(300); // 5 minutes

/// Holds the lock until it's dropped (goes out of scope), which deletes the lock file.
pub struct ProjectLock {
    path: PathBuf,
}

impl ProjectLock {
    /// Takes the folder's lock, or fails at once if another save holds it: never waits.
    pub fn try_acquire(folder: &Path) -> Result<ProjectLock, String> {
        let path = folder.join(LOCK_FILE);
        let mut created = create(&path);
        if created
            .as_ref()
            .is_err_and(|e| e.kind() == ErrorKind::AlreadyExists)
            && is_stale(&path)
        {
            created = remove_stale(&path).and_then(|()| create(&path));
        }
        created.map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => format!(
                "Unable to acquire lock for {}. Try again.",
                folder.display()
            ),
            _ => format!("Unable to acquire lock for {}: {e}", folder.display()),
        })?;
        Ok(ProjectLock { path })
    }
}

impl Drop for ProjectLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Creates the lock file, failing with AlreadyExists if it's there. The check and the create
/// are one step for the operating system, so two saves can't both create it.
fn create(path: &Path) -> std::io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map(|_file| ()) // the file only needs to exist: close it at once
}

/// Removes a lock file left by a save that never finished. Already gone is fine: another save
/// removed it first.
fn remove_stale(path: &Path) -> std::io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Whether a lock file is older than STALE_AFTER.
fn is_stale(path: &Path) -> bool {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age > STALE_AFTER)
}

#[cfg(test)]
#[path = "../tests/project_lock.rs"]
mod tests;
