//! What:
//!  Fixture snapshots,
//!  temporary roots and repository metadata shared by the worker tests.
//! Why:
//!  The captured launch and worktree cases compare one normalized ledger shape,
//!  and the launch tests need the same complete environment and repository metadata.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-only helpers for ledger snapshots and repository metadata
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    ContentState,
    LedgerSnapshot,
    ProcessOutcome,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use serde::Deserialize;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use serde_json::Value;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::collections::BTreeMap;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::fs;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::path::{
    Path,
    PathBuf,
};

/// Expected worktree entry in a normalized ledger snapshot.
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct ExpectedWorktreeEntry {
    /// Repository path.
    pub path: String,
    /// Recorded content state.
    pub content: ContentState,
}

/// Expected normalized ledger snapshot shape in the committed fixtures.
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct ExpectedSnapshot {
    /// Worktree entries sorted by path.
    pub worktree: Vec<ExpectedWorktreeEntry>,
    /// Staged paths sorted by name.
    pub staged: Vec<String>,
    /// Attempts in completion order.
    pub attempts: Vec<AttemptRecord>,
    /// Auxiliaries in completion order.
    pub auxiliaries: Vec<AuxiliaryRecord>,
}

/// One expected process invocation in the captured fixture shape.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub(crate) struct ExpectedInvocation {
    /// Executable path or name.
    pub command: String,
    /// Argument vector.
    pub args: Vec<String>,
    /// Working directory as normalized text.
    pub cwd: String,
    /// Complete child environment.
    pub env: BTreeMap<String, String>,
}

/// Test repository metadata implementing the worker metadata trait.
pub(crate) struct TestRepository {
    /// Worktree directory.
    pub worktree: PathBuf,
    /// Expected branch.
    pub branch: String,
    /// Real Git program path or name.
    pub real_git: PathBuf,
    /// Complete real-Git environment.
    pub real_environment: BTreeMap<String, String>,
    /// Complete wrapper environment.
    pub wrapper_environment: BTreeMap<String, String>,
    /// Ordinary editor program path.
    pub editor_program: PathBuf,
    /// Scripted editor program path.
    pub scripted_editor_program: PathBuf,
}

/// What:
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl ConcurrentWorkerRepository for TestRepository {
    /// What:
    ///  Answer one trait method call.
    /// Why:
    ///  The worker uses this operation through the trait.
    fn worktree(&self) -> &Path {
        return self.worktree.as_path();
    }

    /// What:
    ///  Return the expected branch name.
    /// Why:
    ///  Attempts record the branch at launch.
    fn branch(&self) -> &str {
        return self.branch.as_str();
    }

    /// What:
    ///  Return the real Git program path.
    /// Why:
    ///  Head and index reads use this program.
    fn real_git(&self) -> &Path {
        return self.real_git.as_path();
    }

    /// What:
    ///  Return the real Git environment.
    /// Why:
    ///  Setup and real Git reads run with this complete map.
    fn real_environment(&self) -> &BTreeMap<String, String> {
        return &self.real_environment;
    }

    /// What:
    ///  Return the wrapper environment.
    /// Why:
    ///  Wrapper attempts and auxiliaries run with this complete map.
    fn wrapper_environment(&self) -> &BTreeMap<String, String> {
        return &self.wrapper_environment;
    }

    /// What:
    ///  Return the ordinary editor program path.
    /// Why:
    ///  Foreign commits set GIT_EDITOR to this path.
    fn editor_program(&self) -> &Path {
        return self.editor_program.as_path();
    }

    /// What:
    ///  Return the scripted editor program path.
    /// Why:
    ///  Editor attempt options name this path.
    fn scripted_editor_program(&self) -> &Path {
        return self.scripted_editor_program.as_path();
    }
}

/// Create a disposable root under the target test scratch directory.
pub(crate) fn fresh_root(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&base).expect("the test scratch root is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base)
        .expect("the fixture scratch root is made");
}

/// Replace every occurrence of the temporary root in text.
pub(crate) fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text
        .split(root_text.as_str())
        .collect::<Vec<&str>>()
        .join("<root>");
}

/// Replace the temporary root in a path and spell it as text.
pub(crate) fn normalize_path(
    path: &Path,
    root: &Path,
) -> String {
    return normalize_root(path.to_string_lossy().as_ref(), root);
}

