//! What:
//!  Ledger,
//!  file and invocation normalization for workload fixture comparisons.
//! Why:
//!  Timing fields and temporary roots vary per run while captured records compare normalized shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // normalized ledgers, snapshots and invocations
//! ```
/// What:
/// `FixtureAttempt`,
/// `FixtureAuxiliary`,
/// `FixtureFile`,
/// `FixtureInvocation`,
/// `FixtureLedger` and `FixturePathState`
/// are the captured fixture record shapes this module normalizes a live ledger into;
/// their sibling the live ledger types keep timing and absolute roots.
/// Why:
/// every normalization helper here answers one of these fixture shapes.
use super::fixture_support::{
    FixtureAttempt,
    FixtureAuxiliary,
    FixtureFile,
    FixtureInvocation,
    FixtureLedger,
    FixturePathState,
};
/// What:
/// `NativeWorkerProcess` is the stand-in process these normalization helpers receive;
/// its sibling the production process would spawn real programs.
/// Why:
/// the invocation normalizer reads the recorded invocations from this process.
use super::process_support::NativeWorkerProcess;
/// What:
/// `content_of` turns optional captured bytes into the recorded content state of one file.
/// Why:
/// the snapshot normalizer describes each captured file through this helper.
use crate::concurrent_report_ledger::content_of;
/// What:
/// `CapturedBytes` reads the Node Buffer wire shape,
/// `ContentState` is the recorded state of one file,
/// `LedgerSnapshot` is the live ledger snapshot and `ProcessOutcome` is the exit code,
/// streams and duration of one command;
/// their sibling bare strings or byte vectors would lose these typed shapes.
/// Why:
/// the normalizers convert these live ledger types into the captured fixture shapes.
use crate::concurrent_report_ledger_model::{
    CapturedBytes,
    ContentState,
    LedgerSnapshot,
    ProcessOutcome,
};
/// What:
/// `normalize_path` and `normalize_root` replace the disposable root with `<root>`.
/// Why:
/// the captured records hold normalized paths instead of a run-specific root.
use crate::concurrent_worker_test_support::{
    normalize_path,
    normalize_root,
};
/// What:
/// `BTreeMap` is the sorted map type used here for normalized environment maps;
/// its sibling `HashMap` would not keep a fixed order.
/// Why:
/// normalized environments compare with sorted keys.
use std::collections::BTreeMap;
/// What:
/// `std::fs` gives plain functions to read files back while normalizing;
/// its sibling `std::fs::File` would need manual buffering and closing.
/// Why:
/// the normalizer reads worktree files back to compare their bytes.
use std::fs;
/// What:
/// `Path` is a borrowed filesystem path and `PathBuf` an owned growable one;
/// their sibling `String` would lose platform separator handling.
/// Why:
/// the normalizers join and strip the disposable root on these path types.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `normalize_outcome(outcome, root)` copies one process outcome with the root normalized and the duration zeroed.
/// Why:
/// timings and temporary roots vary per run while captured outcomes have both fixed.
fn normalize_outcome(
    outcome: ProcessOutcome,
    root: &Path,
) -> ProcessOutcome {
    return ProcessOutcome {
        exit_code: outcome.exit_code,
        signal: outcome.signal,
        stdout: normalize_root(outcome.stdout.as_str(), root),
        stderr: normalize_root(outcome.stderr.as_str(), root),
        duration_ms: 0.0,
    };
}

/// What:
///  Sort fixture attempts or auxiliaries by label when requested.
/// Why:
///  Concurrent completion order and some Promise.all captures vary across runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entries.sort((left, right) => left.label.localeCompare(right.label))
/// ```
fn sort_by_label<T>(
    entries: &mut [T],
    label_of: impl Fn(&T) -> &str,
) {
    entries.sort_by(|left, right| {
        return label_of(left).cmp(label_of(right));
    });
}

