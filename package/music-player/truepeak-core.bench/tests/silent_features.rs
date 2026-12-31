//! What:
//!  the long-features dump carries finite numbers for a silent track and for a
//!  non-silent track whose probe windows sample only silence.
//! Why:
//!  the dump is joined offline by a metadata-aware classifier,
//!  and a non-finite dB value serialized as JSON `null`,
//!  which readers silently turn into zero or NaN.

use monochromatic_empty_home as _;

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

use serde::Serialize;
use serde_json::Value;

/// Seconds in every synthetic track,
///  past every swept threshold so each track is probed.
const TRACK_SECS: usize = 300;
/// Frames per second in every synthetic track.
const RATE: u32 = 10;
/// Peak of the silent track's bins.
const SILENT_PEAK: f64 = 0.0;
/// Full peak of the non-silent track whose bins are all silent,
///  below the ceiling so the sweep still finds an in-budget candidate.
const NON_SILENT_FULL_PEAK: f64 = 0.8;
/// Peak of the ordinary quiet track's bins.
const QUIET_BIN_PEAK: f64 = 0.02;
/// Full peak of the ordinary quiet track.
const QUIET_FULL_PEAK: f64 = 0.5;

/// One synthetic corpus line.
#[derive(Serialize)]
struct CorpusLine<'a> {
    path: &'a str,
    duration_secs: usize,
    rate: u32,
    decoded_frames: usize,
    full_peak: f64,
    bin_seconds: f64,
    bin_peaks: Vec<f64>,
}

/// A fresh scratch directory for the test.
fn scratch(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&directory).ok();
    fs::create_dir_all(&directory).expect("make the scratch directory");
    return directory;
}

/// One synthetic corpus line.
fn corpus_line(
    path: &str,
    full_peak: f64,
    bin_peak: f64,
) -> CorpusLine<'_> {
    return CorpusLine {
        path,
        duration_secs: TRACK_SECS,
        rate: RATE,
        decoded_frames: TRACK_SECS * RATE as usize,
        full_peak,
        bin_seconds: 1.0,
        bin_peaks: vec![bin_peak; TRACK_SECS],
    };
}

/// Write the corpus and run the default sweep in a fresh working directory.
fn run_sweep(directory: &Path) -> Value {
    let lines = [
        corpus_line("/music/silent.flac", SILENT_PEAK, SILENT_PEAK),
        corpus_line(
            "/music/loud-silent-bins.flac",
            NON_SILENT_FULL_PEAK,
            SILENT_PEAK,
        ),
        corpus_line("/music/quiet.flac", QUIET_FULL_PEAK, QUIET_BIN_PEAK),
    ];
    let corpus: Vec<String> = lines
        .iter()
        .map(|line| return serde_json::to_string(line).expect("serialize corpus line"))
        .collect();
    let corpus_path = directory.join("tracks.jsonl");
    fs::write(&corpus_path, corpus.join("\n") + "\n").expect("write the corpus fixture");
    let work = directory.join("working-directory");
    fs::create_dir_all(&work).expect("make the working directory");
    let output = Command::new(env!("CARGO_BIN_EXE_truepeak-core-bench"))
        .current_dir(&work)
        .arg(corpus_path.to_str().expect("corpus path is UTF-8"))
        .output()
        .expect("run the bench binary");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "the run failed: {stdout}\n{stderr}"
    );
    let dump = fs::read_to_string(work.join("out/long_features.jsonl"))
        .expect("the dump exists under out/");
    return Value::Array(
        dump.lines()
            .filter(|line| return !line.is_empty())
            .map(|line| return serde_json::from_str(line).expect("a JSON dump row"))
            .collect(),
    );
}

/// Assert a row's two dB fields are finite JSON numbers,
///  never null.
fn assert_finite_db_fields(
    row: &Value,
    path: &str,
) {
    for field in ["sampled_max_db", "under_read_db"] {
        let value = &row[field];
        assert!(
            value.is_number(),
            "{path} {field} must be a number, got {value}"
        );
        let number = value.as_f64().expect("a JSON number reads as f64");
        assert!(
            number.is_finite(),
            "{path} {field} must be finite, got {number}"
        );
    }
}

/// What:
///  every dump row for a silent or silence-sampled track carries finite numbers.
#[test]
fn the_feature_dump_writes_numbers_for_silent_tracks_and_silent_probes() {
    let directory = scratch("silent_feature_dump");
    let parsed = run_sweep(&directory);
    let rows = parsed.as_array().expect("the dump is a JSON array");
    let mut checked = 0usize;
    for row in rows {
        let path = row["path"].as_str().expect("a row path");
        assert_finite_db_fields(row, path);
        if path == "/music/silent.flac" || path == "/music/loud-silent-bins.flac" {
            checked += 1;
        }
    }
    assert_eq!(checked, 2, "both silent fixtures must appear in the dump");
}
