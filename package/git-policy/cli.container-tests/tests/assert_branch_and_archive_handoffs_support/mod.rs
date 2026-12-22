//! Shared fixtures and stand-in programs for the branch and archive handoff controls.
//!
//! Every fixture runs in a disposable folder under the package target directory,
//! with isolated HOME and XDG variables and an inert PATH.
//! The stand-in commands record what they were asked and never reach a provider,
//! a machine or a network.

/// Import the branch environment and outcome types.
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
/// Import the production program runner trait a stand-in implements.
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import JSON values for fixture comparisons and records.
use serde_json::Value;
/// Import filesystem helpers.
use std::fs;
/// Import permissions for explicit fixture file modes.
use std::os::unix::fs::PermissionsExt;
/// Import paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import process execution for disposable Git commands.
use std::process::Command;
/// Import the temporary directory guard.
use tempfile::TempDir;

/// The branch environment type production commands accept.
use git_policy_cli_container_tests::remote_branch_commands::BranchEnvironment;

/// Environment variable naming the file an external stand-in mvm appends calls to.
pub const MVM_CALLS_ENV: &str = "ASSERT_HANDOFFS_MVM_CALLS";

/// The verbs an mvm call can name.
const MVM_VERBS: [&str; 6] = ["list", "push", "exec", "create", "destroy", "pull"];

/// Parse the committed branch and archive handoff fixture.
pub fn fixture() -> Value {
    let text: &str = include_str!(
        "../../fixtures/assert-branch-and-archive-handoffs/cases.json"
    );
    return serde_json::from_str(text).expect("branch and archive handoff fixture is JSON");
}

/// Read the lock text the production hooks fixture holds.
pub fn hook_lock_text() -> String {
    let text: &str = include_str!("../../fixtures/remote-machine-hooks/cases.json");
    let document: Value =
        serde_json::from_str(text).expect("remote machine hooks fixture is JSON");
    return document["lockText"]
        .as_str()
        .expect("remote machine hooks fixture names lockText")
        .to_owned();
}

/// Make a disposable scratch folder under this package's target folder.
pub fn scratch_root(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("assert-branch-and-archive-handoffs");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("fixture scratch folder is made under target");
}

/// Write one fixture file with the mode the fixture states.
pub fn write_file(
    path: &Path,
    text: &str,
    mode: u32,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent folder exists");
    }
    fs::write(path, text).expect("fixture file is written");
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
        .expect("fixture file mode is stated");
}

/// Make one fixture folder with owner-only access.
pub fn make_folder(path: &Path) {
    fs::create_dir_all(path).expect("fixture folder is made");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .expect("fixture folder mode is stated");
}

