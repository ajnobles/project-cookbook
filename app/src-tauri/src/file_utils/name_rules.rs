//! Which names a file or folder may have so it works on Windows, macOS and Linux alike: a
//! folder may be synced to a computer running another OS. The same rules as newproject's
//! checkProjectName (newproject/ts/newproject.ts and newproject.py).

use std::path::Path;

/// Characters Windows refuses in a file or folder name. macOS (":" and "/") and Linux ("/")
/// refuse only characters in this list too. Control characters (tabs, newlines) are refused
/// everywhere and checked separately.
const FORBIDDEN_CHARS: &str = "<>:\"/\\|?*";

/// Device names Windows reserves, with or without an extension: CON, con.txt, ...
const WINDOWS_RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Longest file name: 255 UTF-16 characters on Windows, 255 bytes of UTF-8 on macOS and Linux.
const MAX_NAME_LENGTH: usize = 255;

/// Longest full path Windows programs can count on (260 including a hidden end marker).
const MAX_PATH_LENGTH: usize = 259;

/// Fails, with a message for the user, unless `name` works as a file or folder name on every OS.
pub fn check_name(name: &str) -> Result<(), String> {
    
    if name.trim().is_empty() {
        return Err("The name can't be empty.".to_string());
    }
    
    if name.chars().any(|c| (c as u32) < 32) {
        return Err("The name can't contain tabs or other control characters.".to_string());
    }
    
    if name != name.trim() {
        return Err("The name can't start or end with a space.".to_string());
    }
    
    if name == "." || name == ".." {
        return Err("The name can't be . or ..".to_string());
    }
    
    let bad: Vec<char> = name.chars().filter(|c| FORBIDDEN_CHARS.contains(*c)).collect();
    if !bad.is_empty() {
        // Each one once, in the order they come in the name
        let bad: Vec<String> = unique(bad).iter().map(char::to_string).collect();
        return Err(format!("The name can't contain {} on Windows.", bad.join(" ")));
    }
    
    if name.ends_with('.') {
        return Err("The name can't end with a dot on Windows.".to_string());
    }
    
    let before_dot = name.split('.').next().unwrap_or(name);
    if WINDOWS_RESERVED.contains(&before_dot.to_uppercase().as_str()) {
        return Err(format!(
            "'{name}' is a reserved name on Windows; pick another name."
        ));
    }
    
    if windows_length(name) > MAX_NAME_LENGTH {
        return Err("The name is too long for Windows.".to_string());
    }
    
    if name.len() > MAX_NAME_LENGTH {
        return Err("The name is too long for macOS and Linux.".to_string());
    }
    Ok(())
}

/// Fails if `path` is too long for Windows. Give it the longest path that will be written.
pub fn check_path_length(path: &Path) -> Result<(), String> {
    if windows_length(&path.to_string_lossy()) > MAX_PATH_LENGTH {
        return Err(format!(
            "The name is too long for this folder: {} would be over \
             {MAX_PATH_LENGTH} characters, which Windows doesn't allow.",
            path.display()
        ));
    }
    Ok(())
}

/// A name's length as Windows counts it: in UTF-16 units, so "é" is 1 and an emoji is 2.
fn windows_length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The characters with each one kept once, in their first order.
fn unique(chars: Vec<char>) -> Vec<char> {
    let mut seen = Vec::new();
    for c in chars {
        if !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen
}

#[cfg(test)]
#[path = "../tests/name_rules.rs"]
mod tests;
