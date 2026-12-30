//! Small helpers for files and folders.

mod name_rules;

use std::fs::DirEntry;
use std::path::{Path, PathBuf};
use std::process::Command;

pub use name_rules::{check_name, check_path_length};

/// The program that shows a folder in the OS's file manager.
#[cfg(windows)]
const FILE_MANAGER: &str = "explorer";
#[cfg(target_os = "macos")]
const FILE_MANAGER: &str = "open";
#[cfg(not(any(windows, target_os = "macos")))]
const FILE_MANAGER: &str = "xdg-open"; // opens the user's own file manager on Linux

/// Whether a file or folder is hidden: its name starts with "." on any OS (macOS leaves
/// "._Song.RPP" files on shared and USB drives, which Windows sees too), or the OS marks it
/// hidden: the Hidden attribute on Windows, the hidden flag (chflags hidden) on macOS.
pub fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.') || marked_hidden(entry)
}

/// Shows a folder in the OS's file manager (Explorer, Finder, ...). Doesn't wait for it.
pub fn open_folder(folder: &Path) -> Result<(), String> {
    if !folder.is_dir() {
        return Err(format!("Folder not found: {}", folder.display()));
    }
    Command::new(FILE_MANAGER)
        .arg(with_native_separators(folder))
        .spawn()
        .map_err(|e| format!("Couldn't open {}: {e}", folder.display()))?;
    Ok(())
}

/// The path with the OS's own separators. A path from config.json may use "/" on Windows
/// ("D:/Projects\Song"), which Explorer doesn't understand (it opens Documents instead) and
/// which looks inconsistent in messages. Rebuilding the path from its parts puts "\" between
/// them.
pub fn with_native_separators(path: &Path) -> PathBuf {
    path.components().collect()
}

/// Whether two paths name the same file or folder, going by their text (neither needs to
/// exist). On Windows names ignore case, so "D:\Projects" and "d:/projects/" are the same;
/// elsewhere the case must match.
pub fn same_path(a: &Path, b: &Path) -> bool {
    comparable(a) == comparable(b)
}

/// The path in a form to compare or sort paths by, the way same_path compares them: the OS's
/// own separators and no trailing separator, and on Windows lowercase.
#[cfg(windows)]
pub fn comparable(path: &Path) -> PathBuf {
    let text = with_native_separators(path)
        .to_string_lossy()
        .to_lowercase();
    PathBuf::from(text)
}

#[cfg(not(windows))]
pub fn comparable(path: &Path) -> PathBuf {
    with_native_separators(path)
}

#[cfg(windows)]
fn marked_hidden(entry: &DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    entry
        .metadata()
        .is_ok_and(|m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0)
}

#[cfg(target_os = "macos")]
fn marked_hidden(entry: &DirEntry) -> bool {
    use std::os::macos::fs::MetadataExt;
    const UF_HIDDEN: u32 = 0x8000;
    entry
        .metadata()
        .is_ok_and(|m| m.st_flags() & UF_HIDDEN != 0)
}

/// Other systems (Linux) mark nothing: only the name counts.
#[cfg(not(any(windows, target_os = "macos")))]
fn marked_hidden(_entry: &DirEntry) -> bool {
    false
}

#[cfg(test)]
#[path = "tests/file_utils.rs"]
mod tests;
