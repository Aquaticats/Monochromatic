//! What:
//!  Disposable repository and normalization helpers for the workload fixture controls.
//! Why:
//!  The tests build one concrete scenario repository under a temporary root and compare normalized options,
//!  ledger snapshots,
//!  files and invocations against the committed TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-only fixture readers and repository builder
//! ```

/// Import the recording process stand-in and its mode mapper.
/// What:
///     `WorkloadRecordingProcess` answers invocations and `mode_for_case` selects behavior.
/// Why:
///     The workload cases run without Git or a service through this typed boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = new RecordingProcess(modeForCase(scenario, mode));
/// ```
use crate::workload_index_and_degradation_recording_process::{
    WorkloadRecordingProcess,
    mode_for_case,
};
/// Import the fixture reader and typed records.
/// What:
///     `parse_fixture`,
/// `WorkloadFixture` and the case records are the captured oracle types.
/// Why:
///     Every control reads one committed document through the same parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = parseWorkloadFixture(text);
/// ```
use crate::workload_index_and_degradation_reference_fixtures::{
    FixtureFile,
    FixtureLedger,
    FixtureRepositoryOptions,
    FixtureWorkloadCase,
    WorkloadFixture,
    parse_fixture,
};
/// Import the committed fixture text.
/// What:
///     The JSON document is compiled into the test binary.
/// Why:
///     Tests never depend on the current working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/workload-index-and-degradation/workload-index-and-degradation.json', 'utf8')
/// ```
const FIXTURE_TEXT: &str =
    include_str!("../fixtures/workload-index-and-degradation/workload-index-and-degradation.json");
/// Import the hook event type used by option conversion.
/// What:
///     `HookEvent` is the closed set of Git hook event words.
/// Why:
///     Captured hook event words convert back into the typed option list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HookEvent = 'commit-msg' | 'post-commit' | 'pre-commit' | 'prepare-commit-msg';
/// ```
use crate::commit_helper_hook_program::HookEvent;
/// Import the trace and seeded random types.
/// What:
///     `CommitShapeTrace` fills the context trace field and `SeededRandom` replays the captured workload generator.
/// Why:
///     Both scenarios ignore the trace but the context requires one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trace: CommitShapeTrace = { schemaVersion: 1, source: '', commitCount: 0, pathCount: 0, commits: [] };
/// ```
use crate::commit_shape_trace::CommitShapeTrace;
/// Import the scenario context and runtime record types.
/// What:
///     `ScenarioContext` carries the repository,
///     ledger and seeded source into the workload.
/// Why:
///     Each case calls the public workload entry point with the same context shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = { repository, ledger, random, trace, gitVersion };
/// ```
use crate::concurrent_catalog_scenario_types::ScenarioContext;
/// Import the mutable scenario ledger and its snapshot.
/// What:
///     `WorkloadLedger` records the run and `LedgerSnapshot` is its copied state.
/// Why:
///     The case runs against a fresh ledger and compares the normalized snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = createLedger();
/// ```
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    create_ledger,
};
/// Import the hook mode type used by option conversion.
/// What:
///     `RepositoryHookMode::LintStaged` is the only supported extra hook mode.
/// Why:
///     The captured `lint-staged` word converts back to the typed enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HookMode = 'lint-staged';
/// ```
use crate::concurrent_repository_model::RepositoryHookMode;
/// Import repository option types and helpers.
/// What:
///     `RepositoryOptions`,
/// `RepositoryOverrides`,
/// `ScenarioRepository`,
/// `ScenarioService` and the worktree and hook words build the scenario checkout record.
/// Why:
///     The workload reads the concrete live repository record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository: ScenarioRepository = { root, worktree, markerDir, ... };
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
    SeedFile,
};
/// Import attempt and auxiliary normalization helpers.
/// What:
///     `normalize_attempt`,
/// `normalize_auxiliary` and `normalize_outcome` zero timing fields.
/// Why:
///     Captured ledger rows have zeroed start time and durations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record.startedAt = 0; record.outcome.durationMs = 0;
/// ```
use crate::concurrent_worker_test_support::{
    base_environment,
    fresh_root,
    normalize_attempt,
    normalize_auxiliary,
    path_text,
};
/// What:
///     `RepositoryOverrides` carries only the non-default repository options,
/// and `repository_options` fills every other field with the shared defaults.
/// Why:
///     the test fixture builds its repository from these overrides plus the defaults.
use crate::scenario_worker_plans::{
    RepositoryOverrides,
    repository_options,
};
/// What:
///     `SeededRandom` forks per label and draws deterministic values,
/// and `derive_seed_from_number` mixes a numeric seed and label into one root seed.
/// Why:
///     the test fixture replays each captured workload from its printed numeric seed.
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
/// Import maps,
/// filesystem and paths.
/// What:
///     `BTreeMap` is the sorted environment map,
///     `fs` creates fixture folders and reads worktree files and `PathBuf` owns repository paths.
/// Why:
///     Repository setup and file checks use the disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync } from 'node:fs';
/// ```
use std::collections::BTreeMap;
/// What:
///     `fs` gives plain functions to create fixture folders and read worktree files;
///     its sibling `std::fs::File` would need manual buffering and closing.
/// Why:
///     the fixture creates its disposable directories and reads files back to compare.
use std::fs;
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` an owned growable one;
///     their sibling `String` would lose platform separator handling.
/// Why:
///     the fixture joins,
///     creates and compares paths under its disposable root.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The outcome of running one captured workload case.
/// Why:
///  The root must stay alive while files,
///  invocations and ledger snapshots are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { root, result, ledger, process }
/// ```
pub(crate) struct WorkloadRun {
    /// Disposable repository root kept alive for assertions.
    pub(crate) root: tempfile::TempDir,
    /// Returned expectations or rejection.
    pub(crate) result: Result<crate::concurrent_catalog_scenario_types::Expectations, String>,
    /// Ledger snapshot after the run.
    pub(crate) ledger: crate::concurrent_report_ledger_model::LedgerSnapshot,
    /// Recording process stand-in with its invocations.
    pub(crate) process: WorkloadRecordingProcess,
}

