//! Operation and binary runners with documented normalization for the command tests.

/// Import sorted maps for captures.
use std::collections::BTreeMap;
/// Import directory creation,
/// permissions and symlinks.
use std::fs;
use git_policy_cli_container_tests::stand_in_program_that_only_exits::write_a_program_that_only_exits;
/// Import the Write trait for error output appends.
use std::io::Write;
/// Import paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process builder for binary replay.
use std::process::Command;
/// Import the shared harness identity.
use git_policy_cli_mutation::planted_proof_identity::running_planted_harness_id;
/// Import the command input and operation.
use git_policy_cli_mutation::planted_controls_command::{
    CheckPlantedControlsInput,
    check_planted_controls_into,
};
/// Import parsed JSON values and objects.
use serde_json::{
    Map,
    Value,
};
/// Import the disposable directory type.
use tempfile::TempDir;
/// Import the inert recorded command host.
use crate::planted_controls_command_host::TestHost;
/// Import fixture helpers and normalizers.
use crate::planted_controls_command_fixture::{
    materialize,
    normalize_text,
    read_tree_files,
    restore_permissions,
    scratch,
    snapshot_tree,
    string_list,
};

/// One observed command run after documented normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedCase {
    /// Exit status.
    pub status: i64,
    /// Normalized standard output.
    pub stdout: String,
    /// Normalized standard error.
    pub stderr: String,
    /// Normalized tree entries.
    pub tree: Vec<String>,
    /// Normalized file texts.
    pub files: BTreeMap<String, String>,
    /// Normalized Podman calls.
    pub calls: Vec<Vec<String>>,
    /// The exit status,
    /// output and error text together and as the command wrote them,
    /// for the message of a failed assertion.
    /// Normalizing cuts the operating system's own words from an error line,
    /// so these are kept whole.
    pub said: String,
}

/// What:
///     Joins the exit status and both output streams of one run into one text.
///     `i64` is a signed whole number (not `i32` or `u8`),
///     the type the captured status is read as.
///     `&str` is borrowed text (not an owned `String`),
///     because this only reads it.
/// Why:
///     A failed assertion on the status alone never showed what the command said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = (status: number, out: string, err: string) => `status ${status}\n${out}\n${err}`;
/// ```
pub fn said_by_the_command(
    status: i64,
    stdout: &str,
    stderr: &str,
) -> String {
    // `format!` is a template literal: it builds a new owned `String` from the three values.
    return format!("exit status {status}\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}");
}

/// Build the environment map the command reads for one case.
fn case_environment(input: &Value) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("CONTAINER_LIMIT_DISK_WEIGHT"), String::from("off"));
    if let Some(entries) = input["environment"].as_object() {
        for (name, value) in entries.iter() {
            environment.insert(
                name.clone(),
                value.as_str().unwrap_or("").to_string(),
            );
        }
    }
    return environment;
}

/// Snapshot and normalize one case workspace.
fn normalized_workspace(
    root: &Path,
    context: Option<&Path>,
    harness: &str,
) -> (
    Vec<String>,
    BTreeMap<String, String>,
) {
    let raw_tree: Vec<String> = snapshot_tree(root);
    let mut tree: Vec<String> = Vec::new();
    for entry in raw_tree.iter() {
        tree.push(normalize_text(entry.as_str(), root, context, harness));
    }
    let raw_files: BTreeMap<String, String> = read_tree_files(root, raw_tree.as_slice());
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for (relative, content) in raw_files {
        let normalized_key: String =
            normalize_text(relative.as_str(), root, context, harness);
        let normalized_text: String =
            normalize_text(content.as_str(), root, context, harness);
        files.insert(normalized_key, normalized_text);
    }
    return (tree, files);
}

/// Normalize recorded Podman calls for one root and context.
fn normalized_calls(
    calls: &[Vec<String>],
    root: &Path,
    context: Option<&Path>,
    harness: &str,
) -> Vec<Vec<String>> {
    let mut normalized: Vec<Vec<String>> = Vec::new();
    for call in calls.iter() {
        let mut arguments: Vec<String> = Vec::new();
        for argument in call.iter() {
            arguments.push(normalize_text(
                argument.as_str(),
                root,
                context,
                harness,
            ));
        }
        normalized.push(arguments);
    }
    return normalized;
}

