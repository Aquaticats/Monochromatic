//! What:
//!  One disposable workspace per captured driver case.
//! Why:
//!  Each case runs with its own home,
//!  shared folder,
//!  answers,
//!  call record and fixed `PATH` of inert native stand-ins,
//!  and the workspace can drive either the reusable library entry or the
//!  actual binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await using scratch = await createGateScratchDirectory({ prefix: 'guest-driver-listing-' });
//! ```

#[path = "snapshot_package_tree.rs"]
mod snapshot_package_tree;

/// Import the shared whole-run reporter trait and guest records.
/// What:
///     The recording reporter implements the same three callbacks as the
///     terminal reporter without writing to the shared process streams.
/// Why:
///     Tests in one process must not race on stdout and stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = { stdout: '', stderr: [] };
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the reusable driver entry point.
/// What:
///     `run_driver` is the same function the runnable binary calls after
///     clap collects its raw words.
/// Why:
///     Case replay tests the whole driver body with a disposable package tree
///     without copying the checkout's sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDriver } from 'git-policy-cli-e2e/src/check_guest_shutdown_unmount_driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_shutdown_unmount_driver::run_driver;

/// Import standard filesystem and permission helpers.
/// What:
///     `fs` creates the case folders and files,
///     `PermissionsExt` sets the runtime folder's owner-only mode,
///     and `OpenOptionsExt` states a shared-file mode explicitly.
/// Why:
///     A fixture's files and folders never depend on the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs::{
    OpenOptions,
    create_dir_all,
    read_to_string,
    set_permissions,
    write,
};
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
    symlink,
};

/// Import standard I/O writing for fixture files.
/// What:
///     `Write` writes the case's shared-file contents.
/// Why:
///     The shared folder files are the fixture's own inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, text);
/// ```
use std::io::Write;

/// Import path types.
/// What:
///     `Path` borrows the temporary folder,
///     and `PathBuf` owns every case path.
/// Why:
///     Each case keeps its own paths for normalization and comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the JSON value type for the case input.
/// What:
///     `Value` carries the captured input object and its answers and shared
///     files.
/// Why:
///     The materializer reads every case directly from the committed corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const input = JSON.parse(text);
/// ```
use serde_json::Value;

/// Import the temporary directory builder.
/// What:
///     `TempDir` owns a disposable folder under the build directory and
///     removes it when dropped,
///     and `Builder::tempdir_in` creates it there rather than under `/tmp`.
/// Why:
///     Repository rules keep scratch inside the build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(targetTmp, prefix));
/// ```
use tempfile::TempDir;

/// What:
///  One disposable case's folders,
///  files,
///  arguments and controlled environment.
/// Why:
///  Both the library replay and the binary caller test start from the same
///  materialized case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workspace = { caseDir, binDir, environment, argv };
/// ```
pub struct CaseWorkspace {
    /// What:
    ///  The owned temporary folder removed at the end of the test.
    /// Why:
    ///  Every other path lives below it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const scratch = await mkdtempDisposable(...);
    /// ```
    pub _temporary: TempDir,
    /// What:
    ///  The path normalized as `<case>`.
    /// Why:
    ///  The captured error messages and log paths use that placeholder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const caseDir = join(temp, 'root');
    /// ```
    pub case_dir: PathBuf,
    /// What:
    ///  The path normalized as `<repo>`.
    /// Why:
    ///  The recipe path in the captured calls uses that placeholder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const repoRoot = resolve(import.meta.dirname, '../../..');
    /// ```
    pub repository_root: PathBuf,
    /// What:
    ///  The file the mvm stand-in appends one JSON call record per line to.
    /// Why:
    ///  The test compares the recorded invocation list with the corpus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const callsPath = join(caseDir, 'calls.jsonl');
    /// ```
    pub calls_path: PathBuf,
    /// What:
    ///  The complete child environment handed to the CLI or the library entry.
    /// Why:
    ///  Both entries read `MVM_BACKEND`,
    ///  `CHECK_HOME`,
    ///  `HOME`,
    ///  `PATH` and the
    ///  stand-in files from this one controlled record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const environment: Record<string, string> = { ... };
    /// ```
    pub environment: Vec<(String, String)>,
    /// What:
    ///  The case's complete argument words with `<case>` materialized.
    /// Why:
    ///  The CLI receives the same words a person types.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const argv = input.argv.map((word) => word.replaceAll('<case>', caseDir));
    /// ```
    pub argv: Vec<String>,
    /// What:
    ///  The default log folder argument for the library entry.
    /// Why:
    ///  Every captured case names `--log-dir`,
    ///  and this keeps the fallback inside the disposable folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const defaultLogDir = join(caseDir, 'default-logs');
    /// ```
    pub default_log_dir: String,
    /// What:
    ///  The disposable package-shaped tree the snapshot push copies.
    /// Why:
    ///  The run step copies snapshot entries from this tree instead of the
    ///  checkout's 50 MiB sources.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const packageRoot = join(temp, 'package');
    /// ```
    pub package_root: PathBuf,
}

