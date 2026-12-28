//! Tests for file_utils/name_rules.rs.

use super::*;

#[test]
fn good_names() {
    for name in ["Song", "My Song 2", "Café", "a.b", "CONSOLE", "Song (live)"] {
        assert_eq!(check_name(name), Ok(()), "{name}");
    }
}

#[test]
fn bad_names() {
    let cases = [
        ("", "The name can't be empty."),
        ("   ", "The name can't be empty."),
        ("a\tb", "The name can't contain tabs or other control characters."),
        (" Song", "The name can't start or end with a space."),
        ("Song ", "The name can't start or end with a space."),
        ("..", "The name can't be . or .."),
        ("a/b:c/", "The name can't contain / : on Windows."),
        ("Song.", "The name can't end with a dot on Windows."),
        ("con", "'con' is a reserved name on Windows; pick another name."),
        ("LPT1.txt", "'LPT1.txt' is a reserved name on Windows; pick another name."),
    ];
    for (name, message) in cases {
        assert_eq!(check_name(name), Err(message.to_string()), "{name:?}");
    }
}

#[test]
fn length_limits() {
    assert!(check_name(&"a".repeat(255)).is_ok());
    assert_eq!(
        check_name(&"a".repeat(256)),
        Err("The name is too long for Windows.".to_string())
    );
    // "é" is 1 unit for Windows but 2 bytes for macOS and Linux
    assert_eq!(
        check_name(&"é".repeat(200)),
        Err("The name is too long for macOS and Linux.".to_string())
    );
}

#[test]
fn path_length() {
    assert!(check_path_length(Path::new(&"a".repeat(259))).is_ok());
    assert!(check_path_length(Path::new(&"a".repeat(260))).is_err());
}
