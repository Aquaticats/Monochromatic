//! Disposable folders,
//! inert native stand-ins and production machinery.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::sync::{
    Mutex,
    MutexGuard,
};

use git_policy_cli_container_tests::remote_machine_program_runner::CliRemoteMachineProgramRunner;
use git_policy_cli_container_tests::remote_verdict_production_machine::SystemMachineOperations;
use serde_json::Value;
use tempfile::TempDir;

use crate::support::fixture_json::object_value;
use crate::support::paths::scratch_dir;
use crate::support::recording::CapturedOutput;

/// Environment variable naming the folder the native stand-in reads answers from.
const STANDIN_ENVIRONMENT_VARIABLE: &str = "GUEST_EXECUTION_STANDIN_DIR";

/// Serializes controls that set the process-wide stand-in answer folder.
static STANDIN_ENVIRONMENT_LOCK: Mutex<()> = Mutex::new(());

/// Hold the stand-in environment lock for one control.
pub fn lock_stand_ins() -> MutexGuard<'static, ()> {
    return STANDIN_ENVIRONMENT_LOCK
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// Disposable folders and native stand-in executables for one case.
pub struct CasePaths {
    pub root: TempDir,
    pub bin: PathBuf,
    pub logs: PathBuf,
}

impl CasePaths {
    /// Create one case folder with inert mvm,
    /// node,
    /// tar and git links.
    pub fn new(
        prefix: &str,
        answers: &Value,
    ) -> Self {
        let root: TempDir = scratch_dir(prefix);
        let bin: PathBuf = root.path().join("bin");
        let logs: PathBuf = root.path().join("logs");
        let home: PathBuf = root.path().join("home");
        let standins: PathBuf = root.path().join("standins");
        for directory in [&bin, &logs, &home, &standins] {
            fs::create_dir_all(directory.as_path()).expect("case folder is made");
        }
        let stand_in: &str = env!("CARGO_BIN_EXE_guest_execution_stand_in_program");
        for program in ["mvm", "node", "tar", "git"] {
            symlink(stand_in, bin.join(program)).expect("stand-in link is made");
        }
        if let Some(map) = answers.as_object() {
            for (program, answer_list) in map {
                let path: PathBuf = standins.join(format!("{program}.json"));
                let text: String =
                    serde_json::to_string(answer_list).expect("answers serialize");
                fs::write(path, format!("{text}\n")).expect("answers are written");
            }
        }
        return Self {
            root,
            bin,
            logs,
        };
    }

    /// The folder the stand-in records its calls in.
    pub fn calls_path(&self) -> PathBuf {
        return self.root.path().join("standin-calls.jsonl");
    }
}

/// Point the native stand-in at this case's answer files.
pub fn activate_standins(paths: &CasePaths) {
    let text: String = paths.root.path().to_string_lossy().into_owned();
    // SAFETY: controls hold the stand-in lock and this process runs one case at a time.
    unsafe {
        std::env::set_var(STANDIN_ENVIRONMENT_VARIABLE, text);
    }
}

/// Build one status-only scripted answer.
pub fn status_answer(status: i64) -> Value {
    return object_value(vec![("status", Value::from(status))]);
}

/// Build one status and standard-output scripted answer.
pub fn stdout_answer(
    status: i64,
    stdout: &str,
) -> Value {
    return object_value(vec![
        ("status", Value::from(status)),
        ("stdout", Value::String(stdout.to_owned())),
    ]);
}

/// Build one status and standard-error scripted answer.
pub fn stderr_answer(
    status: i64,
    stderr: &str,
) -> Value {
    return object_value(vec![
        ("status", Value::from(status)),
        ("stderr", Value::String(stderr.to_owned())),
    ]);
}

/// Build one answer that copies text to the call's last argument.
pub fn copy_answer(
    status: i64,
    content: &str,
) -> Value {
    return object_value(vec![
        ("status", Value::from(status)),
        ("copy_to_last", Value::String(content.to_owned())),
    ]);
}

/// Build the production machine binding over one case's stand-ins and sinks.
pub fn machine_with_outputs(paths: &CasePaths) -> (SystemMachineOperations, CapturedOutput) {
    let captured: CapturedOutput = CapturedOutput::new();
    let runner = CliRemoteMachineProgramRunner::with_program_directory(paths.bin.clone());
    let machine = SystemMachineOperations::with_runner_and_outputs(
        runner,
        captured.report_closure(),
        captured.write_closure(),
    );
    return (machine, captured);
}

/// Read every recorded stand-in call in order,
/// empty when none ran.
pub fn read_calls(paths: &CasePaths) -> Vec<Value> {
    let text: String = match fs::read_to_string(paths.calls_path()) {
        Ok(read) => read,
        Err(_missing) => return Vec::new(),
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        calls.push(serde_json::from_str(line).expect("recorded call is JSON"));
    }
    return calls;
}

/// Select recorded calls of one program,
/// keeping their order.
pub fn calls_of_program<'calls>(
    calls: &'calls [Value],
    program: &str,
) -> Vec<&'calls Value> {
    let mut selected: Vec<&Value> = Vec::new();
    for call in calls {
        if call["program"].as_str() == Some(program) {
            selected.push(call);
        }
    }
    return selected;
}
