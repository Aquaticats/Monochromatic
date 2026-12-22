//! What:
//! Shared fixture loading and comparison helpers for the workload tests.
//! Why:
//! The captured cases share one seed fork,
//! file walker,
//! ledger snapshot normalization and rejection comparator.

use super::fake_process::WorkloadFakeProcess;
use crate::commit_shape_trace::CommitShapeTrace;
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    workload_digest,
};
use crate::concurrent_report_ledger_model::CapturedBytes;
use crate::concurrent_worker_test_support::{
    ExpectedInvocation,
    ExpectedSnapshot,
    normalize_root,
    normalized_snapshot,
};
use crate::seeded_random::{
    SeededRandom,
    derive_seed,
};
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

pub(super) const OPTIONS_FIXTURE: &str =
    include_str!("../fixtures/workload-foreign-and-hooked/repository_options.json");
pub(super) const WORKLOAD_FIXTURE: &str =
    include_str!("../fixtures/workload-foreign-and-hooked/workload_cases.json");

/// Parse one fixture case's seed as an unsigned 32-bit value.
pub(super) fn fixture_seed(case: &Value) -> u32 {
    return u32::try_from(case["seed"].as_u64().expect("a case has an unsigned seed"))
        .expect("the seed fits u32");
}

/// Derive the scenario,
/// repository and workload sources the suite uses for one case.
pub(super) fn scenario_sources(
    scenario: &str,
    git_version: &str,
    seed: u32,
) -> (SeededRandom, SeededRandom, SeededRandom) {
    let root_seed = derive_seed(seed, format!("{scenario}@{git_version}"));
    let root = SeededRandom::new(root_seed);
    let repository = root.fork("repository");
    let workload = root.fork("workload");
    return (root, repository, workload);
}

/// Parse exact bytes from the Node Buffer wire shape.
pub(super) fn expected_bytes(value: &Value) -> Vec<u8> {
    let captured: CapturedBytes =
        serde_json::from_value(value.clone()).expect("captured bytes are a Buffer");
    return captured.0;
}

/// Make a disposable case root under the crate build directory.
pub(super) fn fresh_root(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("workload-foreign-and-hooked-tests");
    fs::create_dir_all(&base).expect("the test scratch base is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base)
        .expect("the disposable test root is made");
}

/// Create the folders the captured case environment names.
pub(super) fn create_case_dirs(root: &Path) {
    for name in [
        "home",
        "markers",
        "logs",
        "tools",
        "standin",
        "wrapbin",
        "repo",
        "runtime",
    ] {
        fs::create_dir_all(root.join(name)).expect("a case folder is made");
    }
}

/// Materialize the filesystem setup one captured variation starts with.
pub(super) fn setup_variation(
    root: &Path,
    variation: &str,
) {
    if variation == "foreign-write-fails" {
        fs::create_dir_all(root.join("repo").join("foreign.txt"))
            .expect("the directory blocking the foreign write is made");
    }
    if variation == "hooks-missing-warning" {
        record_canary_log(root);
    }
    if variation == "hooks-canary-directory" {
        fs::create_dir_all(root.join("logs").join("hooks.jsonl"))
            .expect("the canary log directory is made");
    }
}

/// Write the canary log content the missing-warning capture used.
pub(super) fn record_canary_log(root: &Path) {
    fs::write(
        root.join("logs").join("hooks.jsonl"),
        "{\"event\":\"post-commit\",\"token\":\"canary\"}\n",
    )
    .expect("the canary log is written");
}

/// Sort invocations by their complete normalized content.
pub(super) fn sort_invocations(rows: &mut [ExpectedInvocation]) {
    rows.sort_by(|left, right| {
        let left_key: String = invocation_key(left);
        let right_key: String = invocation_key(right);
        return left_key.cmp(&right_key);
    });
}

/// Build one total-order comparison key for an invocation row.
fn invocation_key(row: &ExpectedInvocation) -> String {
    let env: Vec<String> = row
        .env
        .iter()
        .map(|(name, value)| return format!("{name}={value}"))
        .collect();
    return format!(
        "{}\0{}\0{}\0{}",
        row.command,
        row.args.join("\0"),
        row.cwd,
        env.join("\0")
    );
}

/// Read every regular file under one repository worktree.
fn collect_files(
    base: &Path,
    directory: &Path,
    rows: &mut Vec<(String, Vec<u8>)>,
) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => panic!("read {} failed: {error}", directory.display()),
    };
    let mut paths: Vec<PathBuf> = entries
        .map(|entry| return entry.expect("a directory entry is readable").path())
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_files(base, path.as_path(), rows);
        } else if path.is_file() {
            let relative = path.strip_prefix(base).expect("a file lies under the base");
            let text: String = relative
                .to_string_lossy()
                .replace(std::path::MAIN_SEPARATOR, "/");
            let bytes: Vec<u8> =
                fs::read(path.as_path()).unwrap_or_else(|error| panic!("read {text}: {error}"));
            rows.push((text, bytes));
        }
    }
}