/// Run one fixture case through the library operation with the inert host.
pub fn observe_operation(case: &Value) -> ObservedCase {
    let root: TempDir = scratch("operation-");
    let context_base: TempDir = scratch("context-base-");
    let harness: String = running_planted_harness_id();
    let input: &Value = &case["input"];
    let unreadable: Vec<PathBuf> = materialize(root.path(), input, harness.as_str());
    let mut host: TestHost = TestHost::new(
        input["standIn"].clone(),
        context_base.path().to_path_buf(),
    );
    let environment: BTreeMap<String, String> = case_environment(input);
    let argv: Vec<String> = string_list(&input["argv"]);
    let working_directory: String = root.path().to_string_lossy().into_owned();
    let call_input: CheckPlantedControlsInput<'_> = CheckPlantedControlsInput {
        argv: argv.as_slice(),
        environment: &environment,
        working_directory: working_directory.as_str(),
    };
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let outcome = check_planted_controls_into(
        &call_input,
        &mut host,
        &mut stdout,
        &mut stderr,
    );
    let status: i64 = match outcome {
        Ok(code) => i64::from(code),
        Err(error) => {
            let _written: std::io::Result<()> =
                writeln!(stderr, "{}", error.js_string());
            1
        }
    };
    restore_permissions(unreadable.as_slice());
    let context_path: Option<PathBuf> = host.last_context_path().map(PathBuf::from);
    let context_ref: Option<&Path> = context_path.as_deref();
    let stdout_text: String = String::from_utf8_lossy(stdout.as_slice()).into_owned();
    let stderr_text: String = String::from_utf8_lossy(stderr.as_slice()).into_owned();
    let (tree, files) = normalized_workspace(root.path(), context_ref, harness.as_str());
    let calls: Vec<Vec<String>> =
        normalized_calls(host.calls(), root.path(), context_ref, harness.as_str());
    // `as_str()` lends each owned `String` as borrowed text.
    let said: String = said_by_the_command(status, stdout_text.as_str(), stderr_text.as_str());
    return ObservedCase {
        said,
        status,
        stdout: normalize_text(stdout_text.as_str(), root.path(), context_ref, harness.as_str()),
        stderr: normalize_text(stderr_text.as_str(), root.path(), context_ref, harness.as_str()),
        tree,
        files,
        calls,
    };
}

/// Run one fixture case through the real binary with a native failing Podman stand-in.
pub fn observe_binary(case: &Value) -> ObservedCase {
    let root: TempDir = scratch("binary-");
    let auxiliary: TempDir = scratch("binary-aux-");
    let harness: String = running_planted_harness_id();
    let input: &Value = &case["input"];
    let unreadable: Vec<PathBuf> = materialize(root.path(), input, harness.as_str());
    let bin_directory: PathBuf = auxiliary.path().join("bin");
    let home_directory: PathBuf = auxiliary.path().join("home");
    let runtime_directory: PathBuf = auxiliary.path().join("runtime");
    let temp_directory: PathBuf = auxiliary.path().join("tmp");
    fs::create_dir_all(bin_directory.as_path()).expect("binary stand-in directory is made");
    fs::create_dir_all(home_directory.as_path()).expect("binary home is made");
    fs::create_dir_all(runtime_directory.as_path()).expect("binary runtime is made");
    fs::create_dir_all(temp_directory.as_path()).expect("binary temp is made");
    write_a_program_that_only_exits(bin_directory.join("podman").as_path(), 1);
    let bin_text: String = bin_directory.to_string_lossy().into_owned();
    let path_value: String = format!("{bin_text}:/usr/bin:/bin");
    let argv: Vec<String> = string_list(&input["argv"]);
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_planted_controls"));
    command.current_dir(root.path());
    command.args(argv.as_slice());
    command.env("PATH", path_value);
    command.env("HOME", home_directory.as_path());
    command.env("XDG_RUNTIME_DIR", runtime_directory.as_path());
    command.env("TMPDIR", temp_directory.as_path());
    command.env("CONTAINER_LIMIT_DISK_WEIGHT", "off");
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    if let Some(entries) = input["environment"].as_object() {
        for (name, value) in entries.iter() {
            command.env(name, value.as_str().unwrap_or(""));
        }
    }
    let output = command.output().expect("controls command binary starts");
    restore_permissions(unreadable.as_slice());
    let status: i64 = match output.status.code() {
        Some(code) => i64::from(code),
        None => -1,
    };
    let stdout_text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let (tree, files) = normalized_workspace(root.path(), None, harness.as_str());
    // `as_str()` lends each owned `String` as borrowed text.
    let said: String = said_by_the_command(status, stdout_text.as_str(), stderr_text.as_str());
    return ObservedCase {
        said,
        status,
        stdout: normalize_text(stdout_text.as_str(), root.path(), None, harness.as_str()),
        stderr: normalize_text(stderr_text.as_str(), root.path(), None, harness.as_str()),
        tree,
        files,
        calls: Vec::new(),
    };
}

/// Build the fixture JSON value of one observed run.
pub fn observed_value(observed: &ObservedCase) -> Value {
    let mut files_object: Map<String, Value> = Map::new();
    for (path, content) in observed.files.iter() {
        files_object.insert(path.clone(), Value::String(content.clone()));
    }
    let mut tree_values: Vec<Value> = Vec::new();
    for entry in observed.tree.iter() {
        tree_values.push(Value::String(entry.clone()));
    }
    let mut call_values: Vec<Value> = Vec::new();
    for call in observed.calls.iter() {
        let mut arguments: Vec<Value> = Vec::new();
        for argument in call.iter() {
            arguments.push(Value::String(argument.clone()));
        }
        call_values.push(Value::Array(arguments));
    }
    let mut object: Map<String, Value> = Map::new();
    object.insert(
        "status".to_string(),
        Value::Number(serde_json::Number::from(observed.status)),
    );
    object.insert(
        "stdout".to_string(),
        Value::String(observed.stdout.clone()),
    );
    object.insert(
        "stderr".to_string(),
        Value::String(observed.stderr.clone()),
    );
    object.insert("tree".to_string(), Value::Array(tree_values));
    object.insert("files".to_string(), Value::Object(files_object));
    object.insert("calls".to_string(), Value::Array(call_values));
    return Value::Object(object);
}