/// Build the isolated child environment fixture Git and stand-in commands receive.
pub fn isolated_environment(
    root: &Path,
    programs: &Path,
    extra: &[(&str, String)],
) -> BranchEnvironment {
    for name in ["home", "runtime", "cache", "config", "data", "state", "tmp"] {
        make_folder(root.join(name).as_path());
    }
    make_folder(programs);
    let mut environment: BranchEnvironment = BranchEnvironment::empty();
    for (name, folder) in [
        ("HOME", "home"),
        ("XDG_RUNTIME_DIR", "runtime"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_STATE_HOME", "state"),
        ("TMPDIR", "tmp"),
        ("TMP", "tmp"),
    ] {
        environment.insert(name, root.join(folder).to_string_lossy().into_owned());
    }
    environment.insert("GIT_AUTHOR_EMAIL", "fixture@example.invalid");
    environment.insert("GIT_AUTHOR_NAME", "Fixture");
    environment.insert("GIT_COMMITTER_EMAIL", "fixture@example.invalid");
    environment.insert("GIT_COMMITTER_NAME", "Fixture");
    environment.insert("GIT_CONFIG_GLOBAL", "/dev/null");
    environment.insert("GIT_CONFIG_NOSYSTEM", "1");
    environment.insert(
        "PATH",
        format!("{}:/usr/bin:/bin", programs.to_string_lossy()),
    );
    environment.insert("MVM_BACKEND", "ovh");
    environment.insert("TZ", "UTC");
    for (name, value) in extra {
        environment.insert(*name, value.clone());
    }
    return environment;
}

/// Remove every inherited variable before applying the fixture map to a child program.
fn apply_environment(
    command: &mut Command,
    environment: &BranchEnvironment,
) {
    command.env_clear();
    for (name, value) in environment.iter() {
        command.env(name, value);
    }
}

/// Run one disposable Git command and assert it succeeded.
pub fn git_run(
    cwd: &Path,
    args: &[&str],
    environment: &BranchEnvironment,
) {
    let mut command: Command = Command::new("git");
    for argument in args {
        command.arg(argument);
    }
    command.current_dir(cwd);
    apply_environment(&mut command, environment);
    let output = command.output().expect("git starts in the fixture");
    assert!(
        output.status.success(),
        "git {args:?} in {} exited {:?}: {}",
        cwd.to_string_lossy(),
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Run one disposable Git command and return its standard output.
pub fn git_stdout(
    cwd: &Path,
    args: &[&str],
    environment: &BranchEnvironment,
) -> String {
    let mut command: Command = Command::new("git");
    for argument in args {
        command.arg(argument);
    }
    command.current_dir(cwd);
    apply_environment(&mut command, environment);
    let output = command.output().expect("git starts in the fixture");
    assert!(
        output.status.success(),
        "git {args:?} in {} exited {:?}: {}",
        cwd.to_string_lossy(),
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}

/// Create a main checkout,
/// a bare origin and the branch `fix/topic`.
pub fn create_branch_repository(
    folder: &Path,
    files: &[(&str, &str)],
    environment: &BranchEnvironment,
) -> (PathBuf, PathBuf) {
    let main_path: PathBuf = folder.join("main");
    let origin_path: PathBuf = folder.join("origin.git");
    let main_text: String = main_path.to_string_lossy().into_owned();
    let origin_text: String = origin_path.to_string_lossy().into_owned();
    git_run(
        folder,
        &["init", "--initial-branch=main", main_text.as_str()],
        environment,
    );
    git_run(
        folder,
        &["init", "--bare", origin_text.as_str()],
        environment,
    );
    for (name, text) in files {
        write_file(main_path.join(name).as_path(), text, 0o600);
    }
    git_run(main_path.as_path(), &["add", "--all"], environment);
    git_run(
        main_path.as_path(),
        &["commit", "--allow-empty", "-m", "base"],
        environment,
    );
    git_run(main_path.as_path(), &["branch", "fix/topic"], environment);
    git_run(
        main_path.as_path(),
        &["remote", "add", "origin", origin_text.as_str()],
        environment,
    );
    return (main_path, origin_path);
}

/// Create a bare remote and an unpushed checkout whose origin URL is rewritten to it.
pub fn create_unpushed_checkout(
    folder: &Path,
    environment: &BranchEnvironment,
) -> (PathBuf, String) {
    let bare: PathBuf = folder.join("bare.git");
    let checkout: PathBuf = folder.join("checkout");
    let bare_text: String = bare.to_string_lossy().into_owned();
    let checkout_text: String = checkout.to_string_lossy().into_owned();
    git_run(
        folder,
        &["init", "--quiet", "--bare", bare_text.as_str()],
        environment,
    );
    git_run(
        folder,
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            checkout_text.as_str(),
        ],
        environment,
    );
    git_run(
        checkout.as_path(),
        &["config", "user.email", "test@example.invalid"],
        environment,
    );
    git_run(
        checkout.as_path(),
        &["config", "user.name", "Test"],
        environment,
    );
    write_file(checkout.join("tracked.txt").as_path(), "one\n", 0o600);
    git_run(checkout.as_path(), &["add", "tracked.txt"], environment);
    git_run(
        checkout.as_path(),
        &["commit", "--quiet", "--message", "initial", "--", "tracked.txt"],
        environment,
    );
    let commit: String = git_stdout(checkout.as_path(), &["rev-parse", "HEAD"], environment)
        .trim()
        .to_owned();
    let url: &str = "https://example.invalid/owner/repo.git";
    git_run(
        checkout.as_path(),
        &["remote", "add", "origin", url],
        environment,
    );
    let key: String = format!("url.file://{bare_text}.insteadOf");
    git_run(
        checkout.as_path(),
        &["config", key.as_str(), url],
        environment,
    );
    return (checkout, commit);
}

/// Write the executable stand-in mvm that records its calls and answers zero.
pub fn write_mvm_stand_in(programs: &Path) {
    let body: &str = r#"#!/usr/bin/env node
const fs = require('node:fs')
const args = process.argv.slice(2)
const verbs = ['list', 'push', 'exec', 'create', 'destroy', 'pull']
const verb = args.find((word) => verbs.includes(word)) ?? ''
fs.appendFileSync(process.env.ASSERT_HANDOFFS_MVM_CALLS, JSON.stringify({ verb, args }) + String.fromCharCode(10))
process.exitCode = 0
"#;
    write_file(programs.join("mvm").as_path(), body, 0o700);
    write_file(
        programs.join("package.json").as_path(),
        "{\"type\":\"commonjs\"}\n",
        0o600,
    );
}

/// Read JSON lines from a fixture record file,
/// treating an absent file as empty.
pub fn read_json_lines(path: &Path) -> Vec<Value> {
    let text: String = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => panic!("fixture record {} is readable: {error}", path.display()),
    };
    let mut values: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        values.push(serde_json::from_str(line).expect("fixture record line is JSON"));
    }
    return values;
}

/// Replace a leading local clock time with a stable placeholder.
pub fn normalize_time_prefix(line: &str) -> String {
    let bytes: &[u8] = line.as_bytes();
    let looks_like_time: bool = bytes.len() >= 9
        && bytes[0].is_ascii_digit()
        && bytes[1].is_ascii_digit()
        && bytes[2] == b':'
        && bytes[3].is_ascii_digit()
        && bytes[4].is_ascii_digit()
        && bytes[5] == b':'
        && bytes[6].is_ascii_digit()
        && bytes[7].is_ascii_digit()
        && bytes[8] == b' ';
    if looks_like_time {
        return format!("<time> {}", &line[9..]);
    }
    return line.to_owned();
}

/// Build one JSON object from named values.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (name, value) in entries {
        map.insert(name.to_owned(), value);
    }
    return Value::Object(map);
}

