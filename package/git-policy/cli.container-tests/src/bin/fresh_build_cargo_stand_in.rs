//! What:
//!  An inert native cargo stand-in for the fresh-build fixture replay tests.
//! Why:
//!  the replay tests must exercise the step's invocation order,
//!  artifact removal and refusal branches without running Cargo,
//!  and a native helper avoids shell or Node fixture programs.
//!  The plan names each subcommand's output,
//!  status,
//!  signal and artifact bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const plan = JSON.parse(process.env.FRESH_BUILD_STAND_IN_PLAN);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import `Deserialize` and `Serialize` for the typed plan and invocation records.
///
/// What:
///     `Deserialize` reads the fixture stand-in plan,
///     and `Serialize` writes each recorded invocation;
///     their sibling `Value` keeps an untyped tree.
/// Why:
///     both sides of the helper's record stay typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Plan = { calls: Record<string, Call> };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import `BTreeMap` for the plan's subcommand table.
///
/// What:
///     `BTreeMap` looks up a call by subcommand name in stable order;
///     its sibling `HashMap` has no stable iteration order.
/// Why:
///     the helper answers metadata,
///     clean and build from one typed table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const calls = new Map<string, Call>();
/// ```
use std::collections::BTreeMap;

/// Import `PathBuf` and `Path` for the control directory and artifact path.
///
/// What:
///     `PathBuf` owns a joined path and `Path` borrows one;
///     their sibling `String` would lose path joining semantics.
/// Why:
///     the helper reads the plan and writes the invocation and artifact files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(control, 'plan.json')
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import `ExitCode` for the helper's status.
///
/// What:
///     `ExitCode` is Rust's typed process exit status;
///     its sibling `std::process::exit` skips drops.
/// Why:
///     the helper returns the plan's status for each subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exit(call.status ?? 0);
/// ```
use std::process::ExitCode;

/// Import the file system and standard streams.
///
/// What:
///     `fs` reads and writes the plan,
///     invocation and artifact files,
///     `io::Write` writes the plan's standard output and error;
///     its sibling `println!` would always use the process streams.
/// Why:
///     the helper records every call and reproduces both output streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.writeFileSync(...); process.stdout.write(call.stdout);
/// ```
use std::fs;
/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream;
///     its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///     the stand-in writes the plan's recorded standard output and error text verbatim,
///     so the fixture replay sees the bytes it expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.stdout.write(call.stdout);
/// ```
use std::io::Write;

/// Import rustix's signal call for the signal-ended case.
///
/// What:
///     `getpid`,
///     `kill_process` and `Signal` terminate only this helper process;
///     their sibling signal calls name other processes.
/// Why:
///     one captured branch ends the build command by SIGTERM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.kill(process.pid, call.signal);
/// ```
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};

/// What:
///  `StandInCall` is one subcommand's planned answer:
///  output streams,
///  status,
///  an optional signal and optional artifact bytes.
///  `Option<String>` states an absent signal or artifact without sentinel text.
/// Why:
///  the fixture `build.json` stores each stand-in call in this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInCall = {
///   stdout: string;
///   stderr: string;
///   status?: number;
///   signal?: string;
///   writesArtifact?: string | null;
/// };
/// ```
#[derive(Debug, Deserialize)]
struct StandInCall {
    /// Text written to standard output before the exit.
    #[serde(default)]
    stdout: String,
    /// Text written to standard error before the exit.
    #[serde(default)]
    stderr: String,
    /// Exit status the helper returns,
    /// zero when absent.
    #[serde(default)]
    status: i32,
    /// Signal name that ends the helper,
    /// when the plan names one.
    #[serde(default)]
    signal: Option<String>,
    /// Artifact bytes a build call writes,
    /// when the plan names any.
    #[serde(default, rename = "writesArtifact")]
    writes_artifact: Option<String>,
}

/// What:
///  `StandInPlan` holds every subcommand's planned answer.
/// Why:
///  one plan document drives the metadata,
///  clean and build calls of a case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInPlan = { calls: Record<string, StandInCall> };
/// ```
#[derive(Debug, Deserialize)]
struct StandInPlan {
    /// Planned calls keyed by their first argument.
    calls: BTreeMap<String, StandInCall>,
}

/// What:
///  `RecordedInvocation` is one call the helper observed.
/// Why:
///  the replay compares the exact cwd,
///  argument list and artifact state before each call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { cwd: string; args: string[]; artifactPresentBefore: boolean };
/// ```
#[derive(Debug, Serialize)]
struct RecordedInvocation {
    /// The current working directory the step gave the command.
    cwd: String,
    /// The complete argument list after the program name.
    args: Vec<String>,
    /// Whether the artifact existed before this call.
    #[serde(rename = "artifactPresentBefore")]
    artifact_present_before: bool,
}