/// What:
///  Normalize one ledger snapshot to the captured fixture record.
/// Why:
///  Tests compare worktree states,
///  staged paths,
///  attempts and auxiliaries without timing or byte-array noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree: [...snapshot.worktree].sort(), staged: [...snapshot.staged].sort(), attempts, auxiliaries }
/// ```
pub(crate) fn normalized_fixture_ledger(
    snapshot: &LedgerSnapshot,
    root: &Path,
    sort_labels: bool,
) -> FixtureLedger {
    // What: Copy and sort worktree path states by path.
    // Why: Concurrent writes may record worktree entries in different orders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = [...snapshot.worktree].sort(([a], [b]) => a.localeCompare(b));
    // ```
    let mut worktree_entries: Vec<(String, ContentState)> = snapshot.worktree.clone();
    worktree_entries.sort_by(|left, right| {
        return left.0.cmp(&right.0);
    });
    let mut worktree: Vec<FixturePathState> = Vec::with_capacity(worktree_entries.len());
    for (path, content) in worktree_entries {
        worktree.push(FixturePathState {
            path: normalize_root(path.as_str(), root),
            content,
        });
    }
    // What: Copy and sort deliberately staged paths.
    // Why: Staged markers are a set whose insertion order may vary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staged = [...snapshot.staged].sort();
    // ```
    let mut staged: Vec<String> = snapshot.staged.clone();
    staged.sort();
    // What: Project each attempt into the normalized fixture shape.
    // Why: Attempt captures become content digests and timing fields become zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = snapshot.attempts.map(normalizeAttempt);
    // ```
    let mut attempts: Vec<FixtureAttempt> = Vec::with_capacity(snapshot.attempts.len());
    for attempt in &snapshot.attempts {
        let mut captured: Vec<FixturePathState> = Vec::with_capacity(attempt.captured.len());
        for entry in &attempt.captured {
            captured.push(FixturePathState {
                path: normalize_root(entry.path.as_str(), root),
                content: content_of(entry.bytes.as_ref().map(CapturedBytes::as_slice)),
            });
        }
        let label: String = normalize_root(attempt.label.as_str(), root);
        let token: String = normalize_root(attempt.token.as_str(), root);
        let selected_paths: Vec<String> = attempt
            .selected_paths
            .iter()
            .map(|path| return normalize_root(path.as_str(), root))
            .collect();
        attempts.push(FixtureAttempt {
            label,
            token,
            mode: attempt.mode,
            selected_paths,
            captured,
            started_at: 0.0,
            head_before: normalize_root(attempt.head_before.as_str(), root),
            expected_branch: normalize_root(attempt.expected_branch.as_str(), root),
            outcome: normalize_outcome(attempt.outcome.clone(), root),
            killed: attempt.killed,
            requires_remote: attempt.requires_remote,
        });
    }
    // What: Project each auxiliary command into the normalized fixture shape.
    // Why: Auxiliary durations vary while arguments and exits are fixed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const auxiliaries = snapshot.auxiliaries.map(normalizeAuxiliary);
    // ```
    let mut auxiliaries: Vec<FixtureAuxiliary> = Vec::with_capacity(snapshot.auxiliaries.len());
    for auxiliary in &snapshot.auxiliaries {
        auxiliaries.push(FixtureAuxiliary {
            label: normalize_root(auxiliary.label.as_str(), root),
            outcome: normalize_outcome(auxiliary.outcome.clone(), root),
            must_succeed: auxiliary.must_succeed,
            wrapper: auxiliary.wrapper,
        });
    }
    // What: Sort attempts and auxiliaries by label when the scenario is concurrent or rejected.
    // Why: Captured rows use label order for those nondeterministic completion sets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sortLabels) { attempts.sort(byLabel); auxiliaries.sort(byLabel); }
    // ```
    if sort_labels {
        sort_by_label(&mut attempts, |attempt| return attempt.label.as_str());
        sort_by_label(&mut auxiliaries, |auxiliary| {
            return auxiliary.label.as_str();
        });
    }
    return FixtureLedger {
        worktree,
        staged,
        attempts,
        auxiliaries,
    };
}