/// Build one JSON string array from owned words.
pub fn value_of_strings(words: &[String]) -> Value {
    return Value::Array(
        words
            .iter()
            .map(|word| return Value::String(word.clone()))
            .collect(),
    );
}

/// Convert a JSON string array into owned strings.
pub fn strings_of(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected a JSON array");
    return entries
        .iter()
        .map(|entry| return entry.as_str().expect("expected a JSON string").to_owned())
        .collect();
}

/// One command a recording runner was asked to start.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordedCall {
    /// The program word the runner was given.
    pub program: String,
    /// The argument words the runner was given.
    pub args: Vec<String>,
}

/// An in-memory program stand-in for the everyday rented machine call.
pub struct RecordingRunner {
    /// Every call the production code asked this runner to make.
    pub calls: Vec<RecordedCall>,
    /// Recipe steps and names that answer nonzero.
    pub node_failures: Vec<(String, String, i32)>,
    /// The page text a tail command returns.
    pub log_page: String,
}

impl RecordingRunner {
    /// Build a stand-in that answers every command zero and ends log pages as done.
    pub fn new() -> Self {
        return Self {
            calls: Vec::new(),
            node_failures: Vec::new(),
            log_page: String::from("DONE=0\n"),
        };
    }

    /// Make one recipe step of one machine exit with a chosen status.
    pub fn fail_recipe_step(
        &mut self,
        step: &str,
        name: &str,
        status: i32,
    ) {
        self.node_failures
            .push((step.to_owned(), name.to_owned(), status));
    }

    /// Read the step and machine name from a recipe command's arguments.
    fn recipe_step_and_name(args: &[String]) -> (String, String) {
        let step: String = args.get(1).cloned().unwrap_or_default();
        let mut name: String = String::new();
        for (index, word) in args.iter().enumerate() {
            if word == "--name"
                && let Some(value) = args.get(index + 1)
            {
                name = value.clone();
            }
        }
        return (step, name);
    }