/// Compare inspected worktree files against the captured bytes.
fn compare_files(
    actual: &[(String, Vec<u8>)],
    expected: &Value,
    name: &str,
) {
    let rows = expected.as_array().expect("expected files are a list");
    assert_eq!(actual.len(), rows.len(), "{name} file count");
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(
            actual[index].0,
            row["path"].as_str().expect("expected file path"),
            "{name} file path {index}"
        );
        assert_eq!(
            actual[index].1,
            expected_bytes(&row["bytes"]),
            "{name} file bytes for {}",
            actual[index].0
        );
    }
}

/// Compare the normalized ledger snapshot,
/// file bytes and invocations of one case.
pub(super) fn assert_case_state(
    ledger: &WorkloadLedger,
    process: &WorkloadFakeProcess,
    root: &Path,
    case: &Value,
    name: &str,
) {
    let snapshot = ledger.snapshot();
    assert_eq!(
        workload_digest(snapshot.attempts.as_slice()),
        case["workloadDigest"].as_str().expect("case workload digest"),
        "{name} workload digest"
    );
    let mut actual: ExpectedSnapshot = normalized_snapshot(&snapshot);
    actual
        .attempts
        .sort_by(|left, right| return left.label.cmp(&right.label));
    actual
        .auxiliaries
        .sort_by(|left, right| return left.label.cmp(&right.label));
    let mut expected: ExpectedSnapshot =
        serde_json::from_value(case["ledger"].clone()).expect("expected ledger parses");
    expected
        .attempts
        .sort_by(|left, right| return left.label.cmp(&right.label));
    expected
        .auxiliaries
        .sort_by(|left, right| return left.label.cmp(&right.label));
    assert_eq!(actual, expected, "{name} ledger");
    let worktree = root.join("repo");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    collect_files(worktree.as_path(), worktree.as_path(), &mut files);
    compare_files(&files, &case["files"], name);
    let mut actual_invocations = process.normalized_invocations();
    sort_invocations(actual_invocations.as_mut_slice());
    let mut expected_invocations: Vec<ExpectedInvocation> =
        serde_json::from_value(case["invocations"].clone())
            .expect("expected invocations parse");
    sort_invocations(expected_invocations.as_mut_slice());
    assert_eq!(actual_invocations, expected_invocations, "{name} invocations");
}

/// Compare one workload rejection against the captured rejection kind.
pub(super) fn assert_rejection(
    error: &str,
    expected: &Value,
    root: &Path,
    name: &str,
) {
    let normalized: String = normalize_root(error, root);
    if expected["code"].as_str() == Some("EISDIR") {
        let errno: i64 = expected["errno"].as_i64().expect("rejection errno").abs();
        let wanted: String = format!("os error {errno}");
        assert!(
            normalized.contains(wanted.as_str()),
            "{name} rejection {normalized:?} carries {wanted}"
        );
    } else {
        assert_eq!(
            normalized,
            expected["message"].as_str().expect("rejection message"),
            "{name} rejection message"
        );
    }
}

/// An empty trace passed to non-replay workloads.
pub(super) fn empty_trace() -> CommitShapeTrace {
    return CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
}
