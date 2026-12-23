//! What:
//!  Shared fixture conversion and disposable repository helpers for the shared-file workload tests.
//! Why:
//!  Reference-driven tests need the exact expected options,
//!  a ready scratch repository and synthetic attempt records without duplicating fixture readers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-only helpers for the shared-file workload tests
//! ```

/// Import the repository option and ready repository records.
/// What:
///     `RepositoryOptions`,
/// `RepositoryWorktree`,
/// `RepositoryHooks`,
/// `RepositoryHookMode`,
/// `SeedFile`,
/// `ScenarioRepository` and `ScenarioService` describe the ready scenario.
/// Why:
///     The tests construct a scratch repository matching the captured options and compare defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions, ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
    SeedFile,
};
/// Import the closed hook event type.
/// What:
///     `HookEvent` is the typed hook event word set used by repository options.
/// Why:
///     The option comparison converts captured event words into this enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HookEvent = 'pre-commit' | 'prepare-commit-msg' | 'commit-msg' | 'post-commit';
/// ```
use crate::commit_helper_hook_program::HookEvent;
/// Import the attempt and process records used by synthetic expectation cases.
/// What:
///     `AttemptMode`,
/// `AttemptRecord`,
/// `CapturedBytes`,
/// `CapturedPath` and `ProcessOutcome` are the ledger attempts the expectation helpers inspect.
/// Why:
///     The planted failure cases build complete records matching the TypeScript unit-test fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    CapturedBytes,
    CapturedPath,
    ProcessOutcome,
};
/// Import the captured summary trace record.
/// What:
///     `CommitShapeTrace` is the trace document a scenario context carries.
/// Why:
///     These workloads do not read the trace,
/// so a minimal trace value satisfies the context type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitShapeTrace = { schemaVersion: 1; source: ''; commitCount: 0; pathCount: 0; commits: [] };
/// ```
use crate::commit_shape_trace::CommitShapeTrace;
/// Import the shared-file path constant.
/// What:
///     `SHARED_PATH` is the repository path named by the scenarios and synthetic attempts.
/// Why:
///     Test repository seeds and attempt captures use the production constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_PATH = 'shared.txt';
/// ```
use crate::scenario_file_hunks::SHARED_PATH;
/// Import the workload reference records.
/// What:
///     `ReferenceRepositoryOptions` and `ReferenceRow` are the typed fixture structures.
/// Why:
///     The conversion builds expected repository options and scratch repositories from one row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReferenceRow } from './workload_shared_edits_reference_fixtures.ts';
/// ```
use crate::workload_shared_edits::OVERLAPPING_HUNKS_SCENARIO;
/// What:
/// `ReferenceDocument`,
/// `ReferenceRepositoryOptions` and `ReferenceRow` are the typed reference fixture document,
/// its option record and one case row.
/// Why:
/// the conversion builds expected repository options and scratch repositories from one reference row.
use crate::workload_shared_edits_reference_fixtures::{
    ReferenceDocument,
    ReferenceRepositoryOptions,
    ReferenceRow,
};
/// Import filesystem and path helpers.
/// What:
///     `fs` creates directories and writes seed files,
///     while `Path` and `PathBuf` name the scratch locations.
/// Why:
///     The flow tests run against a disposable folder under the crate target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::collections::BTreeMap;
/// What:
/// `fs` creates directories and writes seed files;
/// its sibling `std::fs::File` would need manual buffering and closing.
/// Why:
/// the test fixture creates its disposable folders and writes seed files.
use std::fs;
/// What:
/// `Path` is a borrowed filesystem path and `PathBuf` an owned growable one;
/// their sibling `String` would lose platform separator handling.
/// Why:
/// the test fixture joins and creates paths under its disposable root.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Convert one captured repository option record into the production record.
/// Why:
///  Tests compare the workload's repository options against this converted expected value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionsFromReference(expected: ReferenceRepositoryOptions): RepositoryOptions
/// ```
pub(crate) fn options_from_reference(expected: &ReferenceRepositoryOptions) -> RepositoryOptions {
    // What: Convert the worktree word into the typed option.
    // Why: Unknown fixture words mean the capture changed and should fail loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = expected.worktree;
    // ```
    let worktree: RepositoryWorktree = RepositoryWorktree::from_word(expected.worktree.as_str())
        .expect("the captured worktree word is known");
    // What: Convert the hooks word into the typed option.
    // Why: The repository helper defaults to `none` and scenarios may override.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hooks = expected.hooks;
    // ```
    let hooks: RepositoryHooks = RepositoryHooks::from_word(expected.hooks.as_str())
        .expect("the captured hooks word is known");
    // What: Convert each captured hook event word into the typed event enum.
    // Why: The production record holds typed events rather than strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hookEvents = expected.hookEvents.map(...);
    // ```
    let mut hook_events: Vec<HookEvent> = Vec::with_capacity(expected.hook_events.len());
    for word in &expected.hook_events {
        hook_events.push(
            HookEvent::from_word(word.as_str()).expect("the captured hook event word is known"),
        );
    }
    // What: Convert the optional hook mode word.
    // Why: The only captured mode is the lint-staged behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hookMode = expected.hookMode;
    // ```
    let hook_mode: Option<RepositoryHookMode> = expected.hook_mode.as_ref().map(|word| {
        assert_eq!(word, "lint-staged", "captured hook mode is lint-staged");
        return RepositoryHookMode::LintStaged;
    });
    // What: Copy each seed file's path and exact bytes.
    // Why: The scratch repository writes these bytes before the workload reads the base file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = expected.seedFiles.map(({ path, bytes }) => ({ path, bytes: Buffer.from(bytes.data) }));
    // ```
    let mut seed_files: Vec<SeedFile> = Vec::with_capacity(expected.seed_files.len());
    for file in &expected.seed_files {
        seed_files.push(SeedFile {
            path: file.path.clone(),
            bytes: file.bytes.0.clone(),
        });
    }
    // What: Return the complete expected repository option record.
    // Why: Comparisons and scratch setup share one conversion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { worktree, hooks, hookEvents, signing: expected.signing, hookMode, editorTrailer: expected.editorTrailer, afterCommitRecords: expected.afterCommitRecords, seedFiles };
    // ```
    return RepositoryOptions {
        worktree,
        hooks,
        hook_events,
        hook_mode,
        signing: expected.signing,
        editor_trailer: expected.editor_trailer,
        after_commit_records: expected.after_commit_records,
        seed_files,
    };
}

