//! What:
//!  a corpus row that breaks a track invariant is rejected with its corpus path
//!  before any report math runs.
//! Why:
//!  an empty bin list used to panic inside the probe slicing and a zero bin width divided by zero in the scoring,
//!  while the operator saw a generic error that did not name the corpus file.

use monochromatic_empty_home as _;

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

use serde::Serialize;

/// One corpus row with every field the bench requires.
#[derive(Serialize)]
struct CorpusRow<'a> {
    path: &'a str,
    duration_secs: usize,
    rate: u32,
    decoded_frames: usize,
    full_peak: f64,
    bin_seconds: f64,
    bin_peaks: &'a [f64],
}

/// A fresh scratch directory for the test.
fn scratch(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&directory).ok();
    fs::create_dir_all(&directory).expect("make the scratch directory");
    return directory;
}

/// Run the bench binary in `working_directory` with `arguments`.
fn run_bench(
    working_directory: &Path,
    arguments: &[&str],
) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_truepeak-core-bench"))
        .current_dir(working_directory)
        .args(arguments)
        .output()
        .expect("run the bench binary");
}

/// Write one corpus line into `directory` and run the bench on it.
fn run_with_line(
    directory: &Path,
    line: &CorpusRow<'_>,
) -> (PathBuf, Output) {
    let corpus_path = directory.join("tracks.jsonl");
    let text = serde_json::to_string(line).expect("serialize the corpus line");
    fs::write(&corpus_path, format!("{text}\n")).expect("write the corpus fixture");
    let output = run_bench(
        directory,
        &[corpus_path.to_str().expect("corpus path is UTF-8")],
    );
    return (corpus_path, output);
}

/// Assert the run failed and its stderr names the corpus path and the broken field.
fn assert_rejected_with_path(
    corpus_path: &Path,
    output: &Output,
    field: &str,
) {
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        !output.status.success(),
        "the invalid corpus must fail: {stderr}"
    );
    let path_text = corpus_path.to_str().expect("corpus path is UTF-8");
    assert!(
        stderr.contains(path_text),
        "the error must name the corpus {path_text:?}: {stderr}"
    );
    assert!(
        stderr.contains(field),
        "the error must name {field:?}: {stderr}"
    );
}

/// What:
///  a zero bin width is rejected instead of dividing scoring math by zero.
#[test]
fn a_zero_bin_width_corpus_is_rejected_with_its_path() {
    let directory = scratch("corpus_zero_bin_width");
    let line = CorpusRow {
        path: "/music/track.flac",
        duration_secs: 100,
        rate: 10,
        decoded_frames: 1000,
        full_peak: 0.5,
        bin_seconds: 0.0,
        bin_peaks: &[0.5, 0.5],
    };
    let (corpus_path, output) = run_with_line(&directory, &line);
    assert_rejected_with_path(&corpus_path, &output, "bin_seconds");
}

/// What:
///  an empty bin list is rejected instead of panicking in probe slicing.
#[test]
fn a_corpus_with_an_empty_bin_list_is_rejected_with_its_path() {
    let directory = scratch("corpus_empty_bins");
    let line = CorpusRow {
        path: "/music/track.flac",
        duration_secs: 100,
        rate: 10,
        decoded_frames: 1000,
        full_peak: 0.5,
        bin_seconds: 1.0,
        bin_peaks: &[],
    };
    let (corpus_path, output) = run_with_line(&directory, &line);
    assert_rejected_with_path(&corpus_path, &output, "bin_peaks");
}

/// What:
///  a zero sample rate is rejected instead of entering frame-time math.
#[test]
fn a_zero_rate_corpus_is_rejected_with_its_path() {
    let directory = scratch("corpus_zero_rate");
    let line = CorpusRow {
        path: "/music/track.flac",
        duration_secs: 100,
        rate: 0,
        decoded_frames: 0,
        full_peak: 0.5,
        bin_seconds: 1.0,
        bin_peaks: &[0.5],
    };
    let (corpus_path, output) = run_with_line(&directory, &line);
    assert_rejected_with_path(&corpus_path, &output, "rate");
}
