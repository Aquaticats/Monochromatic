//! What:
//!  `analysis/final.ts` derives its benchmark target from the corpus it reads
//!  and its policy numbers match `truepeak_core::default_policy`.
//! Why:
//!  a hardcoded target from one corpus and hand-copied policy constants let the
//!  definitive comparison use another corpus's budget or an outdated policy without saying so.

use monochromatic_empty_home as _;

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

use serde::Serialize;
use truepeak_core::default_policy;

/// Seconds in the synthetic long track.
const TRACK_SECS: usize = 400;
/// The plan's quarter-library divisor for the benchmark target.
const TARGET_DIVISOR: f64 = 4.0;
/// The coverage margin the analysis scripts subtract from the exact share.
const COVERAGE_EPSILON: f64 = 0.0001;
/// Frames per second in the synthetic track record.
const RATE: u32 = 10;
/// Seconds covered by each synthetic corpus bin.
const BIN_SECONDS: f64 = 1.0;
/// Bins in the synthetic corpus track.
const BIN_COUNT: usize = TRACK_SECS;
/// The synthetic track's full peak,
///  quiet enough that exact gain is zero.
const QUIET_FULL_PEAK: f64 = 0.5;
/// Peak of every synthetic bin.
const QUIET_BIN: f64 = 0.02;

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

/// A fresh scratch directory for one test.
fn scratch(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&directory).ok();
    fs::create_dir_all(&directory).expect("make the scratch directory");
    return directory;
}

/// Copy `final.ts` and its helpers into `scratch/analysis`.
fn copy_analysis(directory: &Path) {
    let analysis = directory.join("analysis");
    fs::create_dir_all(&analysis).expect("make the analysis folder");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("analysis");
    for name in ["corpus.ts", "probe.ts", "final.ts"] {
        let text = fs::read_to_string(source.join(name))
            .unwrap_or_else(|error| panic!("read {name}: {error}"));
        fs::write(analysis.join(name), text).unwrap_or_else(|error| {
            panic!("write {name}: {error}");
        });
    }
}

/// Write the synthetic corpus and empty metadata `final.ts` reads.
fn write_corpus(directory: &Path) {
    let out = directory.join("out");
    fs::create_dir_all(&out).expect("make the out folder");
    let line = CorpusLine {
        path: "/music/long.flac".to_owned(),
        duration_secs: TRACK_SECS,
        rate: RATE,
        decoded_frames: TRACK_SECS * RATE as usize,
        full_peak: QUIET_FULL_PEAK,
        bin_seconds: BIN_SECONDS,
        bin_peaks: vec![QUIET_BIN; BIN_COUNT],
    };
    fs::write(
        out.join("tracks-fine.jsonl"),
        serde_json::to_string(&line).expect("serialize the corpus line") + "\n",
    )
    .expect("write the corpus fixture");
    fs::write(out.join("metadata.jsonl"), "").expect("write empty metadata");
}

/// Run `node analysis/final.ts` inside `directory` and return its stdout.
fn run_final(directory: &Path) -> String {
    let output = Command::new("node")
        .current_dir(directory)
        .arg(directory.join("analysis").join("final.ts"))
        .output()
        .expect("run final.ts");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "final.ts failed: {stdout}\n{stderr}"
    );
    return stdout;
}

/// What:
///  `final.ts` computes its budget as the corpus's total decodable seconds / 4,
///  so a corpus other than the recorded one gets its own total coverage.
/// Why:
///  a hardcoded budget made every other corpus report a coverage from the recorded
///  corpus and called everything in budget.
#[test]
fn final_derives_its_budget_from_the_corpus() {
    let directory = scratch("final_budget_from_corpus");
    copy_analysis(&directory);
    write_corpus(&directory);
    let stdout = run_final(&directory);
    let budget = TRACK_SECS as f64 / TARGET_DIVISOR;
    let expected_total = (budget / TRACK_SECS as f64) - COVERAGE_EPSILON;
    let expected_label = format!("total={expected_total:.4}");
    assert!(
        stdout.contains(&expected_label),
        "the zoom total must be the corpus's own quarter-budget, expected {expected_label}:\n{stdout}"
    );
}

/// What:
///  `final.ts`'s policy constants equal the shipped policy's fields.
/// Why:
///  hand-copied constants let the offline comparison diverge silently after a policy change.
#[test]
fn final_policy_constants_equal_the_shipped_policy() {
    let source = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("analysis")
            .join("final.ts"),
    )
    .expect("read final.ts");
    let policy = default_policy();
    let expected = [
        ("SHORT_MAX", policy.short_scan_max_secs),
        ("CEILING_DB", policy.ceiling_dbtp),
        ("TOO_LOUD", policy.max_too_loud_db),
        ("PASS1_COVERAGE", policy.pass1_coverage_fraction),
    ];
    for (name, wanted) in expected {
        let prefix = format!("const {name} =");
        let line = source
            .lines()
            .find(|line| return line.trim_start().starts_with(&prefix))
            .unwrap_or_else(|| panic!("final.ts has no {name} constant"));
        let (_, raw) = line.split_once('=').expect("a constant has an assignment");
        let value: f64 = raw
            .trim()
            .trim_end_matches(';')
            .trim()
            .parse()
            .unwrap_or_else(|error| panic!("parse {name}: {error}"));
        assert_eq!(
            value, wanted,
            "{name} in final.ts must equal the shipped policy's field"
        );
    }
}
