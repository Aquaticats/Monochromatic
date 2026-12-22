//! What:
//!  Runs one captured apply-source-move case through its command binary and compares the outcome.
//! Why:
//!  The tests exercise the real command boundary with a native stand-in Git,
//!  an isolated home and runtime directory,
//!  the captured fixture bytes and the committed expected bytes.

/// Import filesystem operations for the tool folder.
use std::fs;
/// Import owner execute permission for the copied `git` stand-in.
use std::os::unix::fs::PermissionsExt;
/// Import owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import process spawning.
use std::process::Command;
/// Import temporary directories for tools and logs.
use tempfile::TempDir;
/// Import JSON values.
use serde_json::Value;
/// Import deserialization for one recorded stand-in call line.
use serde::Deserialize;
/// Import the fixture materialization and loading helpers.
use super::apply_source_move_fixture::{
    load_case,
    materialize_case,
    scratch_parent,
};
/// Import the tree snapshot and root normalization helpers.
use super::apply_source_move_snapshot::{
    normalize_value,
    snapshot_tree,
};

/// What:
///  One recorded stand-in Git call parsed from the fixture log.
///  Its sibling a bare vector would not carry the `args` field name the log writes.
/// Why:
///  The test compares each recorded argument array with the captured expected arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedCall = { readonly args: readonly string[] };
/// ```
#[derive(Debug, Deserialize)]
struct RecordedGitCall {
    /// The argument words the move passed to the stand-in Git program.
    args: Vec<String>,
}

/// What:
///  The compiled binary path for one captured entry name.
///  Its sibling resolving the binary at run time by string would break Cargo's test binary path.
/// Why:
///  Cargo exposes each built command binary to integration tests through its own environment name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function binaryFor(entry) { switch (entry) { ... } }
/// ```
fn binary_for_entry(entry: &str) -> &'static str {
    return match entry {
        "source-folder" => env!("CARGO_BIN_EXE_apply_source_move_source_folder"),
        "every-source-folder" => env!("CARGO_BIN_EXE_apply_source_move_every_source_folder"),
        "source-file" => env!("CARGO_BIN_EXE_apply_source_move_source_file"),
        "every-source-file" => env!("CARGO_BIN_EXE_apply_source_move_every_source_file"),
        other => panic!("unknown captured entry {other}"),
    };
}

/// What:
///  Copy the native stand-in program into a disposable tools directory as `git`.
///  Its sibling invoking it under its own name would not be found by `PATH` as Git.
/// Why:
///  The move starts the plain word `git`,
///  so the stand-in must answer that program name first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFileSync(env.CARGO_BIN_EXE_apply_source_move_git_stand_in, join(tools, 'git'));
/// chmodSync(join(tools, 'git'), 0o755);
/// ```
fn install_stand_in_git(tools: &Path) {
    // What: The destination path named `git` inside the tools folder.
    // Why: Program search by the move finds this name before any real Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(tools, 'git');
    // ```
    let target: PathBuf = tools.join("git");
    fs::copy(
        env!("CARGO_BIN_EXE_apply_source_move_git_stand_in"),
        target.as_path(),
    )
    .expect("stand-in git binary is copied");
    fs::set_permissions(target.as_path(), fs::Permissions::from_mode(0o755))
        .expect("stand-in git mode is set");
}

/// What:
///  Read the JSON lines file the stand-in Git wrote.
///  Its sibling returning an error on an absent log would fail cases with no Git call.
/// Why:
///  Every case compares the exact Git call arrays,
///  and a rejected parser case makes no Git call at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = existsSync(log) ? readFileSync(log, 'utf8').split('\n').filter(Boolean).map(JSON.parse).map((entry) => entry.args) : [];
/// ```
fn read_git_calls(log_path: &Path) -> Vec<Vec<String>> {
    if !log_path.exists() {
        return Vec::new();
    }
    // What: The log file's whole text.
    // Why: Each non-empty line is one recorded call object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(logPath, 'utf8');
    // ```
    let text: String = fs::read_to_string(log_path).expect("stand-in git log is readable");
    // What: Every argument array the stand-in recorded in order.
    // Why: The test compares this list with the captured expected calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls: string[][] = [];
    // ```
    let mut calls: Vec<Vec<String>> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        // What: One recorded call parsed from its JSON line.
        // Why: Its `args` array is the command boundary the move crossed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const call = JSON.parse(line);
        // ```
        let call: RecordedGitCall =
            serde_json::from_str(line).expect("stand-in git log line is valid JSON");
        calls.push(call.args);
    }
    return calls;
}