/// What:
///  Parse the committed fixture once for a control.
/// Why:
///  Every test receives the same typed oracle document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseWorkloadFixture(text)
/// ```
pub(crate) fn fixture() -> WorkloadFixture {
    return parse_fixture(FIXTURE_TEXT).expect("the workload fixture parses");
}

/// What:
///  Convert captured repository option fields into the typed Rust record.
/// Why:
///  The repository options test compares the public function against this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree, hooks, hookEvents, signing, seedFiles, ... }
/// ```
pub(crate) fn expected_repository_options(
    captured: &FixtureRepositoryOptions
) -> Result<RepositoryOptions, String> {
    let worktree: RepositoryWorktree =
        match RepositoryWorktree::from_word(captured.worktree.as_str()) {
            Some(value) => value,
            None => return Err(format!("unknown worktree word {}", captured.worktree)),
        };
    let hooks: RepositoryHooks = match RepositoryHooks::from_word(captured.hooks.as_str()) {
        Some(value) => value,
        None => return Err(format!("unknown hooks word {}", captured.hooks)),
    };
    let mut hook_events: Vec<HookEvent> = Vec::with_capacity(captured.hook_events.len());
    for word in &captured.hook_events {
        let event: HookEvent = match HookEvent::from_word(word.as_str()) {
            Some(value) => value,
            None => return Err(format!("unknown hook event word {word}")),
        };
        hook_events.push(event);
    }
    let hook_mode: Option<RepositoryHookMode> = match captured.hook_mode.as_deref() {
        Some("lint-staged") => Some(RepositoryHookMode::LintStaged),
        Some(other) => return Err(format!("unknown hook mode word {other}")),
        None => None,
    };
    let mut seed_files: Vec<SeedFile> = Vec::with_capacity(captured.seed_files.len());
    for file in &captured.seed_files {
        seed_files.push(SeedFile {
            path: file.path.clone(),
            bytes: file.bytes.as_slice().to_vec(),
        });
    }
    return Ok(RepositoryOptions {
        worktree,
        hooks,
        hook_events,
        hook_mode,
        signing: captured.signing,
        editor_trailer: captured.editor_trailer,
        after_commit_records: captured.after_commit_records,
        seed_files,
    });
}

