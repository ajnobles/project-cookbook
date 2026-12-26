//! Small helpers for files and folders.

use std::fs::DirEntry;

/// Whether a file or folder is hidden: its name starts with "." on any OS (macOS leaves
/// "._Song.RPP" files on shared and USB drives, which Windows sees too), or the OS marks it
/// hidden: the Hidden attribute on Windows, the hidden flag (chflags hidden) on macOS.
pub fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.') || marked_hidden(entry)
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