/// What:
///  Replace every `<case>` placeholder in one input argument word.
/// Why:
///  The captured inputs store a placeholder rather than a temporary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// word.replaceAll('<case>', caseDir);
/// ```
fn materialize_word(
    word: &str,
    case_dir_text: &str,
) -> String {
    return word.replace("<case>", case_dir_text);
}

/// What:
///  Write one shared-folder input file with an explicit mode.
/// Why:
///  The case's shared files are fixture inputs and never inherit the process
///  umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, text, { mode: 0o644 });
/// ```
fn write_shared_file(
    path: &Path,
    text: &str,
) {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o644)
        .open(path)
        .expect("the shared fixture file opens");
    file.write_all(text.as_bytes())
        .expect("the shared fixture file is written");
}

/// What:
///  Materialize one captured input object into a disposable workspace.
/// Why:
///  Every case owns its folders and files,
///  so threaded tests never share a record or store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workspace = materializeCase({ name, input });
/// ```
pub fn workspace_from_input(
    case_name: &str,
    input: &Value,
) -> CaseWorkspace {
    let target_tmp: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    create_dir_all(target_tmp.as_path()).expect("the test target folder is made");
    let temporary: TempDir = tempfile::Builder::new()
        .prefix(format!("check-guest-shutdown-unmount-{case_name}-").as_str())
        .tempdir_in(target_tmp.as_path())
        .expect("the disposable case folder is made");
    let case_dir: PathBuf = temporary.path().join("root");
    let bin_dir: PathBuf = case_dir.join("bin");
    let shared_dir: PathBuf = case_dir.join("shared");
    let started_home: PathBuf = case_dir.join("started-home");
    let started_runtime: PathBuf = case_dir.join("started-runtime");
    let started_tmp: PathBuf = case_dir.join("started-tmp");
    let check_home: PathBuf = case_dir.join("check-home");
    let calls_path: PathBuf = case_dir.join("calls.jsonl");
    let answers_path: PathBuf = case_dir.join("answers.json");
    for folder in [
        &case_dir,
        &bin_dir,
        &shared_dir,
        &started_home,
        &started_runtime,
        &started_tmp,
    ] {
        create_dir_all(folder.as_path()).expect("the case folder is made");
    }
    set_permissions(
        started_runtime.as_path(),
        std::fs::Permissions::from_mode(0o700),
    )
    .expect("the started runtime folder is protected");
    write(calls_path.as_path(), b"").expect("the empty call record is made");
    let answers: Value = input.get("answers").cloned().unwrap_or(Value::Null);
    let answers_text: String = serde_json::to_string(&answers).expect("the answers serialize");
    write(answers_path.as_path(), answers_text.as_bytes()).expect("the answers file is written");
    if let Some(shared_files) = input.get("shared").and_then(Value::as_object) {
        for (file_name, file_text) in shared_files {
            let file_value: &str = file_text
                .as_str()
                .expect("the shared file text is a string");
            let file_path: PathBuf = shared_dir.join(file_name);
            write_shared_file(file_path.as_path(), file_value);
        }
    }
    let helper_binary: PathBuf = PathBuf::from(env!(
        "CARGO_BIN_EXE_check_guest_shutdown_unmount_fixture_stand_in"
    ));
    for program_name in ["mvm", "node", "tar"] {
        let link_path: PathBuf = bin_dir.join(program_name);
        symlink(helper_binary.as_path(), link_path.as_path())
            .expect("the fixed PATH stand-in link is made");
    }
    let package_root: PathBuf = temporary.path().join("package");
    snapshot_package_tree::create_minimal_package_root(package_root.as_path());
    let case_dir_text: String = case_dir.to_string_lossy().into_owned();
    let argv: Vec<String> = input
        .get("argv")
        .and_then(Value::as_array)
        .expect("the case argv is an array")
        .iter()
        .map(|word| return materialize_word(word.as_str().expect("a word"), case_dir_text.as_str()))
        .collect();
    let mut environment: Vec<(String, String)> = Vec::new();
    environment.push((
        String::from("PATH"),
        format!("{}:/usr/bin:/bin", bin_dir.to_string_lossy()),
    ));
    environment.push((
        String::from("HOME"),
        started_home.to_string_lossy().into_owned(),
    ));
    environment.push((
        String::from("TMPDIR"),
        started_tmp.to_string_lossy().into_owned(),
    ));
    environment.push((
        String::from("TMP"),
        started_tmp.to_string_lossy().into_owned(),
    ));
    environment.push((
        String::from("XDG_RUNTIME_DIR"),
        started_runtime.to_string_lossy().into_owned(),
    ));
    environment.push((
        String::from("CAPTURE_CALLS"),
        calls_path.to_string_lossy().into_owned(),
    ));
    environment.push((
        String::from("CAPTURE_ANSWERS"),
        answers_path.to_string_lossy().into_owned(),
    ));
    environment.push((
        String::from("CAPTURE_SHARED"),
        shared_dir.to_string_lossy().into_owned(),
    ));
    if let Some(backend) = input.get("backend").and_then(Value::as_str) {
        environment.push((String::from("MVM_BACKEND"), backend.to_owned()));
    }
    if input
        .get("checkHome")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        environment.push((
            String::from("CHECK_HOME"),
            check_home.to_string_lossy().into_owned(),
        ));
    }
    let repository_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root exists above the package")
        .to_path_buf();
    let default_log_dir: String = case_dir.join("default-logs").to_string_lossy().into_owned();
    return CaseWorkspace {
        _temporary: temporary,
        case_dir,
        repository_root,
        calls_path,
        environment,
        argv,
        default_log_dir,
        package_root,
    };
}

