//! What the app knows about Reaper: the options to start it with, and how to read what the
//! app shows from a Reaper project (.RPP). The app only reads projects;
//! newproject is what creates them.
//!
//! An .RPP is text. A block opens with a line "<NAME ..." and closes with a line ">";
//! every other line is a keyword and its values, e.g. "TEMPO 148 6 4 0".

use crate::project::{ProjectDetails, Track};

/// Options for opening a project. -nonewinst uses the Reaper that's already running, if there
/// is one: without it each open starts another Reaper, and the same project open in two could
/// be saved over itself.
pub const OPEN_OPTIONS: &[&str] = &["-nonewinst"];

/// The details of a Reaper project, from its text. A line that's missing or can't be read
/// leaves its detail empty.
pub fn read(text: &str) -> ProjectDetails {
    let mut details = ProjectDetails::default();
    // The names of the blocks we're inside, outermost first: ["REAPER_PROJECT", "TRACK", ...]
    let mut blocks: Vec<&str> = Vec::new();

    for line in text.lines() {
        let line = line.trim();
        if line == ">" {
            blocks.pop();
            continue;
        }
        if let Some(rest) = line.strip_prefix('<') {
            let mut words = rest.split_whitespace();
            let block = words.next().unwrap_or("");
            if block == "TRACK" {
                details.tracks.push(Track::default()); // its NAME line comes next
            } else if block == "SOURCE" && blocks.contains(&"TRACK") {
                // An item's media: "<SOURCE WAVE", "<SOURCE MIDI", ...
                if let (Some(track), Some(kind)) = (details.tracks.last_mut(), words.next()) {
                    match source_kind(kind) {
                        Kind::Audio => track.has_audio = true,
                        Kind::Midi => track.has_midi = true,
                        Kind::Other => {}
                    }
                }
            }
            blocks.push(block);
            continue;
        }

        let (keyword, values) = line.split_once(' ').unwrap_or((line, ""));
        let mut numbers = values.split_whitespace();
        match (blocks.last().copied(), keyword) {
            // The project's starting tempo and time signature; tempo changes after the
            // start are in <TEMPOENVEX, which isn't read.
            (Some("REAPER_PROJECT"), "TEMPO") => {
                details.start_tempo = numbers.next().and_then(|n| n.parse().ok());
                let num: Option<u32> = numbers.next().and_then(|n| n.parse().ok());
                let den: Option<u32> = numbers.next().and_then(|n| n.parse().ok());
                if let (Some(num), Some(den)) = (num, den) {
                    details.start_time_signature = Some(format!("{num}/{den}"));
                }
            }
            (Some("REAPER_PROJECT"), "SAMPLERATE") => {
                details.sample_rate = numbers.next().and_then(|n| n.parse().ok());
            }
            (Some("TRACK"), "NAME") => {
                if let Some(track) = details.tracks.last_mut() {
                    track.name = unquote(values).to_string();
                }
            }
            _ => {}
        }
    }
    details
}

enum Kind {
    Audio,
    Midi,
    Other,
}

/// What a <SOURCE type is. Anything not listed counts as audio (WAVE, MP3, FLAC, ...).
fn source_kind(kind: &str) -> Kind {
    match kind {
        "MIDI" | "MIDIPOOL" => Kind::Midi,
        "CLICK" | "EMPTY" | "VIDEO" | "VIDEOEFFECT" | "SECTION" | "LTC" => Kind::Other,
        _ => Kind::Audio,
    }
}

/// Reaper quotes a value that has spaces, with ", ' or ` (whichever the value doesn't contain).
fn unquote(value: &str) -> &str {
    let value = value.trim();
    for quote in ['"', '\'', '`'] {
        if value.len() >= 2 && value.starts_with(quote) && value.ends_with(quote) {
            return &value[1..value.len() - 1];
        }
    }
    value
}

#[cfg(test)]
#[path = "../tests/reaper.rs"]
mod tests;
