//! Tests for json_utils.rs. Included from there as its `tests` module, so they can use
//! its private items too.

use super::*;
use crate::support::TempDir;
use std::collections::BTreeMap;

#[test]
fn writes_and_reads_back() {
    let tmp = TempDir::new("json");
    let file = tmp.0.join("x.json");
    let value = BTreeMap::from([("a".to_string(), 1), ("b".to_string(), 2)]);
    write(&file, &value).unwrap();
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "{\n  \"a\": 1,\n  \"b\": 2\n}\n"
    );
    let back: BTreeMap<String, i32> = read(&file).unwrap();
    assert_eq!(back, value);
}

#[test]
fn replaces_the_file_and_leaves_no_temporary() {
    let tmp = TempDir::new("json-replace");
    let file = tmp.0.join("x.json");
    write(&file, &1).unwrap();
    write(&file, &2).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "2\n");
    assert!(!temporary_path(&file).exists());
    assert_eq!(temporary_path(&file), tmp.0.join("x.json.tmp"));
}

#[test]
fn a_failed_write_leaves_no_temporary() {
    let tmp = TempDir::new("json-failed");
    let file = tmp.0.join("x.json");
    // A folder where the file should be: writing the temporary file works, renaming it fails
    fs::create_dir(&file).unwrap();
    assert!(write(&file, &1).is_err());
    assert!(!temporary_path(&file).exists());
}

#[test]
fn problems_name_the_file() {
    let tmp = TempDir::new("json-problems");
    let missing = tmp.0.join("missing.json");
    let error = read::<serde_json::Value>(&missing).unwrap_err();
    assert!(error.starts_with("Couldn't read") && error.contains("missing.json"));

    let broken = tmp.0.join("broken.json");
    fs::write(&broken, "{ not json").unwrap();
    let error = read::<serde_json::Value>(&broken).unwrap_err();
    assert!(error.contains("broken.json has a problem"));
}
