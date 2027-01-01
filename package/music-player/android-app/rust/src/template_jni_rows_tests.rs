//! Unit tests of the row field split and single evaluation in `template_jni_rows.rs`.
//!
//! What:
//! the tests check that a display path becomes the same title,
//! file name,
//! extension and folder fields Android used,
//! that measure text fills length and exact peak,
//! and that the single evaluator reports shown and refused outcomes.
//! Why:
//! the template engine lives in the shared crate,
//! and the row adapter must keep the same field rules the app already had.

/// Import the row helpers under test.
use super::*;

/// A display path with a nested folder becomes the expected title,
/// file,
/// extension and folder.
#[test]
fn track_fields_split_the_same_way_as_the_android_fields() {
    let fields = track_fields_for_row("Camellia/Album/Disc 1/03 Song.v2.flac", "Disc 1");
    assert_eq!(fields.title, "03 Song.v2");
    assert_eq!(fields.file, "03 Song.v2");
    assert_eq!(fields.ext, "flac");
    assert_eq!(fields.folder, "Disc 1");
    assert_eq!(fields.path, "Camellia/Album/Disc 1/03 Song.v2.flac");
}

/// A hidden file keeps its whole name and has no extension.
#[test]
fn a_hidden_name_keeps_its_whole_file_and_empty_extension() {
    let fields = track_fields_for_row("Camellia/.hidden", "Camellia");
    assert_eq!(fields.title, ".hidden");
    assert_eq!(fields.file, ".hidden");
    assert_eq!(fields.ext, "");
}

/// A row with a measure gets the duration number and exact peak text from the shared rule.
#[test]
fn a_measured_row_carries_length_and_exact_peak_text() {
    let fields = fields_of_row(
        "Camellia/Song.flac",
        "Camellia",
        275.0,
        true,
        -1.2,
        true,
        true,
    );
    assert_eq!(fields.len, Some(275.0));
    assert_eq!(fields.peak, Some(String::from("−1.2 dBTP")));
}

/// A sampled peak stays out of the row fields while its duration remains.
#[test]
fn a_sampled_peak_is_left_out_of_the_row_fields() {
    let fields = fields_of_row(
        "Camellia/Song.flac",
        "Camellia",
        275.0,
        true,
        -1.2,
        true,
        false,
    );
    assert_eq!(fields.len, Some(275.0));
    assert_eq!(fields.peak, None);
}

/// One template evaluated for a track returns a shown reply with the text.
#[test]
fn single_evaluation_returns_shown_text() {
    let reply = evaluate_one(
        "$mi(title)$",
        false,
        "Song",
        "Song",
        "flac",
        "Camellia",
        "Camellia/Song.flac",
        false,
        0.0,
        false,
        "",
        false,
        0,
        false,
        0,
    );
    assert_eq!(reply, "SSong");
}

/// A refused template returns the refusal prefix without text.
#[test]
fn single_evaluation_returns_refused_prefix() {
    let reply = evaluate_one(
        "$mi(nope)$",
        false,
        "Song",
        "Song",
        "flac",
        "Camellia",
        "Camellia/Song.flac",
        false,
        0.0,
        false,
        "",
        false,
        0,
        false,
        0,
    );
    assert_eq!(reply, "R");
}

/// The caret rule accepts a caret inside a formula and rejects one outside.
#[test]
fn caret_inside_formula_follows_the_formula_span() {
    assert!(inside_formula("a$mi(title)$", 3));
    assert!(!inside_formula("a$mi(title)$", 0));
}

/// The row batch answers one line per row,
/// empty for a refused template.
#[test]
fn row_batch_answers_lines_and_empty_for_refused_rows() {
    let paths = vec![String::from("Camellia/Song.flac")];
    let folders = vec![String::from("Camellia")];
    let lines = row_lines(
        "$mi(title)$",
        &paths,
        &folders,
        &[275.0],
        &[1],
        &[f64::NAN],
        &[0],
        &[0],
        &[0],
    );
    assert_eq!(lines, vec![String::from("Song")]);
    let refused = row_lines(
        "$mi(nope)$",
        &paths,
        &folders,
        &[275.0],
        &[1],
        &[f64::NAN],
        &[0],
        &[0],
        &[0],
    );
    assert_eq!(refused, vec![String::new()]);
}

/// An unplayable row shows the shared mark instead of a template line.
#[test]
fn an_unplayable_row_shows_the_unplayable_mark() {
    let paths = vec![String::from("Camellia/Song.flac")];
    let folders = vec![String::from("Camellia")];
    let lines = row_lines(
        "$mi(title)$",
        &paths,
        &folders,
        &[f64::NAN],
        &[0],
        &[f64::NAN],
        &[0],
        &[0],
        &[1],
    );
    assert_eq!(lines, vec![UNPLAYABLE_ROW_TEXT.to_string()]);
}
