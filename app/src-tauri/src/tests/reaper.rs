//! Tests for reaper.rs. Included from there as its `tests` module, so they can use
//! its private items too.

use super::*;
use crate::support::PROJECT;

#[test]
fn reads_the_details() {
    // Projects may have Windows (CRLF) or Unix (LF) line endings; both must read the same
    for text in [PROJECT.to_string(), PROJECT.replace('\n', "\r\n")] {
        let d = read(&text);
        assert_eq!(d.sample_rate, Some(48000));
        assert_eq!(d.start_tempo, Some(148.0));
        assert_eq!(d.start_time_signature.as_deref(), Some("6/4"));
        let tracks: Vec<(&str, bool, bool)> = d
            .tracks
            .iter()
            .map(|t| (t.name.as_str(), t.has_audio, t.has_midi))
            .collect();
        assert_eq!(
            tracks,
            [
                ("Scratch", false, false),
                ("Main Vox (T12)", true, false),
                ("Keys \"Rhodes\"", true, true),
                ("Click", false, false),
            ]
        );
    }
}

#[test]
fn missing_lines_stay_empty() {
    let d = read("<REAPER_PROJECT 0.1\n>\n");
    assert_eq!(d.sample_rate, None);
    assert_eq!(d.start_tempo, None);
    assert_eq!(d.start_time_signature, None);
    assert!(d.tracks.is_empty());
}
