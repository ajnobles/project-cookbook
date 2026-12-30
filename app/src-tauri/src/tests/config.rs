//! Tests for config.rs. Included from there as its `tests` module, so they can use
//! its private items too.

use super::*;
use crate::support::TempDir;
use std::fs;

/// A Config from JSON text, the way ConfigFile::load makes one from a settings file.
fn parse(text: &str) -> Result<Config, String> {
    Config::from_json(serde_json::from_str(text).unwrap())
}

#[test]
fn reads_the_apps_own_names() {
    let config = parse(
        r#"{"projectsFolders": [{"path": "A", "includeSubfolders": true}],
            "apps": {"x": {"path": "X", "name": "X", "projectType": "video",
                           "projectExtensions": ["x"]}}}"#,
    )
    .unwrap();
    assert!(config.projects_folders()[0].include_subfolders());
    assert_eq!(config.app("x").unwrap().project_type, ProjectType::Video);
}

/// newproject's config.json, with its snake_case names, for the first start.
#[test]
fn reads_newprojects_config() {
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
fn projects_folders_must_be_a_list() {
    for text in [r#"{"projects_root": "D:/Projects"}"#, r#"{"projectsFolders": "D:/P"}"#] {
        assert!(error(text).contains("should be a list of folders"));
    }
    let no_path = r#"{"projectsFolders": [{"includeSubfolders": true}]}"#;
    assert!(error(no_path).contains("missing field `path`"));
}

#[test]
fn everything_can_be_left_out() {
    let config = parse("{}").unwrap();
    assert!(config.projects_folders().is_empty());
    assert_eq!(config.app("reaper").unwrap().program, None);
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
    assert!(message.contains("\"projectType\""));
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

/// A projects folder at `path`.
fn folder(path: &str) -> ProjectsFolder {
    ProjectsFolder::new(Path::new(path), false)
}

/// A full path on this OS: D:/<name> on Windows, /<name> elsewhere.
fn full(name: &str) -> String {
    if cfg!(windows) { format!("D:/{name}") } else { format!("/{name}") }
}

#[test]
fn projects_folders_are_checked() {
    let mut config = parse("{}").unwrap();
    assert_eq!(
        config.set_projects_folders(vec![folder("")]),
        Err("A projects folder has no path.".to_string())
    );
    // The same folder, written two ways, is still the same folder
    let twice = vec![folder(&full("Projects")), folder(&format!("{}/", full("Projects")))];
    assert!(config.set_projects_folders(twice).unwrap_err().ends_with("is listed twice in the projects folders."));
    assert!(config.projects_folders().is_empty()); // a refused list changes nothing

    config.set_projects_folders(vec![folder(&full("A")), folder(&full("B"))]).unwrap();
    assert_eq!(config.projects_folders().len(), 2);
}

#[test]
fn projects_folders_need_full_paths() {
    let mut config = parse("{}").unwrap();
    let error = config.set_projects_folders(vec![folder("Demo")]).unwrap_err();
    assert!(error.starts_with("Demo isn't a full path"), "{error}");
    if cfg!(windows) {
        // A drive without the "\" after it is relative too: to that drive's current folder
        assert!(config.set_projects_folders(vec![folder("D:Demo")]).is_err());
    }
    assert!(config.projects_folders().is_empty());
}

#[cfg(windows)]
#[test]
fn projects_folders_ignore_case_on_windows() {
    let mut config = parse("{}").unwrap();
    let twice = vec![folder(r"D:\Audio Projects\Demo"), folder("d:/audio projects/demo")];
    assert!(config.set_projects_folders(twice).unwrap_err().ends_with("is listed twice in the projects folders."));
}

#[test]
fn app_programs_can_be_set_and_cleared() {
    let mut config = parse(r#"{"apps": {"reaper": {"path": "R.exe", "name": "REAPER 7"}}}"#).unwrap();
    config.set_app_program("reaper", Some(PathBuf::from("New.exe"))).unwrap();
    let reaper = config.app("reaper").unwrap();
    assert_eq!(reaper.program.as_deref(), Some(Path::new("New.exe")));
    assert_eq!(reaper.name, "REAPER 7"); // the other settings are kept

    config.set_app_program("reaper", None).unwrap();
    assert_eq!(config.app("reaper").unwrap().program, None);
    assert!(config.app_settings.contains_key("reaper")); // still has its name

    let mut plain = parse(r#"{"apps": {"reaper": {"path": "R.exe"}}}"#).unwrap();
    plain.set_app_program("reaper", None).unwrap();
    assert!(plain.app_settings.is_empty()); // nothing left to write
    assert_eq!(plain.set_app_program("nope", None), Err("Unknown app: nope".to_string()));
}

#[test]
fn saved_settings_read_back_in_the_apps_format() {
    let tmp = TempDir::new("config-file");
    let file = ConfigFile::new(tmp.0.join("settings").join(CONFIG_FILE)); // folder made by save
    let mut config = parse(r#"{"projects_root": [{"path": "A", "include_subfolders": true}]}"#).unwrap();
    config.set_app_program("reaper", Some(PathBuf::from("R.exe"))).unwrap();
    file.save(&config).unwrap();

    let text = fs::read_to_string(tmp.0.join("settings").join(CONFIG_FILE)).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["projectsFolders"], serde_json::json!([{"path": "A", "includeSubfolders": true}]));
    assert_eq!(json["apps"], serde_json::json!({"reaper": {"path": "R.exe"}}));
    // The steps and workflows sit at the top level, beside the other settings
    assert_eq!(json["steps"][0]["id"], "setup");
    assert_eq!(json["workflows"][0]["steps"][3], "export");
    assert_eq!(json["defaultWorkflow"], "standard");
    let loaded = file.load().unwrap();
    assert!(loaded.projects_folders()[0].include_subfolders());
    assert_eq!(loaded.app("reaper").unwrap().program.as_deref(), Some(Path::new("R.exe")));
}