    /// The verb word an mvm call carries.
    fn verb_of(args: &[String]) -> String {
        for word in args {
            if MVM_VERBS.contains(&word.as_str()) {
                return word.clone();
            }
        }
        return String::new();
    }

    /// The recipe calls as `[step, name]` pairs.
    pub fn recipe_calls(&self) -> Vec<Value> {
        let mut values: Vec<Value> = Vec::new();
        for call in &self.calls {
            if call.program != "node" {
                continue;
            }
            let (step, name) = Self::recipe_step_and_name(call.args.as_slice());
            values.push(Value::Array(vec![
                Value::String(step),
                Value::String(name),
            ]));
        }
        return values;
    }

    /// The mvm calls in fixture shape `{verb, args}`.
    pub fn mvm_call_values(&self) -> Vec<Value> {
        let mut values: Vec<Value> = Vec::new();
        for call in &self.calls {
            if call.program != "mvm" {
                continue;
            }
            let verb: String = Self::verb_of(call.args.as_slice());
            values.push(object_value(vec![
                ("verb", Value::String(verb)),
                ("args", value_of_strings(call.args.as_slice())),
            ]));
        }
        return values;
    }

    /// The mvm push calls.
    pub fn mvm_pushes(&self) -> Vec<&RecordedCall> {
        let mut pushes: Vec<&RecordedCall> = Vec::new();
        for call in &self.calls {
            if call.program == "mvm" && Self::verb_of(call.args.as_slice()) == "push" {
                pushes.push(call);
            }
        }
        return pushes;
    }

    /// Every call in fixture shape `{program, args}`.
    pub fn call_values(&self) -> Value {
        let values: Vec<Value> = self
            .calls
            .iter()
            .map(|call| {
                return object_value(vec![
                    ("program", Value::String(call.program.clone())),
                    ("args", value_of_strings(call.args.as_slice())),
                ]);
            })
            .collect();
        return Value::Array(values);
    }
}

impl RemoteMachineProgramRunner for RecordingRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        self.calls.push(RecordedCall {
            program: program.to_owned(),
            args: args.to_vec(),
        });
        if program == "node" {
            let (step, name) = Self::recipe_step_and_name(args);
            let mut status: i32 = 0;
            for (failed_step, failed_name, failed_status) in &self.node_failures {
                if failed_step == &step && failed_name == &name {
                    status = *failed_status;
                }
            }
            return CommandOutcome {
                status,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            };
        }
        if program == "mvm"
            && args.iter().any(|word| return word.starts_with("tail --lines="))
        {
            return CommandOutcome {
                status: 0,
                stdout: self.log_page.clone(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            };
        }
        return CommandOutcome {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    }
}

/// The hooks stand-in that records whether preparation or snapshot ran.
pub struct CountingHooks {
    /// How many preparation calls the call made.
    pub prepare_calls: usize,
    /// How many snapshot calls the call made.
    pub snapshot_calls: usize,
}

impl CountingHooks {
    /// Build hooks that succeed when reached and count each call.
    pub fn new() -> Self {
        return Self {
            prepare_calls: 0,
            snapshot_calls: 0,
        };
    }
}

impl git_policy_cli_container_tests::remote_machine_main::RemoteMachineHooks for CountingHooks {
    fn prepare<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        _chosen: &git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts,
        _backend: &git_policy_cli_container_tests::guest_options_backend::GuestBackend,
        _call_token: &str,
        _lock_path: Option<&str>,
        _write: &mut dyn FnMut(&str),
    ) -> Result<(), git_policy_cli_container_tests::remote_machine_error::RemoteMachineFailure> {
        self.prepare_calls += 1;
        return Ok(());
    }

    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        _chosen: &git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts,
        _backend: &git_policy_cli_container_tests::guest_options_backend::GuestBackend,
        _root: &str,
    ) -> Result<(), git_policy_cli_container_tests::remote_machine_error::RemoteMachineFailure> {
        self.snapshot_calls += 1;
        return Ok(());
    }
}
