//! What:
//!  Captured fixture records,
//!  option parsing and disposable repository layouts.
//! Why:
//!  Workload controls read one committed corpus and build the concrete repository record it describes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture readers and scenario repository layout
//! ```
/// What:
/// `HookEvent` is the enum of hook events a captured `hookEvents` word converts to;
/// its sibling `RepositoryHookMode` picks the mode rather than one event.
/// Why:
/// the option parser converts each captured hook event word through it.
use crate::commit_helper_hook_program::HookEvent;
/// What:
/// `CommitShapeTrace` is the parsed commit shape trace document a replay workload reads.
/// Why:
/// the tracked trace reader returns this typed trace.
use crate::commit_shape_trace::CommitShapeTrace;
/// What:
/// `parse_commit_shape_trace` validates and parses the tracked trace text;
/// its sibling a raw JSON read would skip the validation.
/// Why:
/// the fixture loader parses the committed trace into the typed document.
use crate::commit_shape_trace_reader::parse_commit_shape_trace;
/// What:
/// `AttemptMode` names how an attempt selected its content,
/// `CapturedBytes` reads the Node Buffer wire shape,
/// `ContentState` is the recorded state of one file and `ProcessOutcome` is the exit code,
/// streams and duration of one command;
/// their sibling bare strings or vectors would lose these typed shapes.
/// Why:
/// the fixture records and compares attempts,
/// file states and command outcomes through these types.
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    CapturedBytes,
    ContentState,
    ProcessOutcome,
};
/// What:
/// `RepositoryHookMode`,
/// `RepositoryHooks`,
/// `RepositoryOptions`,
/// `RepositoryWorktree`,
/// `ScenarioRepository`,
/// `ScenarioService` and `SeedFile`
/// are the live repository option record and its hook mode,
/// hook words,
/// worktree words,
/// ready repository,
/// service runtime folder and seed files;
/// their sibling the captured raw JSON stays untyped.
/// Why:
/// the fixture parser builds the live repository record and its option types from the captured options JSON.
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
    SeedFile,
};
/// What:
/// `base_environment` builds the captured base environment map,
/// and `path_text` renders a path the way the captured records spell it.
/// Why:
/// the fixture fills the expected environment and normalized paths through these helpers.
use crate::concurrent_worker_test_support::{
    base_environment,
    path_text,
};
/// What:
/// `Deserialize` and `Serialize` are the derive traits that read a value from and write it to a serialized form;
/// their sibling a hand parser would repeat every field name.
/// Why:
/// the captured fixture records both deserialize from the corpus and serialize for comparison.
use serde::{
    Deserialize,
    Serialize,
};
/// What:
/// `BTreeMap` is the sorted map type used here for the fixture environment and state maps;
/// its sibling `HashMap` would not keep a fixed order.
/// Why:
/// the fixture records hold ordered environment maps.
use std::collections::BTreeMap;
/// What:
/// `std::fs` gives plain functions to create fixture folders and read the tracked trace file;
/// its sibling `std::fs::File` would need manual buffering and closing.
/// Why:
/// the fixture loader creates its disposable folders and reads the committed trace text.
use std::fs;
/// What:
/// `Path` is a borrowed filesystem path and `PathBuf` an owned growable one;
/// their sibling `String` would lose platform separator handling.
/// Why:
/// the fixture joins and reads paths under its disposable root.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `Duration` is a span of time used here for the wait limit constant;
/// its sibling a bare millisecond integer would lose the unit.
/// Why:
/// the test wait limit constant is written as a duration.
use std::time::Duration;
/// What:
/// `STANDIN_HEAD` is the fixed commit id the process stand-in answers for `rev-parse HEAD`.
/// Why:
/// the controls expect this exact commit id without a real commit existing.
pub(crate) const STANDIN_HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// What:
///  Upper bound for one test's wait on spawned trace work or gate arrival.
/// Why:
///  A stuck concurrency control fails with a named timeout instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_WAIT_LIMIT_MS = 5000;
/// ```
pub(crate) const TEST_WAIT_LIMIT: Duration = Duration::from_secs(5);