/// What:
///  A failed overlapping attempt finding naming the shared path.
/// Why:
///  The positive overlap row expects the conflict finding in the second attempt's stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFLICT_FINDING = '{"schemaVersion":1,...,"code":"concurrent-commit/replay-conflict"}\n';
/// ```
const CONFLICT_FINDING: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"core-finding\",\"trigger\":\"pre-forward\",\"coreId\":\"concurrent-commit\",\"code\":\"concurrent-commit/replay-conflict\",\"message\":\"overlap on `shared.txt`\"}\n";

/// What:
///  Find one captured reference row by scenario and seed.
/// Why:
///  The flow and failure controls use fixed corpus rows without copying their values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// document.rows.find((row) => row.scenario === scenario && row.seed === seed)
/// ```
pub(crate) fn find_row<'a>(
    document: &'a ReferenceDocument,
    scenario: &str,
    seed: u32,
) -> &'a ReferenceRow {
    // What: Search the corpus rows for the named pair.
    // Why: Missing rows are reported as a fixture defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return document.rows.find(...);
    // ```
    return document
        .rows
        .iter()
        .find(|row| return row.scenario == scenario && row.seed == seed)
        .unwrap_or_else(|| panic!("reference row {scenario} seed {seed} is missing"));
}

/// What:
///  Build process outcomes matching one captured row's observed exits.
/// Why:
///  The recording wrapper exits zero for landings and one with the conflict finding for overlaps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row.observed.exits.map(({ exitCode }) => ({ exitCode, stderr: ... }))
/// ```
pub(crate) fn outcomes_for_row(row: &ReferenceRow) -> Vec<ProcessOutcome> {
    // What: Reserve one configured outcome per captured attempt exit.
    // Why: Starts consume these outcomes in agent order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcomes = [];
    // ```
    let mut outcomes: Vec<ProcessOutcome> = Vec::with_capacity(row.observed.exits.len());
    for exit in &row.observed.exits {
        // What: Give a failed overlapping attempt the captured conflict finding.
        // Why: The conflict expectation reads the finding code from stderr.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stderr = row.scenario === 'shared-file-overlapping-hunks' && exit.exitCode !== 0 ? CONFLICT_FINDING : '';
        // ```
        let stderr: &str = if row.scenario == OVERLAPPING_HUNKS_SCENARIO && exit.exit_code != 0 {
            CONFLICT_FINDING
        } else {
            ""
        };
        outcomes.push(settled(exit.exit_code as f64, stderr));
    }
    return outcomes;
}

