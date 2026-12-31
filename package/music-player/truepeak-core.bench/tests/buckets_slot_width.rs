//! What:
//!  a FLAC bones profile seeds the bin under its hot slot on a corpus whose
//!  `bin_seconds` differs from the profile's `slotSecs`.
//! Why:
//!  the profile's slot indices are tenths of a second while the corpus may store whole-second bins,
//!  so using a slot index as a bin index seeds the wrong passage and the
//!  bucket report counts a clamp the bones probe should have avoided.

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

/// The synthetic track's decoded length in seconds.
const DURATION_SECS: u64 = 200;
/// Seconds covered by each corpus bin.
const BIN_SECONDS: f64 = 1.0;
/// Seconds covered by each profile slot.
const SLOT_SECONDS: f64 = 0.1;
/// Second where the synthetic track's only loud bin sits.
const HOT_SECOND: u64 = 50;
/// Frames per second in the synthetic track record.
const RATE: u32 = 10;
/// Peak of every quiet bin.
const QUIET_PEAK: f64 = 0.01;
/// Peak of the one hot bin.
const HOT_PEAK: f64 = 1.0;

/// One synthetic corpus line.
#[derive(Serialize)]
struct CorpusLine<'a> {
    path: &'a str,
    duration_secs: u64,
    rate: u32,
    decoded_frames: u64,
    full_peak: f64,
    bin_seconds: f64,
    bin_peaks: Vec<f64>,
}

/// One synthetic tag-sweep row.
#[derive(Serialize)]
struct TagLine<'a> {
    path: &'a str,
    codec: &'a str,
}

/// One synthetic FLAC profile row.
#[derive(Serialize)]
struct ProfileLine<'a> {
    path: &'a str,
    #[serde(rename = "slotSecs")]
    slot_secs: f64,
    bytes: Vec<u64>,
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

/// What:
///  a hot profile slot at `HOT_SECOND` seeds the corpus bin at that second,
///  so the probe reads the crest and reports no clamp.
#[test]
fn a_hot_profile_slot_seeds_the_bin_at_its_own_time() {
    let directory = scratch("buckets_slot_width");
    let track_path = "/music/hot.flac";
    let bin_count = (DURATION_SECS as f64 / BIN_SECONDS).round() as usize;
    let hot_bin = (HOT_SECOND as f64 / BIN_SECONDS).round() as usize;
    let bin_peaks: Vec<f64> = (0..bin_count)
        .map(|index| {
            if index == hot_bin {
                return HOT_PEAK;
            } else {
                return QUIET_PEAK;
            }
        })
        .collect();
    let corpus_line = CorpusLine {
        path: track_path,
        duration_secs: DURATION_SECS,
        rate: RATE,
        decoded_frames: DURATION_SECS * u64::from(RATE),
        full_peak: HOT_PEAK,
        bin_seconds: BIN_SECONDS,
        bin_peaks,
    };
    let corpus_path = directory.join("tracks.jsonl");
    fs::write(
        &corpus_path,
        serde_json::to_string(&corpus_line).expect("serialize the corpus line") + "\n",
    )
    .expect("write the corpus fixture");

    let tags_line = TagLine {
        path: track_path,
        codec: "flac",
    };
    let tags_path = directory.join("tags-full.jsonl");
    fs::write(
        &tags_path,
        serde_json::to_string(&tags_line).expect("serialize the tag line") + "\n",
    )
    .expect("write the tags fixture");

    let slot_count = (DURATION_SECS as f64 / SLOT_SECONDS).round() as usize;
    let hot_slot = (HOT_SECOND as f64 / SLOT_SECONDS).round() as usize;
    let mut bytes = vec![0u64; slot_count];
    bytes[hot_slot] = 1;
    let profile_line = ProfileLine {
        path: track_path,
        slot_secs: SLOT_SECONDS,
        bytes,
    };
    let profiles_path = directory.join("flac-profiles.jsonl");
    fs::write(
        &profiles_path,
        serde_json::to_string(&profile_line).expect("serialize the profile line") + "\n",
    )
    .expect("write the profiles fixture");

    let output = run_bench(
        &directory,
        &[
            corpus_path.to_str().expect("corpus path is UTF-8"),
            tags_path.to_str().expect("tags path is UTF-8"),
            profiles_path.to_str().expect("profiles path is UTF-8"),
            "--buckets",
        ],
    );
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "the run failed: {stdout}\n{stderr}"
    );
    assert!(
        stdout.contains("clamped=0 (flac=0"),
        "the bones probe missed the hot bin at {HOT_SECOND}s:\n{stdout}"
    );
}
