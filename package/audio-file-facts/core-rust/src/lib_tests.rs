//! Tests of the package over small invented files and made-up tag lists.

/// Import everything public under test.
use super::*;
/// Import the text helpers under test.
use crate::words::{
    clean_text,
    format_time,
    human_size,
};

/// A broken file reads as None and still gives Sound and File groups with Unknown rows.
#[test]
fn a_broken_file_gives_unknown_sound_and_file_rows() {
    let source = Box::new(std::io::Cursor::new(b"not a sound file".to_vec()));
    let facts = read_facts(source, Some("flac"));
    assert!(facts.is_none());
    let app = KnownByTheApp {
        size_bytes: None,
        modified: None,
        created: None,
        duration_secs: None,
        true_peak: "Not measured yet".to_string(),
        playback_level: "Not measured yet".to_string(),
    };
    let groups = ordered_groups(facts.as_ref(), &app);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].heading, "Sound");
    assert_eq!(groups[1].heading, "File");
    assert_eq!(groups[0].rows[0].value, "Unknown");
}

/// The apps' own number words are used as they stand.
#[test]
fn number_words_match_the_apps() {
    assert_eq!(human_size(512), "0.5 KB");
    assert_eq!(human_size(1024 * 1024), "1.0 MB");
    assert_eq!(format_time(187.0), "3:07");
    assert_eq!(clean_text("a\u{7}b\r\nc"), "ab\nc");
}
