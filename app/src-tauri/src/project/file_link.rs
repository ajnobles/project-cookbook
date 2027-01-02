//! How a step's link to a file is written in project.json: relative to the project's folder
//! where that also works on the user's other computers, else as a full path.

use std::path::{Component, MAIN_SEPARATOR_STR, Path, PathBuf};

use crate::file_utils::comparable;

/// The link to `file` from a project in `folder`, with "/" on every OS:
/// - "Song.RPP" for a file in the project's folder
/// - "../Shared/Drums.RPP" for one elsewhere in the same projects folder: those move and sync
///   together
/// - a full path for any other. A relative one would break when the project's folder is moved,
///   and there's none between two Windows drives.
///
/// Both paths are full paths. Joining the link to `folder` gives the file again; follow does that.
pub fn link_to(folder: &Path, file: &Path, projects_folders: &[&Path]) -> Result<String, String> {
    let shared = projects_folders
        .iter()
        .any(|p| is_inside(folder, p) && is_inside(file, p));
    let link = if is_inside(file, folder) || shared {
        relative(folder, file)
    } else {
        file.to_str().map(|f| f.replace(MAIN_SEPARATOR_STR, "/"))
    };
    link.ok_or(format!(
        "The name of this file has characters that can't be saved: {}",
        file.display()
    ))
}

/// The full path a link leads to, from a project in `folder`. Without "..": an app might take
/// "Song\..\Shared\Drums.RPP" and "Shared\Drums.RPP" for two files, and open the same one twice.
pub fn follow(folder: &Path, link: &Path) -> PathBuf {
    let mut path = PathBuf::new();
    // join: a link that's a full path replaces the folder
    for part in folder.join(link).components() {
        match part {
            Component::ParentDir => {
                path.pop();
            }
            _ => path.push(part),
        }
    }
    path
}

fn is_inside(path: &Path, folder: &Path) -> bool {
    comparable(path).starts_with(comparable(folder))
}

/// The way from `folder` to `file`: a ".." for each folder to go up, then the way down. None if
/// a name in it isn't valid text.
fn relative(folder: &Path, file: &Path) -> Option<String> {
    // Compared like file names (on Windows without case), but the link keeps the file's own
    let same = |a: &Component, b: &Component| comparable(a.as_ref()) == comparable(b.as_ref());
    let common = folder
        .components()
        .zip(file.components())
        .take_while(|(a, b)| same(a, b))
        .count();
    let up = folder.components().skip(common).map(|_| Some(".."));
    let down = file.components().skip(common).map(|c| c.as_os_str().to_str());
    let parts: Option<Vec<&str>> = up.chain(down).collect();
    Some(parts?.join("/"))
}

#[cfg(test)]
#[path = "../tests/file_link.rs"]
mod tests;