/// What:
///  `signal_of_name` reads a supported signal word as a rustix signal.
/// Why:
///  the plan spells the signal as Node does,
///  such as `SIGTERM`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const signal = os.constants.signals[call.signal];
/// ```
fn signal_of_name(name: &str) -> Option<Signal> {
    // `match` accepts the signal names fixtures use.
    return match name {
        "SIGTERM" => Some(Signal::TERM),
        "SIGKILL" => Some(Signal::KILL),
        "SIGINT" => Some(Signal::INT),
        _ => None,
    };
}

/// What:
///  `next_invocation_path` picks the next numbered invocation file in the control directory.
/// Why:
///  the test reads the recorded calls in call order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const index = readdirSync(control).filter((n) => n.startsWith('invocation-')).length;
/// ```
fn next_invocation_path(control: &Path) -> PathBuf {
    // `count` counts existing invocation files; read_dir errors leave zero.
    let mut count: usize = 0;
    if let Ok(entries) = fs::read_dir(control) {
        for entry in entries.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("invocation-") {
                count += 1;
            }
        }
    }
    return control.join(format!("invocation-{count}.json"));
}

/// What:
///  `main` records one invocation and answers it from the control directory's plan.
/// Why:
///  the fresh-build step starts this helper in place of Cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const plan = readPlan(); recordInvocation(); answerCall(plan.calls[sub]);
/// ```
fn main() -> ExitCode {
    // `control` is the directory holding plan.json and the invocation files.
    let control: PathBuf = match std::env::var("FRESH_BUILD_STAND_IN_DIR") {
        Ok(text) => PathBuf::from(text),
        Err(_error) => return ExitCode::from(1),
    };
    // `artifact_relative` is the artifact path relative to the crate, when stated.
    let artifact_relative: Option<String> = std::env::var("FRESH_BUILD_ARTIFACT_REL").ok();
    // `plan_text` is the plan document's bytes.
    let plan_text: String = match fs::read_to_string(control.join("plan.json")) {
        Ok(text) => text,
        Err(_error) => return ExitCode::from(1),
    };
    // `plan` is the parsed plan document.
    let plan: StandInPlan = match serde_json::from_str(plan_text.as_str()) {
        Ok(value) => value,
        Err(_error) => return ExitCode::from(1),
    };
    // `args` are the arguments after this helper's program path.
    let args: Vec<String> = std::env::args().skip(1).collect();
    // `cwd` is the working directory the step gave this call.
    let cwd: PathBuf = match std::env::current_dir() {
        Ok(path) => path,
        Err(_error) => return ExitCode::from(1),
    };
    // `artifact_present_before` records whether the artifact existed before this call.
    let artifact_present_before: bool = match artifact_relative.as_deref() {
        Some(relative) => cwd.join(relative).exists(),
        None => false,
    };
    // `invocation` is the record the replay test compares.
    let invocation = RecordedInvocation {
        cwd: cwd.to_string_lossy().into_owned(),
        args: args.clone(),
        artifact_present_before,
    };
    // `invocation_text` is the pretty JSON record.
    let invocation_text: String = match serde_json::to_string_pretty(&invocation) {
        Ok(text) => text + "\n",
        Err(_error) => return ExitCode::from(1),
    };
    if fs::write(next_invocation_path(control.as_path()), invocation_text).is_err() {
        return ExitCode::from(1);
    }
    // `subcommand` is the first argument, which selects the planned answer.
    let subcommand: &str = match args.first() {
        Some(word) => word.as_str(),
        None => return ExitCode::from(127),
    };
    // `call` is the planned answer for this subcommand.
    let Some(call) = plan.calls.get(subcommand) else {
        let _written: Result<(), std::io::Error> = std::io::stderr()
            .write_all(format!("stand-in knows no subcommand {subcommand}\n").as_bytes());
        return ExitCode::from(127);
    };
    if std::io::stdout().write_all(call.stdout.as_bytes()).is_err() {
        return ExitCode::from(1);
    }
    if std::io::stderr().write_all(call.stderr.as_bytes()).is_err() {
        return ExitCode::from(1);
    }
    if let Some(name) = call.signal.as_deref()
        && let Some(signal) = signal_of_name(name)
    {
        let _sent: Result<(), rustix::io::Errno> = kill_process(getpid(), signal);
        return ExitCode::from(1);
    }
    if subcommand == "build"
        && let Some(content) = call.writes_artifact.as_deref()
        && let Some(relative) = artifact_relative.as_deref()
    {
        let artifact: PathBuf = cwd.join(relative);
        if let Some(parent) = artifact.parent()
            && fs::create_dir_all(parent).is_err()
        {
            return ExitCode::from(1);
        }
        if fs::write(artifact, content).is_err() {
            return ExitCode::from(1);
        }
    }
    if call.status == 0 {
        return ExitCode::SUCCESS;
    }
    return ExitCode::from(u8::try_from(call.status).unwrap_or(1));
}