/// Normalize one attempt record's timing facts to the captured zeros.
pub(crate) fn normalize_attempt(mut record: AttemptRecord) -> AttemptRecord {
    record.started_at = 0.0;
    record.outcome = normalize_outcome(record.outcome);
    return record;
}

/// Normalize one auxiliary record's duration to the captured zero.
pub(crate) fn normalize_auxiliary(mut record: AuxiliaryRecord) -> AuxiliaryRecord {
    record.outcome = normalize_outcome(record.outcome);
    return record;
}

/// Normalize one outcome's duration to the captured zero.
pub(crate) fn normalize_outcome(mut outcome: ProcessOutcome) -> ProcessOutcome {
    outcome.duration_ms = 0.0;
    return outcome;
}

/// Normalize a ledger snapshot into the fixture's sorted/zeroed shape.
pub(crate) fn normalized_snapshot(snapshot: &LedgerSnapshot) -> ExpectedSnapshot {
    let mut entries: Vec<(String, ContentState)> = snapshot.worktree.clone();
    entries.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut worktree: Vec<ExpectedWorktreeEntry> = Vec::with_capacity(entries.len());
    for (path, content) in entries {
        worktree.push(ExpectedWorktreeEntry {
            path,
            content,
        });
    }
    let mut staged: Vec<String> = snapshot.staged.clone();
    staged.sort();
    let mut attempts: Vec<AttemptRecord> = Vec::with_capacity(snapshot.attempts.len());
    for attempt in snapshot.attempts.clone() {
        attempts.push(normalize_attempt(attempt));
    }
    let mut auxiliaries: Vec<AuxiliaryRecord> = Vec::with_capacity(snapshot.auxiliaries.len());
    for auxiliary in snapshot.auxiliaries.clone() {
        auxiliaries.push(normalize_auxiliary(auxiliary));
    }
    return ExpectedSnapshot {
        worktree,
        staged,
        attempts,
        auxiliaries,
    };
}

/// Build the base environment every captured worker fixture uses.
pub(crate) fn base_environment(root: &Path) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("HOME"), path_text(&root.join("home")));
    environment.insert(
        String::from("XDG_CONFIG_HOME"),
        path_text(&root.join("home").join(".config")),
    );
    environment.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    environment.insert(String::from("LANG"), String::from("C"));
    environment.insert(String::from("LC_ALL"), String::from("C"));
    environment.insert(
        String::from("E2E_MARKER_DIR"),
        path_text(&root.join("markers")),
    );
    environment.insert(String::from("E2E_LOG_DIR"), path_text(&root.join("logs")));
    return environment;
}

/// Spell one path as text for a fixture environment map.
pub(crate) fn path_text(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// Build the captured launch repository metadata under one temporary root.
pub(crate) fn launch_repository(root: &Path) -> TestRepository {
    let mut real_environment: BTreeMap<String, String> = base_environment(root);
    real_environment.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    let mut wrapper_environment: BTreeMap<String, String> = base_environment(root);
    wrapper_environment.insert(
        String::from("PATH"),
        format!("{}:/usr/bin:/bin", path_text(&root.join("wrapbin"))),
    );
    wrapper_environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        path_text(&root.join("runtime")),
    );
    return TestRepository {
        worktree: root.join("repo"),
        branch: String::from("main"),
        real_git: root.join("standin").join("realgit"),
        real_environment,
        wrapper_environment,
        editor_program: root.join("tools").join("editor"),
        scripted_editor_program: root.join("tools").join("scripted-editor"),
    };
}

/// Write the fixture's input files under the repository worktree.
pub(crate) fn write_input_files(
    root: &Path,
    files: &Value,
) {
    let worktree: PathBuf = root.join("repo");
    fs::create_dir_all(&worktree).expect("the fixture worktree is made");
    let entries = files.as_array().expect("input files are a list");
    for file in entries {
        let relative = file["path"].as_str().expect("a file names its path");
        let bytes: Vec<u8> =
            serde_json::from_value(file["bytes"].clone()).expect("file bytes are a byte array");
        let absolute = worktree.join(relative);
        if let Some(parent) = absolute.parent() {
            fs::create_dir_all(parent).expect("the file parent is made");
        }
        fs::write(&absolute, bytes).expect("the fixture file is written");
    }
}