/// What:
///  Build one disposable repository record under a fresh scratch root.
/// Why:
///  The real workload writes worktree files,
///  creates marker directories and polls service work under this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryForRow(root: Path, row: ReferenceRow): ScenarioRepository
/// ```
pub(crate) fn repository_for_row(
    root: &Path,
    row: &ReferenceRow,
) -> Result<ScenarioRepository, String> {
    // What: Choose the main worktree and shared administrative directories.
    // Why: The scenario options use the main worktree with no linked checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = join(root, 'repo'); const markers = join(root, 'markers'); ...
    // ```
    let worktree: PathBuf = root.join("repo");
    let markers: PathBuf = root.join("markers");
    let logs: PathBuf = root.join("logs");
    let tools: PathBuf = root.join("tools");
    let common_dir: PathBuf = worktree.join(".git");
    // What: Create the directories the workload and service settlement expect.
    // Why: Worktree writes and marker directories must be creatable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all([worktree, markers, logs, tools, commonDir].map((dir) => mkdir(dir, { recursive: true })));
    // ```
    for directory in [&worktree, &markers, &logs, &tools, &common_dir] {
        fs::create_dir_all(directory).map_err(|error| return error.to_string())?;
    }
    // What: Convert the captured repository options into the production record.
    // Why: The repository carries the options the scenario was created with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = optionsFromReference(row.repositoryOptions);
    // ```
    let options: RepositoryOptions = options_from_reference(&row.repository_options);
    // What: Write each seed file into the main worktree.
    // Why: The workload reads the shared base file from the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const file of options.seedFiles) await writeFile(join(worktree, file.path), file.bytes);
    // ```
    for file in &options.seed_files {
        let destination: PathBuf = worktree.join(file.path.as_str());
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| return error.to_string())?;
        }
        fs::write(destination.as_path(), file.bytes.as_slice())
            .map_err(|error| return error.to_string())?;
    }
    // What: Build the minimal wrapper and real-Git environments.
    // Why: The process stand-in inspects the environment and never resolves executables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperEnv = {}; const realEnv = {};
    // ```
    let wrapper_env: BTreeMap<String, String> = BTreeMap::new();
    let real_env: BTreeMap<String, String> = BTreeMap::new();
    // What: Assemble the ready scenario repository record.
    // Why: The workload accesses paths and environments through this one handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, worktree, commonDir, gitDir: commonDir, remote, branch: 'main', realGit: join(root, 'real-git'), markerDir: markers, logDir: logs, editorProgram: ..., scriptedEditorProgram: ..., service: { runtime: join(root, 'runtime') }, wrapperEnv, realEnv, options };
    // ```
    return Ok(ScenarioRepository {
        root: root.to_path_buf(),
        worktree,
        common_dir: common_dir.clone(),
        git_dir: common_dir,
        remote: root.join("remote.git"),
        branch: String::from("main"),
        real_git: root.join("real-git"),
        marker_dir: markers,
        log_dir: logs,
        editor_program: tools.join("editor"),
        scripted_editor_program: tools.join("scripted-editor"),
        service: ScenarioService {
            runtime: root.join("runtime"),
        },
        wrapper_env,
        real_env,
        options,
    });
}

/// What:
///  Build the fixed sixty-line unit-test base file.
/// Why:
///  The captured planted and rejection cases start from this plain line list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Array.from({ length: SHARED_LINES }, (_, i) => `base line ${String(i)}`)
/// ```
pub(crate) fn base_lines() -> Vec<String> {
    // What: Reserve one line per shared-line index.
    // Why: The unit tests use the production shared line count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = [];
    // ```
    let mut lines: Vec<String> = Vec::with_capacity(crate::scenario_file_hunks::SHARED_LINES);
    for index in 0..crate::scenario_file_hunks::SHARED_LINES {
        // What: Format one plain base line with its index.
        // Why: The planted expectations depend on this exact unit-test text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`base line ${index}`);
        // ```
        lines.push(format!("base line {index}"));
    }
    return lines;
}