/// What:
///  Walk a worktree and collect every file with its byte length and content state.
/// Why:
///  Final worktree digests prove path bytes the workload wrote remain intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recursive readdir and readFile snapshot
/// ```
fn walk_files(
    directory: &Path,
    worktree: &Path,
    files: &mut Vec<FixtureFile>,
) -> Result<(), String> {
    // What: Read directory entries and visit them in name order.
    // Why: Sorting here keeps recursion deterministic before the final sort.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = (await readdir(directory)).sort();
    // ```
    let reading = fs::read_dir(directory).map_err(|error| return error.to_string())?;
    let mut entries: Vec<PathBuf> = Vec::new();
    for listed_entry in reading {
        let entry = listed_entry.map_err(|error| return error.to_string())?;
        entries.push(entry.path());
    }
    entries.sort();
    for path in entries {
        // What: Check whether this entry is a directory.
        // Why: Worktree files may live in nested directories.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const info = await stat(path);
        // ```
        let metadata = fs::metadata(path.as_path()).map_err(|error| return error.to_string())?;
        if metadata.is_dir() {
            walk_files(path.as_path(), worktree, files)?;
            continue;
        }
        // What: Read file bytes and build its normalized snapshot record.
        // Why: Tests compare exact byte length and SHA-256 content state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = await readFile(path);
        // files.push({ path: relative(worktree, path), byteLength: bytes.length, content: contentOf(bytes) });
        // ```
        let bytes: Vec<u8> = fs::read(path.as_path()).map_err(|error| return error.to_string())?;
        let relative_path = path
            .strip_prefix(worktree)
            .map_err(|error| return error.to_string())?;
        files.push(FixtureFile {
            path: relative_path
                .to_string_lossy()
                .split('\\')
                .collect::<Vec<&str>>()
                .join("/"),
            byte_length: bytes.len(),
            content: content_of(Some(bytes.as_slice())),
        });
    }
    return Ok(());
}

/// What:
///  Return sorted final worktree files for one fixture root.
/// Why:
///  Tests compare final path digests against the captured worktree snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // final worktree file snapshot
/// ```
pub(crate) fn snapshot_fixture_files(worktree: &Path) -> Result<Vec<FixtureFile>, String> {
    // What: Collect every file under the worktree recursively.
    // Why: Empty directories and missing trees produce an empty list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = [];
    // ```
    let mut files: Vec<FixtureFile> = Vec::new();
    if !worktree.exists() {
        return Ok(files);
    }
    walk_files(worktree, worktree, &mut files)?;
    // What: Sort files by relative path.
    // Why: Directory traversal order differs from the fixture's sorted list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // files.sort((left, right) => left.path.localeCompare(right.path));
    // ```
    files.sort_by(|left, right| {
        return left.path.cmp(&right.path);
    });
    return Ok(files);
}

/// What:
///  Convert recorded process specifications into normalized fixture invocations.
/// Why:
///  Tests compare every argument,
///  directory and environment against the captured corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// invocations.map(spec => ({ args: spec.args, cwd: normalizePath(spec.cwd), env: normalizeEnv(spec.env) }));
/// ```
pub(crate) fn normalized_invocations(
    process: &NativeWorkerProcess,
    root: &Path,
) -> Vec<FixtureInvocation> {
    // What: Lock the process state and copy its recorded specifications.
    // Why: Recording order is the invocation order for sequential scenarios.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const specs = state.invocations;
    // ```
    let state = process.state();
    let guard = state
        .lock()
        .expect("the native process state lock is healthy");
    let mut invocations: Vec<FixtureInvocation> = Vec::with_capacity(guard.invocations.len());
    for spec in &guard.invocations {
        let args: Vec<String> = spec
            .args
            .iter()
            .map(|word| return normalize_root(word.as_str(), root))
            .collect();
        let mut env: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in &spec.env {
            env.insert(name.clone(), normalize_root(value.as_str(), root));
        }
        invocations.push(FixtureInvocation {
            args,
            cwd: normalize_path(spec.cwd.as_path(), root),
            env,
        });
    }
    return invocations;
}

/// What:
///  Sort fixture invocations by their canonical JSON text.
/// Why:
///  Scenarios whose TypeScript code starts several processes through Promise.all have variable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// invocations.sort((left, right) => JSON.stringify(left).localeCompare(JSON.stringify(right)))
/// ```
pub(crate) fn sort_invocations_by_json(invocations: &mut [FixtureInvocation]) {
    invocations.sort_by(|left, right| {
        let left_text: String = serde_json::to_string(left).expect("an invocation serializes");
        let right_text: String = serde_json::to_string(right).expect("an invocation serializes");
        return left_text.cmp(&right_text);
    });
}
