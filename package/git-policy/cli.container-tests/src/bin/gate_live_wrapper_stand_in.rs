//! What:
//!  Native inert stand-in children for the gate assembly binary controls.
//! Why:
//!  The live gate run invokes podman,
//!  cargo,
//!  rustup,
//!  node and systemd-run;
//!  this helper records each call and replays one recorded scenario without starting a container,
//!  Cargo build or network request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A tiny program installed under each program name that logs argv and exits from a scenario.
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the file reading call.
///
/// What:
///     `fs` reads and writes files;
///     its sibling `std::io::Read` is the stream trait a file also implements.
/// Why:
///     `run` reads the scenario JSON file whose path `GATE_CAPTURE_SCENARIO` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream;
///     its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///     `main` writes the outcome's stdout and stderr bytes unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(outcome.stdout); process.stderr.write(outcome.stderr);
/// ```
use std::io::Write;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned growable one;
///     their sibling `String` cannot join path components.
/// Why:
///     the scenario,
///     state and call-log paths are read from the environment as `PathBuf`,
///     and the rustup answer joins the capture root with its toolchain path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the podman and Cargo replay roles.
///
/// What:
///     `podman` and `cargo` answer their program name from the scenario
///     and log each call through the shared record closure.
/// Why:
///     `run` sends a call whose executable is named `podman` or `cargo` to these roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // podman(argv, scenario) and cargo(argv, scenario) deterministic stand-ins
/// ```
#[path = "../gate_live_wrapper_stand_in_programs.rs"]
mod programs;
/// Import the scenario records and their helpers.
///
/// What:
///     `Scenario` is the recorded scenario one stand-in replays,
///     `Outcome` is what it answers,
///     `RecordedCall` is one logged call,
///     `append_call` appends a call line,
///     `ok_out` makes a zero-exit outcome,
///     `program_name` reads the role name from the invocation path,
///     and `required_env` reads a control or refuses.
/// Why:
///     `run` reads one scenario,
///     records each call and answers with one outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const scenario = JSON.parse(readFileSync(process.env.GATE_CAPTURE_SCENARIO, 'utf8'));
/// ```
#[path = "../gate_live_wrapper_stand_in_scenario.rs"]
mod scenario;

/// Import the replay roles.
///
/// What:
///     `podman` answers the container verbs of the scenario
///     and `cargo` answers its metadata and vendor calls.
/// Why:
///     `run` calls the matching role for the executable name it was started as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podman, cargo } from './gate-live-wrapper-stand-in-programs.ts';
/// ```
use crate::programs::{
    cargo,
    podman,
};
/// Import the scenario records and helpers `run` reads and answers with.
///
/// What:
///     `Outcome` is the answered streams and status,
///     `RecordedCall` one logged call,
///     `Scenario` the recorded scenario,
///     `append_call` writes a call line,
///     `ok_out` builds a zero-exit outcome with text,
///     `program_name` takes the role name from the invocation path,
///     and `required_env` reads a control or refuses.
/// Why:
///     every role `run` dispatches to records through `RecordedCall`
///     and answers in the shape `main` prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendCall, okOut, programName, requiredEnv } from './gate-live-wrapper-stand-in-scenario.ts';
/// ```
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
        return podman(
            args.as_slice(),
            &scenario,
            state_path.as_path(),
            &mut record,
        );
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
        // What: a call whose script path ends with the shared wrapper writer bin gets its two name lines.
        // Why:  the base image build asks that owner program to write the pacman wrapper into its context.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (args[0].endsWith('pacman-mirror-retry-wrapper.ts')) return okOut('pacman\n/usr/local/bin/pacman\n');
        // ```
        if args
            .first()
            .is_some_and(|argument| return argument.ends_with("pacman-mirror-retry-wrapper.ts"))
        {
            record(None)?;
            return Ok(ok_out(String::from("pacman\n/usr/local/bin/pacman\n")));
        }
        record(None)?;
        return Ok(ok_out(format!("{}\n", scenario.cachyos_image)));
    }
    if program == "systemd-run" {
        record(None)?;
        return Ok(ok_out(String::from("queued\n")));
    }
    return Err(format!("unknown stand-in program {program}"));
}

/// What:
///     run `run()`,
///     print the outcome's stdout and stderr bytes
///     and return its status;
///     a refusal message goes to standard error with status 1.
/// Why:
///     this is the executable a gate fixture links as podman,
///     cargo,
///     rustup,
///     node or systemd-run.
///     Building an `ExitCode` rather than calling `process::exit` lets both streams flush first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { const outcome = run(); process.stdout.write(outcome.stdout); process.stderr.write(outcome.stderr); process.exitCode = outcome.status; }
/// catch (message) { console.error(message); process.exitCode = 1; }
/// ```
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