/// What:
///  Build one synthetic finished attempt matching the TypeScript unit-test records.
/// Why:
///  The planted expectation cases depend on labels,
///  captured bytes,
///  exits and stderr lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attemptOf({ label, exitCode, captured, stderr })
/// ```
pub(crate) fn attempt_of(
    label: &str,
    exit_code: f64,
    captured: &str,
    stderr: &str,
) -> AttemptRecord {
    // What: Build the captured path entry with exact UTF-8 bytes.
    // Why: Captured text comparisons decode these bytes directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const capturedPath = { path: SHARED_PATH, bytes: Buffer.from(captured) };
    // ```
    let captured_path: CapturedPath = CapturedPath {
        path: SHARED_PATH.to_owned(),
        bytes: Some(CapturedBytes(captured.as_bytes().to_vec())),
    };
    // What: Build the settled outcome with the requested exit and stderr.
    // Why: Conflict and already-committed findings are read from stderr and the exit code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = { exitCode, stdout: '', stderr, durationMs: 1 };
    // ```
    let outcome: ProcessOutcome = ProcessOutcome {
        exit_code,
        signal: None,
        stdout: String::new(),
        stderr: stderr.to_owned(),
        duration_ms: 1.0,
    };
    // What: Assemble the complete attempt record.
    // Why: The expectation helpers read labels,
    //       selected paths,
    //       captured entries and outcomes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { label, token: `E2E-TOKEN-${label}`, mode: 'explicit', selectedPaths: [SHARED_PATH], captured: [capturedPath], startedAt: 0, headBefore: 'seed-commit', expectedBranch: 'main', outcome, killed: false, requiresRemote: true };
    // ```
    return AttemptRecord {
        label: label.to_owned(),
        token: format!("E2E-TOKEN-{label}"),
        mode: AttemptMode::Explicit,
        selected_paths: vec![SHARED_PATH.to_owned()],
        captured: vec![captured_path],
        started_at: 0.0,
        head_before: String::from("seed-commit"),
        expected_branch: String::from("main"),
        outcome,
        killed: false,
        requires_remote: true,
    };
}

/// What:
///  Build one settled process outcome for the recording stand-in.
/// Why:
///  Flow tests configure exits and failure findings per agent without verbose struct literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settled(exitCode, stderr): ProcessOutcome
/// ```
pub(crate) fn settled(
    exit_code: f64,
    stderr: &str,
) -> ProcessOutcome {
    // What: Build the outcome with empty stdout and the configured exit and stderr.
    // Why: The expectations read exit code and stderr only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { exitCode, stdout: '', stderr, durationMs: 1 };
    // ```
    return ProcessOutcome {
        exit_code,
        signal: None,
        stdout: String::new(),
        stderr: stderr.to_owned(),
        duration_ms: 1.0,
    };
}

/// What:
///  Build a minimal empty trace for scenario contexts.
/// Why:
///  The shared-file workloads do not inspect trace commits but the context stores one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyTrace(): CommitShapeTrace
/// ```
pub(crate) fn empty_trace() -> CommitShapeTrace {
    // What: Return a schema-one trace with no commits or paths.
    // Why: Only the field presence matters to these workloads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { schemaVersion: 1, source: '', commitCount: 0, pathCount: 0, commits: [] };
    // ```
    return CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
}

/// What:
///  Build the marker directory of one prepared agent label.
/// Why:
///  Flow tests probe whether the second agent's release file existed at service restart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preparedDirectory(root: Path, label: string): string
/// ```
pub(crate) fn prepared_directory(
    root: &Path,
    label: &str,
) -> PathBuf {
    // What: Join the scenario marker directory with the agent label suffix.
    // Why: The prepared barrier uses this exact directory layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(root, 'markers', `${label}-prepared`);
    // ```
    return root
        .join("markers")
        .join(format!("{label}-prepared"));
}