/// What:
///  One normalized wrapper or real-Git invocation from the captured corpus.
/// Why:
///  The stand-in records the exact arguments,
///  directory and complete environment without a script program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { args: string[]; cwd: string; env: Record<string, string> };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct FixtureInvocation {
    /// Argument vector.
    pub args: Vec<String>,
    /// Working directory.
    pub cwd: String,
    /// Complete child environment.
    pub env: BTreeMap<String, String>,
}

/// What:
///  A path with its ledger content state in the captured corpus.
/// Why:
///  The fixtures record content digests rather than full byte arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; content: ContentState }
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct FixturePathState {
    /// Repository-relative path.
    pub path: String,
    /// Ledger content state digest or absence.
    pub content: ContentState,
}

/// What:
///  A captured attempt record projected to content states and normalized timing.
/// Why:
///  It matches the normalized fixture row while keeping every captured path name and outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureAttempt = { label; token; mode; selectedPaths; captured; startedAt; headBefore; expectedBranch; outcome; killed; requiresRemote };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FixtureAttempt {
    /// Attempt label.
    pub label: String,
    /// Attempt message token.
    pub token: String,
    /// Selection mode.
    pub mode: AttemptMode,
    /// Paths the attempt selected.
    pub selected_paths: Vec<String>,
    /// Captured paths with content states.
    pub captured: Vec<FixturePathState>,
    /// Normalized start time,
    /// always zero.
    pub started_at: f64,
    /// Head object name read before launch.
    pub head_before: String,
    /// Expected branch name.
    pub expected_branch: String,
    /// Normalized settled process outcome.
    pub outcome: ProcessOutcome,
    /// Whether the attempt was deliberately killed.
    pub killed: bool,
    /// Whether auto-push applies.
    pub requires_remote: bool,
}

/// What:
///  A captured auxiliary command projected with normalized duration.
/// Why:
///  It matches the captured ledger auxiliary rows for wrapper commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureAuxiliary = { label; outcome; mustSucceed; wrapper };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FixtureAuxiliary {
    /// Command label.
    pub label: String,
    /// Normalized settled process outcome.
    pub outcome: ProcessOutcome,
    /// Whether the accepted design requires success.
    pub must_succeed: bool,
    /// Whether the command is a wrapper invocation.
    pub wrapper: bool,
}

/// What:
///  The normalized ledger shape stored in the committed workload fixtures.
/// Why:
///  Workload controls compare writes,
///  staging,
///  attempts and auxiliaries in one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureLedger = { worktree: Array<[string, ContentState]>; staged: string[]; attempts: FixtureAttempt[]; auxiliaries: FixtureAuxiliary[] };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct FixtureLedger {
    /// Sorted worktree path states.
    pub worktree: Vec<FixturePathState>,
    /// Sorted deliberately staged paths.
    pub staged: Vec<String>,
    /// Attempt records.
    pub attempts: Vec<FixtureAttempt>,
    /// Auxiliary records.
    pub auxiliaries: Vec<FixtureAuxiliary>,
}

/// What:
///  A final worktree file normalized to path,
///  length and content state.
/// Why:
///  The fixture records exact final path digests without embedding large byte arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; byteLength: number; content: ContentState }
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FixtureFile {
    /// Repository-relative path.
    pub path: String,
    /// Exact file byte length.
    pub byte_length: usize,
    /// Ledger content state for the bytes.
    pub content: ContentState,
}

/// What:
///  One case's isolated fixture repository layout.
/// Why:
///  Tests write seed files,
///  mutate layout for rejection cases and run the public workload entry over this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { repository, worktree, root }
/// ```
pub(crate) struct FixtureLayout {
    /// Complete live scenario repository record.
    pub repository: ScenarioRepository,
    /// Worktree directory under the case root.
    pub worktree: PathBuf,
}

