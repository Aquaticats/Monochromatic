//! What:
//!  Native inert stand-in children for the gate assembly binary controls.
//! Why:
//!  The live gate run invokes podman,
//!  cargo,
//!  rustup,
//!  node and systemd-run;
//!  this helper records each call and replays one recorded scenario without
//!  starting a container,
//!  Cargo build or network request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A tiny program installed under each program name that logs argv and exits from a scenario.
//! ```

use std::fs;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

#[path = "../gate_live_wrapper_stand_in_programs.rs"]
mod programs;
#[path = "../gate_live_wrapper_stand_in_scenario.rs"]
mod scenario;

use crate::programs::{
    cargo,
    podman,
};
use crate::scenario::{
    Outcome,
    RecordedCall,
    Scenario,
    append_call,
    ok_out,
    program_name,
    required_env,
};

/// Run one stand-in invocation from the environment and process arguments.
fn run() -> Result<Outcome, String> {
    let mut raw = std::env::args();
    let invocation: String = raw.next().unwrap_or_default();
    let program: String = program_name(invocation.as_str());
    let args: Vec<String> = raw.collect();
    let scenario_path: PathBuf = PathBuf::from(required_env("GATE_CAPTURE_SCENARIO")?);
    let scenario_text: String =
        fs::read_to_string(scenario_path.as_path()).map_err(|error| return error.to_string())?;
    let scenario: Scenario =
        serde_json::from_str(scenario_text.as_str()).map_err(|error| return error.to_string())?;
    let state_path: PathBuf = PathBuf::from(required_env("GATE_CAPTURE_STATE")?);
    let log_path: PathBuf = PathBuf::from(required_env("GATE_CAPTURE_CALL_LOG")?);
    let root: String = required_env("GATE_CAPTURE_ROOT")?;
    let tmpdir: Option<String> = std::env::var("TMPDIR").ok();
    let mut record = |containerfile: Option<String>| -> Result<(), String> {
        let call = RecordedCall {
            program: program.clone(),
            args: args.clone(),
            tmpdir: tmpdir.clone(),
            containerfile,
        };
        return append_call(log_path.as_path(), &call);
    };
    if program == "podman" {
        return podman(args.as_slice(), &scenario, state_path.as_path(), &mut record);
    }
    if program == "cargo" {
        return cargo(args.as_slice(), &scenario, &mut record);
    }
    if program == "rustup" {
        record(None)?;
        let rustc: PathBuf = Path::new(root.as_str()).join("toolchains/nightly-fixture/bin/rustc");
        return Ok(ok_out(format!("{}\n", rustc.to_string_lossy())));
    }
    if program == "node" {
        record(None)?;
        return Ok(ok_out(format!("{}\n", scenario.cachyos_image)));
    }
    if program == "systemd-run" {
        record(None)?;
        return Ok(ok_out(String::from("queued\n")));
    }
    return Err(format!("unknown stand-in program {program}"));
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(outcome) => {
            let _stdout_written = std::io::stdout().write_all(outcome.stdout.as_bytes());
            let _stderr_written = std::io::stderr().write_all(outcome.stderr.as_bytes());
            let code: u8 = u8::try_from(outcome.status).unwrap_or(1);
            return std::process::ExitCode::from(code);
        }
        Err(message) => {
            eprintln!("{message}");
            return std::process::ExitCode::from(1);
        }
    }
}
