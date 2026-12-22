//! The disposable child probe for the snapshot operation that reads PATH.

use std::fs;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

use serde_json::Value;

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

use crate::case_paths::CasePaths;
use crate::replay::Observation;
use crate::string_fields::text;

pub fn run_snapshot_probe(
    input: &Value,
    paths: &CasePaths,
) -> Observation {
    let runtime: PathBuf = paths.root.path().join("runtime");
    let temporary: PathBuf = paths.root.path().join("tmp");
    let records: PathBuf = paths.root.path().join("provider-records");
    for directory in [&runtime, &temporary, &records] {
        fs::create_dir_all(directory.as_path()).expect("probe folder is made");
    }
    let mut command = Command::new(env!("CARGO_BIN_EXE_remote_verification_machine_probe"));
    command.args([
        "snapshot",
        "--name",
        text(input, "name"),
        "--backend",
        text(input, "backendKind"),
        "--log-dir",
        paths.logs.to_string_lossy().as_ref(),
        "--root",
        text(input, "root"),
    ]);
    command.env_clear();
    command.env("PATH", paths.bin.to_string_lossy().as_ref());
    command.env(
        "HOME",
        paths.root.path().join("home").to_string_lossy().as_ref(),
    );
    command.env("XDG_RUNTIME_DIR", runtime.to_string_lossy().as_ref());
    command.env("TMPDIR", temporary.to_string_lossy().as_ref());
    command.env(
        "GUEST_EXECUTION_STANDIN_DIR",
        paths.root.path().to_string_lossy().as_ref(),
    );
    command.env(
        "MVM_PROVIDER_RECORDS_DIR",
        records.to_string_lossy().as_ref(),
    );
    let output: Output = output_of_within_bound(&mut command, Duration::from_secs(30))
        .expect("snapshot probe finishes within its bound");
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    if output.status.success() {
        return Observation {
            result: Ok(Value::Null),
            stdout,
            stderr: String::new(),
        };
    }
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let line: &str = stderr.trim_end_matches('\n');
    let (name, message) = line
        .split_once(": ")
        .unwrap_or_else(|| return (line, ""));
    return Observation {
        result: Err((name.to_owned(), message.to_owned())),
        stdout,
        stderr: String::new(),
    };
}