/// What:
///  Build a fresh disposable scenario repository under one root.
/// Why:
///  Workloads read the concrete repository record with the captured helper paths and environments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = { root, worktree, markerDir, wrapperEnv, realEnv, ... };
/// ```
fn build_repository(root: &Path) -> ScenarioRepository {
    let directories: [PathBuf; 8] = [
        root.join("home").join(".config"),
        root.join("markers"),
        root.join("logs"),
        root.join("runtime"),
        root.join("wrapbin"),
        root.join("standin"),
        root.join("repo"),
        root.join("tools"),
    ];
    for directory in &directories {
        fs::create_dir_all(directory).expect("the fixture directory is made");
    }
    let mut real_environment: BTreeMap<String, String> = base_environment(root);
    real_environment.insert(
        String::from("PATH"),
        String::from("/usr/bin:/usr/local/bin:/usr/bin:/bin"),
    );
    let mut wrapper_environment: BTreeMap<String, String> = base_environment(root);
    wrapper_environment.insert(
        String::from("PATH"),
        format!(
            "{}:/usr/bin:/usr/local/bin:/usr/bin:/bin",
            path_text(&root.join("wrapbin"))
        ),
    );
    wrapper_environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        path_text(&root.join("runtime")),
    );
    let overrides: RepositoryOverrides = RepositoryOverrides {
        worktree: None,
        hooks: None,
        hook_events: None,
        hook_mode: None,
        signing: None,
        editor_trailer: None,
        after_commit_records: None,
        seed_files: Vec::new(),
    };
    return ScenarioRepository {
        root: root.to_path_buf(),
        worktree: root.join("repo"),
        common_dir: root.join("repo").join(".git"),
        git_dir: root.join("repo").join(".git"),
        remote: root.join("remote.git"),
        branch: String::from("main"),
        real_git: root.join("standin").join("realgit"),
        marker_dir: root.join("markers"),
        log_dir: root.join("logs"),
        editor_program: root.join("tools").join("holding-editor.cjs"),
        scripted_editor_program: root.join("tools").join("scripted-editor.cjs"),
        service: ScenarioService {
            runtime: root.join("runtime"),
        },
        wrapper_env: wrapper_environment,
        real_env: real_environment,
        options: repository_options(overrides),
    };
}

/// What:
///  Create one disposable root for a behavior control.
/// Why:
///  The control builds its own repository and keeps the root alive while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(scratch, prefix))
/// ```
pub(crate) fn fixture_root_for_controls(prefix: &str) -> tempfile::TempDir {
    return fresh_root(prefix);
}

/// What:
///  Build one concrete scenario repository for a behavior control.
/// Why:
///  Unknown-name and routing controls need the same checkout layout as captured cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildRepository(root)
/// ```
pub(crate) fn repository_for_controls(root: &Path) -> ScenarioRepository {
    return build_repository(root);
}