/// What:
///  Read a committed workload fixture document.
/// Why:
///  Tests fail immediately with a JSON error when the fixture is malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(path, 'utf8'))
/// ```
pub(crate) fn parse_fixture(text: &str) -> serde_json::Value {
    return serde_json::from_str(text).expect("the workload fixture is JSON");
}

/// What:
///  Read the tracked commit-shape trace used by trace scenario controls.
/// Why:
///  The trace is cited from the wrapper package instead of copied into this fixture folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertCommitShapeTrace(JSON.parse(await readFile('commit-shape-trace.json', 'utf8')))
/// ```
pub(crate) fn tracked_trace() -> CommitShapeTrace {
    // What: Build the path to the wrapper package's committed trace.
    // Why: The cli.e2e crate sits beside the wrapper package under git-policy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(repoRoot, 'package/git-policy/cli/e2e/commit-shape-trace.json');
    // ```
    let path: PathBuf =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../cli/e2e/commit-shape-trace.json");
    // What: Read the trace text from disk.
    // Why: The reader validates the committed document before controls replay it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readFile(path, 'utf8');
    // ```
    let text: String = fs::read_to_string(path.as_path()).expect("the tracked trace is readable");
    // What: Validate and return the parsed trace.
    // Why: Replay controls need the typed document the scenario lifecycle passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return assertCommitShapeTrace(JSON.parse(text));
    // ```
    return parse_commit_shape_trace(text.as_str()).expect("the tracked trace is valid");
}

/// What:
///  Parse captured repository options from a fixture JSON value.
/// Why:
///  Workload controls use the captured options without trusting the implementation under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options: RepositoryOptions = row.options;
/// ```
pub(crate) fn parse_repository_options(value: &serde_json::Value) -> RepositoryOptions {
    // What: Read the worktree word and map it to its typed enum.
    // Why: The fixture stores the TypeScript option word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = value.worktree;
    // ```
    let worktree_word: &str = value["worktree"].as_str().expect("worktree is text");
    let worktree: RepositoryWorktree =
        RepositoryWorktree::from_word(worktree_word).expect("the worktree word is known");
    // What: Read the hook source word and map it to its typed enum.
    // Why: The fixture stores the TypeScript hook word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hooks = value.hooks;
    // ```
    let hooks_word: &str = value["hooks"].as_str().expect("hooks is text");
    let hooks: RepositoryHooks =
        RepositoryHooks::from_word(hooks_word).expect("the hooks word is known");
    // What: Convert each hook event word into the closed typed event set.
    // Why: Options carry typed hook events rather than free strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hookEvents = value.hookEvents;
    // ```
    let mut hook_events: Vec<HookEvent> = Vec::new();
    for event in value["hookEvents"]
        .as_array()
        .expect("hook events are a list")
    {
        let word: &str = event.as_str().expect("a hook event is text");
        hook_events.push(HookEvent::from_word(word).expect("the hook event word is known"));
    }
    // What: Read the optional hook mode word.
    // Why: Only lint-staged is defined and the fixture may omit the field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hookMode = value.hookMode;
    // ```
    let hook_mode: Option<RepositoryHookMode> = match value.get("hookMode") {
        Some(mode_value) if !mode_value.is_null() => Some(RepositoryHookMode::LintStaged),
        _ => None,
    };
    // What: Read the signing flag.
    // Why: Captured options always carry a boolean signing value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signing = value.signing;
    // ```
    let signing: bool = value["signing"].as_bool().expect("signing is a boolean");
    // What: Read optional editor trailer and after-commit record flags.
    // Why: Absent optional fields must stay absent rather than becoming false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const editorTrailer = value.editorTrailer ?? undefined;
    // ```
    let editor_trailer: Option<bool> = value
        .get("editorTrailer")
        .and_then(serde_json::Value::as_bool);
    let after_commit_records: Option<bool> = value
        .get("afterCommitRecords")
        .and_then(serde_json::Value::as_bool);
    // What: Decode each seed file path and Buffer wire bytes.
    // Why: Exact seed bytes are part of the repository setup oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = value.seedFiles.map(file => ({ path: file.path, bytes: Buffer.from(file.bytes.data) }));
    // ```
    let mut seed_files: Vec<SeedFile> = Vec::new();
    for file in value["seedFiles"].as_array().expect("seedFiles is a list") {
        let path: String = file["path"].as_str().expect("seed path is text").to_owned();
        let bytes: CapturedBytes = serde_json::from_value(file["bytes"].clone())
            .expect("seed bytes use the Buffer wire shape");
        seed_files.push(SeedFile {
            path,
            bytes: bytes.0,
        });
    }
    // What: Assemble the complete repository options record.
    // Why: Callers need every field the setup and workload read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { worktree, hooks, hookEvents, hookMode, signing, editorTrailer, afterCommitRecords, seedFiles };
    // ```
    return RepositoryOptions {
        worktree,
        hooks,
        hook_events,
        hook_mode,
        signing,
        editor_trailer,
        after_commit_records,
        seed_files,
    };
}

