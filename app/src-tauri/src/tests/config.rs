//! Tests for config.rs. Included from there as its `tests` module, so they can use
//! its private items too.

use super::*;

/// A Config from JSON text, the way load() makes one from config.json.
fn parse(text: &str) -> Result<Config, String> {
    from_json(serde_json::from_str(text).unwrap())
}

#[test]
fn reads_folders_and_apps() {
    let config = parse(
        r#"{"//": ["notes"], "templates_dir": "T",
            "projects_root": [{"path": "A"}, {"path": "B", "include_subfolders": true}],
            "apps": {"reaper": {"path": "R.exe"}}}"#,
    )
    .unwrap();
    let folders: Vec<(&Path, bool)> = config
        .projects_folders()
        .iter()
        .map(|f| (f.path(), f.include_subfolders()))
        .collect();
    assert_eq!(folders, [(Path::new("A"), false), (Path::new("B"), true)]);
    let reaper = config.app("reaper").unwrap();
    assert_eq!(reaper.name, "Reaper");
    assert_eq!(reaper.project_type, ProjectType::Audio);
    assert_eq!(reaper.program.as_deref(), Some(Path::new("R.exe")));
    assert!(config.app("other").is_err());
}

#[test]
fn apps_can_be_left_out() {
    let config = parse(r#"{"projects_root": []}"#).unwrap();
    // Still listed, just without a program
    let reaper = config.app("reaper").unwrap();
    assert_eq!(reaper.program, None);
    assert!(reaper.open(Path::new("x.rpp")).is_err());
}

/// The message parse gives for text it should refuse.
fn error(text: &str) -> String {
    match parse(text) {
        Ok(_) => panic!("expected an error for {text}"),
        Err(message) => message,
    }
}

#[test]
fn projects_root_must_be_a_list() {
    for text in [r#"{"projects_root": "D:/Projects"}"#, "{}"] {
        assert!(error(text).contains("should be a list of folders"));
    }
    let no_path = r#"{"projects_root": [{"include_subfolders": true}]}"#;
    assert!(error(no_path).contains("missing field `path`"));
}

#[test]
fn app_needs_a_path() {
    let no_path = r#"{"projects_root": [], "apps": {"reaper": {}}}"#;
    assert!(error(no_path).contains("missing field `path`"));
}

#[test]
fn config_can_add_and_change_apps() {
    let config = parse(
        r#"{"projects_root": [], "apps": {
            "reaper": {"path": "R.exe", "name": "REAPER 7"},
            "ableton": {"path": "A.exe", "name": "Ableton Live", "project_type": "audio",
                        "project_extensions": [".als"]}}}"#,
    )
    .unwrap();
    let ids: Vec<&str> = config.apps().iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["reaper", "ableton"]);
    assert_eq!(config.app("reaper").unwrap().name, "REAPER 7");
    let ableton = config.app("ableton").unwrap();
    assert_eq!(ableton.project_type, ProjectType::Audio);
    assert!(ableton.opens(Path::new("Song.als")));
    assert_eq!(ableton.program.as_deref(), Some(Path::new("A.exe")));
}

#[test]
fn an_unknown_app_needs_its_details() {
    let message = error(r#"{"projects_root": [], "apps": {"ableton": {"path": "A.exe"}}}"#);
    assert!(message.contains("ableton isn't built in"));
    let bad_type = r#"{"projects_root": [], "apps": {"x": {"path": "X", "name": "X",
                      "project_type": "midi", "project_extensions": ["x"]}}}"#;
    assert!(error(bad_type).contains("unknown variant `midi`"));
}

#[cfg(windows)]
#[test]
fn projects_folders_get_native_separators() {
    let config = parse(r#"{"projects_root": [{"path": "D:/Audio Projects/Demo/"}]}"#).unwrap();
    let folder = config.projects_folders()[0].path().join("Song");
    assert_eq!(folder.to_str(), Some(r"D:\Audio Projects\Demo\Song"));
}
