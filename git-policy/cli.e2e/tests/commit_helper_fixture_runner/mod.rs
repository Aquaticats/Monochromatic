//! Shared fixture loading,
//! child execution and normalization for the commit helper fixture tests.
//!
//! Every child process here runs through the program watch library,
//! with its environment built from the case's fixture root so no test reads the host's account,
//! session bus or wrapper path.

pub mod commit_helper_observations;

pub use commit_helper_observations::{
    assert_common_fields,
    assert_result_matches,
    hook_log_lines,
    log_file_names,
    normalize_patch_name,
    normalize_text,
    read_markers,
    read_text_optional,
    string_list,
};

use git_policy_cli_e2e::commit_helper_hook_program::{
    HelperProgramSources,
    InstalledPrograms,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::fs;
use std::io;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// Wait ceiling for one fixture command.
/// Why 30 seconds:
/// nextest's suite slow-timeout is 60 seconds and every fixture command is expected to finish in milliseconds;
/// the ceiling bounds a hung child without waiting for the suite watchdog.
pub const FIXTURE_COMMAND_CEILING: Duration = Duration::from_secs(30);

/// What one fixture child run produced.
#[derive(Clone, Debug)]
pub struct ProgramOutcome {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl ProgramOutcome {
    fn from_output(output: &Output) -> Self {
        return Self {
            exit_code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        };
    }
}

/// A program invocation with a fixture environment.
#[derive(Clone, Debug)]
pub struct ProgramRequest {
    pub program: PathBuf,
    pub arguments: Vec<String>,
    pub working_directory: PathBuf,
    pub environment_root: PathBuf,
    pub marker_directory: PathBuf,
    pub log_directory: PathBuf,
    pub defaults: Vec<(String, String)>,
    pub overrides: Value,
}

impl ProgramRequest {
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.arguments);
        command.current_dir(&self.working_directory);
        command.stdin(Stdio::null());
        command.env_clear();
        command.env("HOME", self.environment_root.join("home"));
        command.env("XDG_RUNTIME_DIR", self.environment_root.join("runtime"));
        command.env("PATH", "/usr/bin:/bin");
        command.env("LANG", "C");
        command.env("LC_ALL", "C");
        command.env("GIT_CONFIG_NOSYSTEM", "1");
        command.env(
            "GIT_CONFIG_GLOBAL",
            git_policy_cli_e2e::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG,
        );
        command.env("E2E_MARKER_DIR", &self.marker_directory);
        command.env("E2E_LOG_DIR", &self.log_directory);
        for (name, value) in &self.defaults {
            command.env(name, value);
        }
        if let Value::Object(entries) = &self.overrides {
            for (name, value) in entries {
                match value {
                    Value::Null => {
                        command.env_remove(name);
                    }
                    Value::String(text) => {
                        command.env(name, text);
                    }
                    other => panic!("fixture environment value for {name} is {other}"),
                }
            }
        }
        return command;
    }

    pub fn run(&self) -> io::Result<ProgramOutcome> {
        let mut command = self.command();
        let output: Output = output_of_within_bound(&mut command, FIXTURE_COMMAND_CEILING)?;
        return Ok(ProgramOutcome::from_output(&output));
    }
}

pub fn fixture(text: &str) -> Value {
    return serde_json::from_str(text).expect("the commit helper fixture is JSON");
}

pub fn configuration_fixture() -> Value {
    return fixture(include_str!(
        "../../fixtures/commit-helpers/configuration.json"
    ));
}

pub fn installation_fixture() -> Value {
    return fixture(include_str!(
        "../../fixtures/commit-helpers/installation.json"
    ));
}

pub fn behavior_fixture() -> Value {
    return fixture(include_str!(
        "../../fixtures/commit-helpers/program-behavior.json"
    ));
}

pub fn hooks_ignored_fixture() -> Value {
    return fixture(include_str!(
        "../../fixtures/commit-helpers/hooks-ignored.json"
    ));
}

pub fn hook_binary() -> PathBuf {
    return PathBuf::from(env!(
        "CARGO_BIN_EXE_commit_helper_hook_that_records_and_can_hold"
    ));
}

pub fn holding_editor_binary() -> PathBuf {
    return PathBuf::from(env!(
        "CARGO_BIN_EXE_commit_helper_editor_that_holds_until_released"
    ));
}

pub fn scripted_editor_binary() -> PathBuf {
    return PathBuf::from(env!(
        "CARGO_BIN_EXE_commit_helper_editor_that_marks_two_points"
    ));
}

pub fn install_binaries(tools_directory: &Path) -> InstalledPrograms {
    return git_policy_cli_e2e::commit_helper_hook_program::install_programs(
        tools_directory,
        &HelperProgramSources {
            hook: hook_binary(),
            holding_editor: holding_editor_binary(),
            scripted_editor: scripted_editor_binary(),
        },
    )
    .expect("the built helper executables install");
}

pub fn fresh_scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&base).expect("the target test scratch root is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base)
        .expect("the case scratch directory is made");
}

pub fn prepare_environment_root(root: &Path) -> PathBuf {
    fs::create_dir_all(root.join("home")).expect("the fixture home is made");
    fs::create_dir_all(root.join("runtime")).expect("the fixture runtime is made");
    return fs::canonicalize(root).unwrap_or_else(|_| return root.to_path_buf());
}

pub fn wait_for_path(
    path: &Path,
    ceiling: Duration,
) -> bool {
    let start: Instant = Instant::now();
    while !path.exists() {
        if start.elapsed() >= ceiling {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return true;
}

pub fn real_git(
    working_directory: &Path,
    arguments: &[&str],
    environment_root: &Path,
) -> String {
    let mut command = Command::new("git");
    command.args(arguments);
    command.current_dir(working_directory);
    command.stdin(Stdio::null());
    command.env_clear();
    command.env("HOME", environment_root.join("home"));
    command.env("XDG_RUNTIME_DIR", environment_root.join("runtime"));
    command.env("PATH", "/usr/bin:/bin");
    command.env("LANG", "C");
    command.env("LC_ALL", "C");
    command.env("GIT_CONFIG_NOSYSTEM", "1");
    command.env(
        "GIT_CONFIG_GLOBAL",
        git_policy_cli_e2e::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG,
    );
    let output: Output = output_of_within_bound(&mut command, FIXTURE_COMMAND_CEILING)
        .expect("the fixture Git command starts");
    assert!(
        output.status.success(),
        "fixture git {arguments:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}