/// What:
///  Write seed files into a fixture worktree.
/// Why:
///  Repository setup has already committed them before workload commands run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of options.seedFiles) await writeFile(join(worktree, file.path), file.bytes);
/// ```
pub(crate) fn write_seed_files(
    worktree: &Path,
    seed_files: &[SeedFile],
) -> Result<(), String> {
    // What: Visit every captured seed file.
    // Why: Each file's exact bytes must be present before the workload reads them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const file of seedFiles) { ... }
    // ```
    for file in seed_files {
        // What: Join the repository-relative path to the fixture worktree.
        // Why: Seed files live below the disposable worktree root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const absolute = join(worktree, file.path);
        // ```
        let absolute: PathBuf = worktree.join(file.path.as_str());
        // What: Ensure the parent directory exists.
        // Why: Some seed paths may live in nested folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await mkdir(dirname(absolute), { recursive: true });
        // ```
        if let Some(parent) = absolute.parent() {
            fs::create_dir_all(parent).map_err(|error| return error.to_string())?;
        }
        // What: Write the exact seed bytes.
        // Why: Workload capture and content synthesis read these bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(absolute, file.bytes);
        // ```
        fs::write(absolute.as_path(), file.bytes.as_slice())
            .map_err(|error| return error.to_string())?;
    }
    return Ok(());
}

/// What:
///  Build the isolated base environment captured for fixture invocations.
/// Why:
///  Normalized invocation environments must match the captured rows byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { HOME, XDG_CONFIG_HOME, XDG_RUNTIME_DIR, GIT_CONFIG_NOSYSTEM: '1', LANG: 'C', LC_ALL: 'C', E2E_MARKER_DIR, E2E_LOG_DIR, CAPTURE_LOG, CAPTURE_STATE }
/// ```
pub(crate) fn fixture_base_environment(
    root: &Path,
    extra: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    // What: Start from the existing worker fixture environment.
    // Why: It supplies HOME,
    //  XDG_CONFIG_HOME,
    //  Git config isolation,
    //  locale and marker/log directories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = baseEnvironment(root);
    // ```
    let mut environment: BTreeMap<String, String> = base_environment(root);
    // What: Add the runtime, capture log and capture state variables.
    // Why: The captured invocations include these exact isolated variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // environment.XDG_RUNTIME_DIR = join(root, 'runtime');
    // environment.CAPTURE_LOG = join(root, 'invocations.jsonl');
    // environment.CAPTURE_STATE = join(root, 'state');
    // ```
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        path_text(&root.join("runtime")),
    );
    environment.insert(
        String::from("CAPTURE_LOG"),
        path_text(&root.join("invocations.jsonl")),
    );
    environment.insert(
        String::from("CAPTURE_STATE"),
        path_text(&root.join("state")),
    );
    // What: Copy every extra variable supplied by a rejection capture.
    // Why: Captured rejection cases carry switches such as a failed real-Git command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Object.assign(environment, extra);
    // ```
    for (name, value) in extra {
        environment.insert(name.clone(), value.clone());
    }
    return environment;
}

