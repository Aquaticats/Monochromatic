//! What:
//!  A native stand-in program for the captured install execution cases.
//! Why:
//!  The Rust install tests need inert `pants`,
//!  `git`,
//!  `journalctl`,
//!  `chromapm` and step programs without Node or shell fixture programs,
//!  and every call and file write stays inside a disposable fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stand-in programs of stand-in-install-programs-for-tests.ts
//! ```

/// Import the JSON serializer for recorded calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(...)
/// ```
use serde::Serialize;
/// Import file appending for the fixture call logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// Import `Write` for appending one JSON line to a call log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.appendFileSync(...)
/// ```
use std::io::Write;
/// Import `Path` and `PathBuf` for fixture and lock paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process exit code type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exit(status)
/// ```
use std::process::ExitCode;

/// The git stand-in module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const standInGit of stand-in-install-programs-for-tests.ts
/// ```
#[path = "../install_execution_program_stand_in_git.rs"]
mod install_execution_program_stand_in_git;
/// The pants,
/// chromapm,
/// journalctl and step-program stand-in module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the remaining stand-in programs
/// ```
#[path = "../install_execution_program_stand_in_steps.rs"]
mod install_execution_program_stand_in_steps;
/// Import the git stand-in entry point.
use install_execution_program_stand_in_git::run_git_stand_in;
/// Import the remaining stand-in entry points.
use install_execution_program_stand_in_steps::{
    run_chromapm_stand_in,
    run_journalctl_stand_in,
    run_pants_stand_in,
    run_step_program,
};

/// What:
///  `RecordedCall` is one program call with its argument array and directory.
///  Its fields own `String` and `Vec<String>` because the record is serialized
///  after the call.
/// Why:
///  The Rust tests compare recorded calls with the captured stand-in calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedCall = { args: string[]; cwd: string };
/// ```
#[derive(Serialize)]
struct RecordedCall {
    /// The arguments after the program name.
    args: Vec<String>,
    /// The folder the stand-in ran in.
    cwd: String,
}

/// What:
///  `argument_words` returns the arguments after the program name as owned
///  strings.
/// Why:
///  Every stand-in branches on its argument array.
fn argument_words() -> Vec<String> {
    return std::env::args().skip(1).collect();
}

/// What:
///  `program_name` returns the file name the stand-in was invoked under.
/// Why:
///  One native helper serves every symlinked stand-in name.
fn program_name() -> String {
    // `args_os().next()` reads argv zero without requiring UTF-8 elsewhere.
    let first = std::env::args_os().next().unwrap_or_default();
    // `file_name` gives the symlink name a lookup used.
    let name = Path::new(first.as_os_str()).file_name().unwrap_or_default();
    return name.to_string_lossy().into_owned();
}

/// What:
///  `fixture_directory` reads the fixture directory variable both call logs use.
/// Why:
///  Every stand-in records its calls into the test's disposable folder.
fn fixture_directory() -> PathBuf {
    return PathBuf::from(
        std::env::var("INSTALL_EXECUTION_STAND_IN_DIR")
            .expect("the fixture names its stand-in directory"),
    );
}

/// What:
///  `append_json_line` appends one serialized value line to a fixture call log.
/// Why:
///  The tests read the recorded calls as JSON lines.
fn append_json_line<T: Serialize>(
    path: &Path,
    value: &T,
) {
    // `to_string` turns the typed record into one JSON line.
    let line = serde_json::to_string(value).expect("the recorded call serializes");
    // `options` opens the log for append and creates it when absent.
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    // `open` returns the log handle for writing.
    let mut file = options
        .open(path)
        .expect("the call log opens for appending");
    // `writeln!` appends the line and its newline.
    writeln!(file, "{line}").expect("the call line is written");
}

/// What:
///  `record_call` appends one call with its directory to a named call log.
/// Why:
///  The captured pants and git stand-ins record both arguments and working
///  directory.
fn record_call(
    log_name: &str,
    args: &[String],
) {
    // `cwd` is the stand-in's current folder text.
    let cwd = std::env::current_dir()
        .expect("the stand-in has a current directory")
        .to_string_lossy()
        .into_owned();
    // `call` owns the call record before it is serialized.
    let call = RecordedCall {
        args: args.to_vec(),
        cwd,
    };
    append_json_line(fixture_directory().join(log_name).as_path(), &call);
}

/// What:
///  `record_argument_list` appends only the argument array to a named call log.
/// Why:
///  The captured journalctl and chromapm stand-ins record their argument list.
fn record_argument_list(
    log_name: &str,
    args: &[String],
) {
    append_json_line(fixture_directory().join(log_name).as_path(), &args.to_vec());
}

/// What:
///  `lock_record_text` formats the one-line repository lockfile for a release.
/// Why:
///  The fake tool registry writes this text into the fixture checkout.
fn lock_record_text(version: &str) -> String {
    return format!("{{\"tools\":{{\"cargo:monochromatic-git-policy-cli\":\"{version}\"}}}}\n");
}

/// What:
///  `exit_with_status` maps a child's exit status to an `ExitCode`.
/// Why:
///  A stand-in that passed through a real Git status answers the same status.
fn exit_with_status(status: std::process::ExitStatus) -> ExitCode {
    return ExitCode::from(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1));
}

/// What:
///  `main` dispatches on the symlink name to the matching inert stand-in.
/// Why:
///  The `PATH` lookup of the fixture names one program per role.
fn main() -> ExitCode {
    // `name` is the symlink name used for the PATH lookup.
    let name = program_name();
    // `args` holds every argument after that name.
    let args = argument_words();
    return match name.as_str() {
        "pants" => run_pants_stand_in(args.as_slice()),
        "git" => run_git_stand_in(args.as_slice()),
        "journalctl" => run_journalctl_stand_in(args.as_slice()),
        "chromapm" => run_chromapm_stand_in(args.as_slice()),
        "node" => run_step_program(),
        _other => {
            eprintln!("the stand-in was invoked under an unknown name: {name}");
            ExitCode::from(2)
        }
    };
}
