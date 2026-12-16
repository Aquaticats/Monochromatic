//! What:
//!  `anatomy.mjs` and `levers.mjs` read seconds from each track's `bin_seconds`
//!  instead of assuming one tenth of a second.
//! Why:
//!  on a one-second corpus the two reports labelled bin distances as tenths of a
//!  second while their decoded totals used the real width,
//!  so one report contradicted itself.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

use serde::Serialize;

/// Seconds in every synthetic track,
///  past the scripts' short-scan limit so each is a long track.
const TRACK_SECS: usize = 100;
/// Frames per second in every synthetic track record.
const RATE: u32 = 10;
/// Bins in every synthetic track,
///  one per second in the coarse fixture.
const BIN_COUNT: usize = 100;
/// Seconds covered by each bin in the coarse fixture.
const COARSE_BIN_SECONDS: f64 = 1.0;
/// Seconds covered by each bin in the fine fixture.
const FINE_BIN_SECONDS: f64 = 0.1;
/// Full peak of a loud fixture track.
const LOUD_FULL_PEAK: f64 = 1.0;
/// Quiet bin peak that leaves the loud track's crest untouched by a sparse probe.
const QUIET_BIN: f64 = 0.02;
/// Full peak of the quiet track used by the early-stop lever.
const QUIET_FULL_PEAK: f64 = 0.2;
/// Bin peak of the quiet track,
///  far below the ceiling even with the widest needle margin.
const QUIET_TRACK_BIN: f64 = 0.01;

/// One synthetic corpus line.
#[derive(Serialize)]
struct CorpusLine {
    path: String,
    duration_secs: usize,
    rate: u32,
    decoded_frames: usize,
    full_peak: f64,
    bin_seconds: f64,
    bin_peaks: Vec<f64>,
}

/// A fresh scratch directory for one script run.
fn scratch(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&directory).ok();
    fs::create_dir_all(&directory).expect("make the scratch directory");
    return directory;
}

/// Copy the analysis helper and one script into `scratch/analysis`.
fn copy_script(
    directory: &Path,
    script: &str,
) {
    let analysis = directory.join("analysis");
    fs::create_dir_all(&analysis).expect("make the analysis folder");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("analysis");
    for name in ["corpus.mjs", script] {
        let text = fs::read_to_string(source.join(name))
            .unwrap_or_else(|error| panic!("read {name}: {error}"));
        fs::write(analysis.join(name), text).unwrap_or_else(|error| {
            panic!("write {name}: {error}");
        });
    }
}

/// One corpus line with `bins` bin peaks.
fn corpus_line(
    path: &str,
    full_peak: f64,
    bin_seconds: f64,
    bins: Vec<f64>,
) -> String {
    let line = CorpusLine {
        path: path.to_owned(),
        duration_secs: TRACK_SECS,
        rate: RATE,
        decoded_frames: TRACK_SECS * RATE as usize,
        full_peak,
        bin_seconds,
        bin_peaks: bins,
    };
    return serde_json::to_string(&line).expect("serialize the corpus line");
}

/// Write the corpus and metadata files the levers script reads.
fn write_levers_corpus(
    directory: &Path,
    bin_seconds: f64,
) {
    let out = directory.join("out");
    fs::create_dir_all(&out).expect("make the out folder");
    let mut lines = Vec::new();
    for index in 0..2 {
        lines.push(corpus_line(
            &format!("/music/loud-{index}.flac"),
            LOUD_FULL_PEAK,
            bin_seconds,
            vec![QUIET_BIN; BIN_COUNT],
        ));
    }
    lines.push(corpus_line(
        "/music/quiet.flac",
        QUIET_FULL_PEAK,
        bin_seconds,
        vec![QUIET_TRACK_BIN; BIN_COUNT],
    ));
    fs::write(out.join("tracks-fine.jsonl"), lines.join("\n") + "\n")
        .expect("write the corpus fixture");
    fs::write(out.join("metadata.jsonl"), "").expect("write empty metadata");
}

/// Write the corpus anatomy reads,
///  loud tracks whose bins all sit away from the ceiling.
fn write_anatomy_corpus(
    directory: &Path,
    bin_seconds: f64,
) {
    let out = directory.join("out");
    fs::create_dir_all(&out).expect("make the out folder");
    let line = corpus_line(
        "/music/loud.flac",
        LOUD_FULL_PEAK,
        bin_seconds,
        vec![QUIET_BIN; BIN_COUNT],
    );
    fs::write(out.join("tracks-fine.jsonl"), line + "\n")
        .expect("write the corpus fixture");
}

/// Run `node analysis/<script>` inside `directory`.
fn run_script(
    directory: &Path,
    script: &str,
) -> String {
    let script_path = directory.join("analysis").join(script);
    let output = Command::new("node")
        .current_dir(directory)
        .arg(&script_path)
        .output()
        .unwrap_or_else(|error| panic!("run {script}: {error}"));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "{script} failed: {stdout}\n{stderr}"
    );
    return stdout;
}

