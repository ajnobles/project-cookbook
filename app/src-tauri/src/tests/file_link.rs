//! Tests for project\file_link.rs. The paths are only text: none of them has to exist.

use super::*;

#[cfg(windows)]
const ROOT: &str = "D:\\";
#[cfg(not(windows))]
const ROOT: &str = "/";

fn link(folder: &str, file: &str) -> String {
    let root = Path::new(ROOT);
    let projects = root.join("Projects");
    link_to(&root.join(folder), &root.join(file), &[&projects]).unwrap()
}

#[test]
fn in_the_project_folder() {
    assert_eq!(link("Projects/Song", "Projects/Song/Song.RPP"), "Song.RPP");
    assert_eq!(link("Projects/Song", "Projects/Song/Mix/A.RPP"), "Mix/A.RPP");
    // Also when the project isn't in a projects folder
    assert_eq!(link("Other/Song", "Other/Song/Song.RPP"), "Song.RPP");
}

#[test]
fn elsewhere_in_the_projects_folder() {
    assert_eq!(
        link("Projects/Song", "Projects/Shared/Drums.RPP"),
        "../Shared/Drums.RPP"
    );
    assert_eq!(link("Projects/Album/Song", "Projects/All.RPP"), "../../All.RPP");
    // A folder whose name only starts the same is another folder
    assert_eq!(link("Projects/Song", "Projects/Song 2/B.RPP"), "../Song 2/B.RPP");
}

#[test]
fn anywhere_else_is_a_full_path() {
    let root = ROOT.replace('\\', "/");
    assert_eq!(link("Projects/Song", "Files/A.RPP"), format!("{root}Files/A.RPP"));
    assert_eq!(link("Projects/Song", "Projects 2/A.RPP"), format!("{root}Projects 2/A.RPP"));
    assert_eq!(link("Other/Song", "Projects/A.RPP"), format!("{root}Projects/A.RPP"));
}

#[cfg(windows)]
#[test]
fn windows_drives_and_case() {
    let projects = Path::new("D:\\Projects");
    let folder = Path::new("d:\\projects\\song");
    let link = |file: &str| link_to(folder, Path::new(file), &[projects]).unwrap();
    assert_eq!(link("E:\\Projects\\Song\\A.RPP"), "E:/Projects/Song/A.RPP");
    assert_eq!(link("D:\\Projects\\Song\\A.RPP"), "A.RPP");
    assert_eq!(link("D:/Projects/Shared/A.RPP"), "../Shared/A.RPP");
}

#[test]
fn following_a_link_gives_the_file_again() {
    let root = Path::new(ROOT);
    let projects = root.join("Projects");
    let folder = projects.join("Album/Song");
    for file in ["Projects/Album/Song/A.RPP", "Projects/Shared/A.RPP", "Files/A.RPP"] {
        let file = root.join(file);
        let link = link_to(&folder, &file, &[&projects]).unwrap();
        // Compared as text: as paths, "a/b" and "a\b" would be equal
        let native = crate::file_utils::with_native_separators(&file);
        assert_eq!(follow(&folder, Path::new(&link)).as_os_str(), native.as_os_str());
    }
}