/// What:
///  Materialize one case object from the captured driver corpus.
/// Why:
///  The fixture's `input` object carries everything a workspace needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workspace = workspaceFromInput({ name: testCase.name, input: testCase.input });
/// ```
pub fn workspace_from_case(case: &Value) -> CaseWorkspace {
    let name: &str = case
        .get("name")
        .and_then(Value::as_str)
        .expect("the case has a name");
    let input: &Value = case.get("input").expect("the case has an input");
    return workspace_from_input(name, input);
}

/// What:
///  A reporter that records the whole-run lifecycle lines in memory.
/// Why:
///  Library tests compare the exact kept,
///  no-destroyed-guest and destruction-also-failed lines without touching the
///  process's real streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reporter = { stdout: '', stderr: [] };
/// ```
#[derive(Debug, Default)]
pub struct RecordingReporter {
    /// What:
    ///  Standard output lines,
    ///  each ending in a newline.
    /// Why:
    ///  The kept-guest line goes to standard output in the terminal reporter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let stdout = '';
    /// ```
    pub stdout: String,
    /// What:
    ///  Standard error lines without trailing newlines.
    /// Why:
    ///  The captured `consoleStderr` fixture is these lines joined with newlines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const stderr: string[] = [];
    /// ```
    pub stderr_lines: Vec<String>,
}

impl GuestRunReporter for RecordingReporter {
    /// Record the keep-guest line on standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
    /// ```
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stdout.push_str(
            format!(
                "{label}: --keep-guest kept '{}' to inspect and destroy\n",
                chosen.name
            )
            .as_str(),
        );
    }

    /// Record the no-guest-destroyed line on standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
    /// ```
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stderr_lines.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    /// Record the destruction-also-failed line on standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
    /// ```
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        self.stderr_lines.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}

/// What:
///  Run the reusable driver entry over one materialized workspace.
/// Why:
///  The library replay exercises the same body the binary calls with a
///  disposable package tree instead of the checkout's sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = outcomeOf(() => runDriver({ argv, environment, defaultLogDir, packageRoot, reporter }));
/// ```
pub fn run_library(
    workspace: &CaseWorkspace
) -> (Result<(), GuestScriptRefusal>, RecordingReporter) {
    let mut reporter: RecordingReporter = RecordingReporter::default();
    let result: Result<(), GuestScriptRefusal> = run_driver(
        workspace.argv.as_slice(),
        workspace.environment.as_slice(),
        workspace.default_log_dir.as_str(),
        workspace.package_root.as_path(),
        &mut reporter,
    );
    return (result, reporter);
}

/// What:
///  Read one file back as text,
///  failing with its path when it cannot be read.
/// Why:
///  The comparison reads every log and call record after a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile(path, 'utf8');
/// ```
pub fn read_text_file(path: &Path) -> String {
    return read_to_string(path).expect("the fixture file is readable");
}