/// Parse the saved seconds printed by the levers script's early-stop line.
fn saved_seconds(stdout: &str) -> u64 {
    let line = stdout
        .lines()
        .find(|line| return line.starts_with("lever2:"))
        .expect("the lever 2 report line");
    let tail = line
        .split_once("saved ")
        .expect("the saved-seconds field")
        .1;
    let number = tail
        .split_once('s')
        .expect("the seconds unit")
        .0;
    return number.parse().expect("saved seconds is an integer");
}

/// Track count whose ledger-tail label the report prints.
const TAIL_TRACK_COUNT: usize = 2;

/// Write a corpus with `TAIL_TRACK_COUNT` loud long tracks that all land in the tail,
///  each one with quiet bins far under its full peak.
fn write_tail_corpus(directory: &Path) {
    let out = directory.join("out");
    fs::create_dir_all(&out).expect("make the out folder");
    let mut lines = Vec::new();
    for index in 0..TAIL_TRACK_COUNT {
        lines.push(corpus_line(
            &format!("/music/tail-{index}.flac"),
            LOUD_FULL_PEAK,
            FINE_BIN_SECONDS,
            vec![QUIET_BIN; BIN_COUNT],
        ));
    }
    fs::write(out.join("tracks-fine.jsonl"), lines.join("\n") + "\n")
        .expect("write the corpus fixture");
}

/// What:
///  the anatomy report names the ledger-tail group with the count it actually holds,
///  so its label never carries a count from another corpus snapshot.
/// Why:
///  a hardcoded count made the heading disagree with the group size printed on the same line.
#[test]
fn anatomy_labels_the_tail_group_with_its_corpus_count() {
    let directory = scratch("anatomy_tail_label");
    copy_script(&directory, "anatomy.mjs");
    write_tail_corpus(&directory);
    let stdout = run_script(&directory, "anatomy.mjs");
    let expected = format!("LEDGER TAIL ({TAIL_TRACK_COUNT} tracks)");
    assert!(
        stdout.contains(&expected),
        "the tail report must name its own group count {TAIL_TRACK_COUNT}:\n{stdout}"
    );
    assert!(
        !stdout.contains("LEDGER TAIL (43)"),
        "the tail label must not carry a fixed count from another snapshot:\n{stdout}"
    );
}

/// What:
///  the anatomy report labels bin distances with the corpus bin width,
///  in its decay rings,
///  its tail-track detail line,
///  and its two-second hot-region count.
#[test]
fn anatomy_labels_bin_distances_through_bin_seconds() {
    let coarse = scratch("anatomy_coarse_bins");
    copy_script(&coarse, "anatomy.mjs");
    write_anatomy_corpus(&coarse, COARSE_BIN_SECONDS);
    let coarse_out = run_script(&coarse, "anatomy.mjs");
    assert!(
        coarse_out.contains("decay within ±3.0s:"),
        "coarse ring label must read 3.0s:\n{coarse_out}"
    );
    assert!(
        coarse_out.contains("decay(1.0s)="),
        "coarse detail label must read 1.0s:\n{coarse_out}"
    );
    assert!(
        coarse_out.contains("(5.0s)="),
        "coarse half-decade label must read 5.0s:\n{coarse_out}"
    );
    assert!(
        coarse_out.contains("hotRegions=50"),
        "two-second regions are 2 bins on a coarse corpus:\n{coarse_out}"
    );

    let fine = scratch("anatomy_fine_bins");
    copy_script(&fine, "anatomy.mjs");
    write_anatomy_corpus(&fine, FINE_BIN_SECONDS);
    let fine_out = run_script(&fine, "anatomy.mjs");
    assert!(
        fine_out.contains("decay within ±0.3s:"),
        "fine ring label must read 0.3s:\n{fine_out}"
    );
    assert!(
        fine_out.contains("decay(0.1s)="),
        "fine detail label must read 0.1s:\n{fine_out}"
    );
    assert!(
        fine_out.contains("(0.5s)="),
        "fine half-decade label must read 0.5s:\n{fine_out}"
    );
    assert!(
        fine_out.contains("hotRegions=5"),
        "two-second regions are 20 bins on a fine corpus:\n{fine_out}"
    );
}

/// What:
///  the levers early-stop line converts saved bins to seconds through bin_seconds,
///  so a ten-times-wider bin reports ten times the saved seconds.
#[test]
fn levers_converts_saved_bins_through_bin_seconds() {
    let coarse = scratch("levers_coarse_bins");
    copy_script(&coarse, "levers.mjs");
    write_levers_corpus(&coarse, COARSE_BIN_SECONDS);
    let coarse_saved = saved_seconds(&run_script(&coarse, "levers.mjs"));

    let fine = scratch("levers_fine_bins");
    copy_script(&fine, "levers.mjs");
    write_levers_corpus(&fine, FINE_BIN_SECONDS);
    let fine_saved = saved_seconds(&run_script(&fine, "levers.mjs"));

    assert!(fine_saved > 0, "the early stop must save some bins");
    let ratio = coarse_saved as f64 / fine_saved as f64;
    let expected_ratio = COARSE_BIN_SECONDS / FINE_BIN_SECONDS;
    assert!(
        (ratio - expected_ratio).abs() < 0.1,
        "saved seconds {coarse_saved} vs {fine_saved} should have ratio {expected_ratio}, got {ratio}"
    );
}