/// What:
///  Create one isolated fixture layout with repository options and seed files.
/// Why:
///  Workload controls exercise the public entry on a concrete temporary repository record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { repository, worktree }
/// ```
pub(crate) fn create_fixture_layout(
    root: &Path,
    options: &RepositoryOptions,
    extra_env: &BTreeMap<String, String>,
) -> Result<FixtureLayout, String> {
    // What: Compute the worktree and stand-in binary paths.
    // Why: The repository record and captured environments name these exact locations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = join(root, 'repo');
    // const bin = join(root, 'bin');
    // ```
    let worktree: PathBuf = root.join("repo");
    let bin: PathBuf = root.join("bin");
    // What: Create every directory the captured layout names.
    // Why: Worktree writes,
    //  marker paths and environment directories must exist or be creatable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(worktree, { recursive: true });
    // ```
    let directories: [PathBuf; 7] = [
        worktree.clone(),
        bin.clone(),
        root.join("emptybin"),
        root.join("state"),
        root.join("home").join(".config"),
        root.join("markers"),
        root.join("logs"),
    ];
    for directory in directories {
        fs::create_dir_all(directory.as_path()).map_err(|error| return error.to_string())?;
    }
    // What: Write the captured seed files into the worktree.
    // Why: Workload reads and edits begin from these exact seeded bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const file of options.seedFiles) await writeFile(join(worktree, file.path), file.bytes);
    // ```
    write_seed_files(worktree.as_path(), options.seed_files.as_slice())?;
    // What: Build the base environment with extra case variables.
    // Why: Wrapper and real-Git environments differ only in PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = { HOME: root/home, ...extra };
    // ```
    let base: BTreeMap<String, String> = fixture_base_environment(root, extra_env);
    // What: Build the wrapper environment whose PATH names the stand-in directory.
    // Why: The captured wrapper invocation environment holds this exact PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperEnv = { ...base, PATH: bin };
    // ```
    let mut wrapper_env: BTreeMap<String, String> = base.clone();
    wrapper_env.insert(String::from("PATH"), path_text(bin.as_path()));
    // What: Build the real-Git environment with the captured system path tail.
    // Why: Real-Git invocations carry this different PATH in the corpus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realEnv = { ...base, PATH: `${bin}:/usr/local/bin:/usr/bin:/bin` };
    // ```
    let mut real_env: BTreeMap<String, String> = base;
    real_env.insert(
        String::from("PATH"),
        format!("{}:/usr/local/bin:/usr/bin:/bin", path_text(bin.as_path())),
    );
    // What: Assemble the complete live scenario repository record.
    // Why: The public workload entry takes this concrete record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, worktree, commonDir: join(worktree, '.git'), ... };
    // ```
    let repository = ScenarioRepository {
        root: root.to_path_buf(),
        worktree: worktree.clone(),
        common_dir: worktree.join(".git"),
        git_dir: worktree.join(".git"),
        remote: root.join("remote.git"),
        branch: String::from("main"),
        real_git: bin.join("git"),
        marker_dir: root.join("markers"),
        log_dir: root.join("logs"),
        editor_program: root.join("tools").join("editor"),
        scripted_editor_program: root.join("tools").join("scripted-editor"),
        service: ScenarioService {
            runtime: root.join("runtime"),
        },
        wrapper_env,
        real_env,
        options: options.clone(),
    };
    return Ok(FixtureLayout {
        repository,
        worktree,
    });
}