/// What:
///  Resolve the case arguments with the disposable root substituted.
///  Its sibling passing the literal placeholder would make the command read no fixture.
/// Why:
///  The committed corpus spells the changing root as `<root>` in every path argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// case.args.map((arg) => arg.replaceAll('<root>', root));
/// ```
fn resolved_arguments(
    case: &Value,
    root: &str,
    strip_every_file: bool,
) -> Vec<String> {
    // What: The stored argument strings.
    // Why: Each argument may carry the disposable root placeholder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stored = case.args;
    // ```
    let stored: &Vec<Value> = case
        .get("args")
        .and_then(Value::as_array)
        .expect("case carries argument array");
    // What: The resolved argument array the binary receives.
    // Why: The test binary must read the disposable fixture root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved: string[] = [];
    // ```
    let mut resolved: Vec<String> = Vec::new();
    for item in stored {
        // What: One stored argument string.
        // Why: Its placeholder is replaced with the materialized root path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const arg = item;
        // ```
        let arg: &str = item.as_str().expect("case argument is text");
        if strip_every_file && arg == "--every-file" {
            continue;
        }
        resolved.push(arg.replace("<root>", root));
    }
    return resolved;
}

/// What:
///  Run one captured case through its binary and compare every normalized outcome field.
///  Its sibling comparing only output text would miss changed files and Git calls.
/// Why:
///  The Rust command adapter must preserve the captured status,
///  streams,
///  Git call arrays and complete fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = spawnSync(binary, args, { env });
/// expect(normalized({ status: result.status, stdout, stderr, gitCalls, tree })).toEqual(case.expected);
/// ```
fn run_case(
    case_name: &str,
    strip_every_file: bool,
) {
    // What: The committed case JSON record.
    // Why: It supplies the base, arguments, environment, overlay and expected outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testCase = JSON.parse(readFileSync(join(fixtures, 'cases', caseName + '.json'), 'utf8'));
    // ```
    let case: Value = load_case(case_name);
    // What: The disposable copy of this case's fixture base and overlay.
    // Why: The command writes only inside this throwaway folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = materializeCase(testCase);
    // ```
    let fixture: TempDir = materialize_case(&case);
    // What: The disposable root path as text.
    // Why: Arguments and normalized outcomes use this exact root spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixture.path;
    // ```
    let root: String = fixture.path().to_string_lossy().into_owned();
    // What: The disposable folder holding tools, logs and sterile environment folders.
    // Why: These files stay outside the fixture tree snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tools = mkdtemp(join(target, 'apply-source-move-tools-'));
    // ```
    let tools: TempDir = tempfile::Builder::new()
        .prefix("apply-source-move-tools-")
        .tempdir_in(scratch_parent())
        .expect("disposable tools directory is created");
    install_stand_in_git(tools.path());
    // What: The sterile home folder for the command child.
    // Why: A run must not read or write the real user's home state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(tools, 'home');
    // ```
    let home: PathBuf = tools.path().join("home");
    fs::create_dir_all(home.as_path()).expect("sterile home directory is created");
    // What: The sterile runtime folder for the command child.
    // Why: A run must not touch the real session runtime directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = join(tools, 'runtime');
    // ```
    let runtime: PathBuf = tools.path().join("runtime");
    fs::create_dir_all(runtime.as_path()).expect("sterile runtime directory is created");
    fs::set_permissions(runtime.as_path(), fs::Permissions::from_mode(0o700))
        .expect("sterile runtime mode is set");
    // What: The file the stand-in Git appends its recorded calls to.
    // Why: Its path stays outside the snapshot and is read after the command exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitLog = join(tools, 'git.jsonl');
    // ```
    let git_log: PathBuf = tools.path().join("git.jsonl");
    // What: The binary path for this case's entry.
    // Why: Each captured case names one of the four command entry points.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binary = binaryForEntry(testCase.entry);
    // ```
    let entry: &str = case
        .get("entry")
        .and_then(Value::as_str)
        .expect("case names its entry");
    let binary: &'static str = binary_for_entry(entry);
    // What: The command builder with the binary name and resolved arguments.
    // Why: The adapter runs as a real process boundary with no shell string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(binary, resolvedArguments(testCase, root, stripEveryFile));
    // ```
    let arguments: Vec<String> = resolved_arguments(&case, root.as_str(), strip_every_file);
    let mut command: Command = Command::new(binary);
    command.args(arguments.as_slice());
    command.current_dir(fixture.path());
    // What: The isolated environment the command child receives.
    // Why: The stand-in Git is first on PATH while HOME,
    // runtime and bus are isolated from the user's session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { ...process.env, PATH: `${tools}:${process.env.PATH}`, HOME: home, XDG_RUNTIME_DIR: runtime, FIXTURE_GIT_LOG: gitLog };
    // ```
    let inherited_path: std::ffi::OsString = std::env::var_os("PATH").unwrap_or_default();
    let mut path_parts: Vec<PathBuf> = vec![tools.path().to_path_buf()];
    path_parts.extend(std::env::split_paths(inherited_path.as_os_str()));
    let child_path = std::env::join_paths(path_parts).expect("child search path joins");
    command.env("PATH", child_path);
    command.env("HOME", home.as_path());
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    command.env("FIXTURE_GIT_LOG", git_log.as_path());
    command.env_remove("FIXTURE_GIT_STATUS");
    command.env_remove("FIXTURE_GIT_TREE_STATUS");
    command.env_remove("FIXTURE_GIT_LS_TREE");
    command.env_remove("FIXTURE_GIT_REFUSE_INDEX");
    if let Some(environment) = case.get("environment").and_then(Value::as_object) {
        for (key, value) in environment {
            // What: One environment addition the case names.
            // Why: It selects the stand-in's dirty status or refused index answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // command.env(key, value);
            // ```
            let text: &str = value.as_str().expect("case environment value is text");
            command.env(key, text);
        }
    }
    // What: The finished command output.
    // Why: Its status and streams are compared with the captured command outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = spawnSync(binary, args, { env, encoding: 'utf8' });
    // ```
    let output = command.output().expect("apply-source-move command starts");
    // What: The recorded Git call arrays read after the command ended.
    // Why: The expected outcome holds every Git command array the move passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitCalls = readGitCalls(gitLog);
    // ```
    let git_calls: Vec<Vec<String>> = read_git_calls(git_log.as_path());
    // What: The fixture's complete tree snapshot after the command.
    // Why: A move's file writes, removals and links are part of its outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = snapshotTree(root);
    // ```
    let tree: Value = snapshot_tree(fixture.path());
    // What: The unnormalized outcome object.
    // Why: All five fields are built before replacing the disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = { status: result.status, stdout: result.stdout, stderr: result.stderr, gitCalls, tree };
    // ```
    let mut actual = serde_json::Map::new();
    actual.insert(
        "status".to_string(),
        Value::from(output.status.code().unwrap_or(-1)),
    );
    actual.insert(
        "stdout".to_string(),
        Value::String(String::from_utf8_lossy(output.stdout.as_slice()).into_owned()),
    );
    actual.insert(
        "stderr".to_string(),
        Value::String(String::from_utf8_lossy(output.stderr.as_slice()).into_owned()),
    );
    actual.insert(
        "gitCalls".to_string(),
        serde_json::to_value(&git_calls).expect("git calls serialize"),
    );
    actual.insert("tree".to_string(), tree);
    // What: The normalized actual outcome.
    // Why: The disposable root is the only normalized field the corpus records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actualNormalized = normalizeValue(actual, root);
    // ```
    let actual_normalized: Value =
        normalize_value(&Value::Object(actual), root.as_str());
    // What: The captured expected outcome.
    // Why: Every field must equal this durable oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = testCase.expected;
    // ```
    let expected: &Value = case
        .get("expected")
        .expect("case carries its expected outcome");
    for field in ["status", "stdout", "stderr", "gitCalls", "tree"] {
        assert_eq!(
            actual_normalized.get(field),
            expected.get(field),
            "case {case_name} field {field} differs"
        );
    }
}

/// What:
///  Replay one captured apply-source-move case with its stored arguments.
///  Its sibling a test calling the adapter directly would skip the real binary boundary.
/// Why:
///  These tests prove all four command binaries preserve the captured behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCase(caseName);
/// ```
pub fn replay_case(case_name: &str) {
    run_case(case_name, false);
}

/// What:
///  Replay the every-source-file case after removing its explicit `--every-file` flag.
///  Its sibling replaying the stored arguments alone would skip the BUILD task's implicit form.
/// Why:
///  The every-source-file binary must run the every-file move even when only the binary selects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCase(caseName, { stripEveryFile: true });
/// ```
pub fn replay_every_source_file_without_flag(case_name: &str) {
    run_case(case_name, true);
}