/// What:
///  Run one captured workload case against a disposable repository.
/// Why:
///  Repository setup,
///  context construction and process selection are identical for every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await definition.run({ repository, ledger, random: workloadRandom, trace, gitVersion });
/// ```
pub(crate) async fn run_case(case: &FixtureWorkloadCase) -> Result<WorkloadRun, String> {
    let mode = mode_for_case(case.scenario.as_str(), case.mode.as_str())?;
    let root = fresh_root("workload-index-and-degradation-");
    let repository: ScenarioRepository = build_repository(root.path());
    let mut ledger: WorkloadLedger = create_ledger();
    let scenario_seed: u32 = derive_seed_from_number(
        f64::from(case.seed),
        format!("{}@{}", case.scenario, case.git_version),
    );
    if scenario_seed != case.scenario_seed {
        return Err(format!(
            "case {} seed {} derives scenario seed {scenario_seed}, captured {}",
            case.scenario, case.seed, case.scenario_seed
        ));
    }
    let mut workload_random: SeededRandom = SeededRandom::new(scenario_seed).fork("workload");
    if workload_random.seed_u32() != case.workload_seed {
        return Err(format!(
            "case {} seed {} derives workload seed {}, captured {}",
            case.scenario,
            case.seed,
            workload_random.seed_u32(),
            case.workload_seed
        ));
    }
    let process: WorkloadRecordingProcess = WorkloadRecordingProcess {
        mode,
        invocations: std::sync::Mutex::new(Vec::new()),
    };
    let trace: CommitShapeTrace = CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
    let context: ScenarioContext<'_, ScenarioRepository> = ScenarioContext {
        repository: &repository,
        ledger: &mut ledger,
        random: &mut workload_random,
        trace: &trace,
        git_version: case.git_version.as_str(),
    };
    let result =
        crate::workload_index_and_degradation::run(case.scenario.as_str(), context, &process).await;
    let snapshot = ledger.snapshot();
    return Ok(WorkloadRun {
        root,
        result,
        ledger: snapshot,
        process,
    });
}

/// What:
///  Normalize one ledger snapshot into the captured fixture shape.
/// Why:
///  Timing fields are zeroed,
///  worktree entries and attempts sorted and auxiliary order preserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree: sorted, staged, attempts: sorted, auxiliaries }
/// ```
pub(crate) fn normalized_ledger(
    snapshot: &crate::concurrent_report_ledger_model::LedgerSnapshot
) -> FixtureLedger {
    let mut entries: Vec<(String, crate::concurrent_report_ledger_model::ContentState)> =
        snapshot.worktree.clone();
    entries.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut worktree: Vec<
        crate::workload_index_and_degradation_reference_fixtures::FixtureWorktreeEntry,
    > = Vec::with_capacity(entries.len());
    for (path, content) in entries {
        worktree.push(
            crate::workload_index_and_degradation_reference_fixtures::FixtureWorktreeEntry {
                path,
                content,
            },
        );
    }
    let mut attempts = Vec::with_capacity(snapshot.attempts.len());
    for attempt in snapshot.attempts.clone() {
        attempts.push(normalize_attempt(attempt));
    }
    attempts.sort_by(|left, right| return left.label.cmp(&right.label));
    let mut auxiliaries = Vec::with_capacity(snapshot.auxiliaries.len());
    for auxiliary in snapshot.auxiliaries.clone() {
        auxiliaries.push(normalize_auxiliary(auxiliary));
    }
    return FixtureLedger {
        worktree,
        staged: snapshot.staged.clone(),
        attempts,
        auxiliaries,
    };
}

/// What:
///  Check every captured worktree file against its exact bytes.
/// Why:
///  Ledger digests alone would not preserve the path bytes a reader needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of files) expect(readFileSync(join(root, 'repo', file.path))).toEqual(file.bytes);
/// ```
pub(crate) fn check_files(
    root: &Path,
    files: &[FixtureFile],
) -> Result<(), String> {
    for file in files {
        let absolute: PathBuf = root.join("repo").join(file.path.as_str());
        let bytes: Vec<u8> = match fs::read(absolute.as_path()) {
            Ok(found) => found,
            Err(error) => return Err(format!("read {}: {error}", file.path)),
        };
        if bytes.as_slice() != file.bytes.as_slice() {
            return Err(format!("file {} bytes differ from capture", file.path));
        }
    }
    return Ok(());
}
