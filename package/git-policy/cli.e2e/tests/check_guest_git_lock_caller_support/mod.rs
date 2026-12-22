//! What:
//!  Disposable caller cases,
//!  direct binary launch,
//!  stand-in answer builders and expected recipe calls for the managed-Git-lock
//!  CLI caller behavior test.
//! Why:
//!  The behavior test runs the real executable with an isolated environment and
//!  compares complete recipe calls without Node or shell programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = spawnSync(driver, args, { cwd: caseDir, env });
//! ```

/// What:
///  The shared recipe path helper used to build expected `node` arguments.
///  `guest_recipe_path` returns the resolved path of the ZFS guest recipe
///  (sibling a relative path would depend on the process directory).
/// Why:
///  Recipe calls are compared by their complete argument words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', '..', '..', 'zfs', 'request-to-openzfs-kernel-device', 'e2e', 'run-fixture.ts');
/// ```
use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;

/// What:
///  The JSON map and value types for scripted answers and expected calls.
///  `Map` builds answer objects and `Value` compares calls (sibling serde
///  structs would need one type per stand-in answer).
/// Why:
///  Stand-in answers and expected calls are JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8'));
/// ```
use serde_json::{
    Map,
    Value,
};

/// What:
///  The filesystem helpers that build case folders and read recorded calls.
///  These borrow paths (sibling owned `String` paths would lose platform
///  handling).
/// Why:
///  Each case lives in its own temporary tree under the crate's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  The borrowed and owned path types for disposable cases.
///  `Path` reads paths and `PathBuf` owns joined case paths (sibling `String`
///  would lose path handling).
/// Why:
///  Every case builds its own log path and provider folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The child process builder and output record.
///  `Command` starts the driver with an explicit environment (sibling
///  `process::exit` would end the test process) and `Output` holds its status
///  and streams.
/// Why:
///  Every assertion reads the real executable's exit code and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = spawnSync(driver, args, { env });
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
///  The temporary directory helper for disposable caller cases.
///  `TempDir` removes each case tree when the test ends (sibling a fixed
///  folder would leave fixtures behind).
/// Why:
///  The caller tests never touch real user state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtempSync(join(target, 'guest-managed-lock-caller-'));
/// ```
use tempfile::TempDir;

/// Run the driver binary with a cleared environment and disposable case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(driver, args, { cwd: caseDir, env: { PATH, HOME, ...extra } });
/// ```
fn run_driver_binary(
    case_dir: &Path,
    fixed_bin: &Path,
    arguments: &[&str],
    extra_variables: &[(&str, &str)],
) -> Output {
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_git_lock"));
    command.args(arguments);
    command.current_dir(case_dir);
    command.env_clear();
    command.env("PATH", fixed_bin);
    command.env("HOME", case_dir.join("home"));
    command.env("XDG_RUNTIME_DIR", case_dir.join("runtime"));
    command.env("TMPDIR", case_dir.join("tmp"));
    command.env("LANG", "C");
    command.env("LC_ALL", "C");
    command.env("GUEST_LOCK_STANDIN_DIR", case_dir);
    for (name, value) in extra_variables {
        command.env(name, value);
    }
    return command.output().expect("the driver binary starts");
}

/// One disposable caller case.
pub struct CallerCase {
    /// The temporary root that removes every folder at the end.
    _scratch: TempDir,
    /// The case folder for this invocation.
    pub case_dir: PathBuf,
    /// The fixed executable folder with the inert stand-in links.
    fixed_bin: PathBuf,
    /// The repository worktree root used for path normalization.
    pub real_root: PathBuf,
}

impl CallerCase {
    /// Build a fresh case layout with optional stand-in answers.
    pub fn new(
        standins: Option<Value>,
        provider_records: Option<Value>,
    ) -> CallerCase {
        let target_root: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(target_root.as_path()).expect("target folder exists");
        let scratch: TempDir =
            tempfile::tempdir_in(target_root.as_path()).expect("scratch folder is created");
        let root: PathBuf = scratch.path().to_path_buf();
        crate::check_guest_git_lock_test_support::write_case_layout(
            root.as_path(),
            standins.as_ref(),
            provider_records.as_ref(),
            root.as_path(),
        );
        let fixed_bin: PathBuf = crate::check_guest_git_lock_test_support::prepare_fixed_bin(
            root.join("fixed-bin").as_path(),
        );
        let real_root: PathBuf =
            crate::check_guest_git_lock_test_support::repository_worktree_root();
        return CallerCase {
            _scratch: scratch,
            case_dir: root,
            fixed_bin,
            real_root,
        };
    }

    /// The log-folder path text passed with `--log-dir`.
    pub fn logs_text(&self) -> String {
        return self.case_dir.join("logs").to_string_lossy().into_owned();
    }

    /// Run the binary with arguments and extra variables.
    pub fn run(
        &self,
        arguments: &[&str],
        extra_variables: &[(&str, &str)],
    ) -> Output {
        return run_driver_binary(
            self.case_dir.as_path(),
            self.fixed_bin.as_path(),
            arguments,
            extra_variables,
        );
    }

    /// Read normalized calls with the case folder as the placeholder root.
    pub fn calls(&self) -> Value {
        return crate::check_guest_git_lock_test_support::read_calls(
            self.case_dir.as_path(),
            self.case_dir.as_path(),
            self.real_root.as_path(),
        );
    }
}

/// Build one answer object with a status.
pub fn answer(
    status: i64,
    stdout: Option<&str>,
) -> Value {
    let mut fields: Map<String, Value> = Map::new();
    fields.insert(String::from("status"), Value::from(status));
    if let Some(text) = stdout {
        fields.insert(String::from("stdout"), Value::String(text.to_owned()));
    }
    return Value::Object(fields);
}

/// Build one stand-in program's answer array map.
pub fn standins(program: &str, answers: Vec<Value>) -> Value {
    let mut fields: Map<String, Value> = Map::new();
    fields.insert(String::from(program), Value::Array(answers));
    return Value::Object(fields);
}

/// Build the expected `node` recipe call arguments.
pub fn recipe_arguments(
    step: &str,
    backend: &str,
    name: &str,
    log_dir: &str,
    case_dir: &Path,
    real_root: &Path,
) -> Value {
    let recipe_path: String = guest_recipe_path().to_string_lossy().into_owned();
    let normalized_recipe: String = crate::check_guest_git_lock_test_support::normalize_text(
        recipe_path.as_str(),
        case_dir,
        case_dir,
        real_root,
    );
    let mut words: Vec<Value> = vec![
        Value::String(normalized_recipe),
        Value::String(step.to_owned()),
        Value::String(String::from("--backend")),
        Value::String(backend.to_owned()),
        Value::String(String::from("--name")),
        Value::String(name.to_owned()),
        Value::String(String::from("--log-dir")),
        Value::String(log_dir.to_owned()),
    ];
    if step == "create" {
        words.push(Value::String(String::from("--needs-vm")));
        words.push(Value::String(String::from("kernel-modules")));
    }
    let mut call: Map<String, Value> = Map::new();
    call.insert(String::from("program"), Value::String(String::from("node")));
    call.insert(String::from("args"), Value::Array(words));
    return Value::Array(vec![Value::Object(call)]);
}
