//! What:
//!  Executable entry point of the Sanoid snapshot schedule guest driver.
//! Why:
//!  It parses the raw command line with clap,
//!  reads the process backend word and host environment,
//!  builds the production program runner,
//!  and prints the driver's failure with status one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node e2e/sanoid-coverage-guest.ts <create|prepare|build|arm|destroy|all> [--name <guest>] [--log-dir <dir>] [--keep-guest]
//! ```

/// Import clap's parser derive for the raw word list.
/// What:
///     `Parser` derives a command parser from the struct;
///     the sibling hand-written scan would not use the repository's chosen parser.
/// Why:
///     The executable collects every word through clap,
///     then the shared legacy scanner reads the flags as the TypeScript did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the production supervisor-backed guest program runner.
/// What:
///     `supervisor_runner_from_process_check_home` builds the runner that
///     applies a named check home or inherits this process's environment;
///     the sibling recording runners answer scripted outputs.
/// Why:
///     A real driver starts `mvm`,
/// the recipe `node` and `tar`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // every spawn uses PATH and process.env.
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
/// Import the reusable driver entry and its environment record.
/// What:
///     `run_check_guest_snapshot_schedule` runs the selected step,
///     and `CheckGuestSnapshotScheduleEnvironment` carries the home and provider record override;
///     the sibling failure type carries the printed error name.
/// Why:
///     The binary stays a thin boundary around the tested library module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './sanoid-coverage-guest.ts';
/// ```
use git_policy_cli_e2e::check_guest_snapshot_schedule_environment::CheckGuestSnapshotScheduleEnvironment;
/// Import the snapshot-schedule run entry.
///
/// What:
///     `run_check_guest_snapshot_schedule` runs one coverage guest step from the command line words and environment;
///     its sibling inlining the step would bloat this boundary.
/// Why:
///     the binary stays a thin boundary around the tested library module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestSnapshotSchedule } from './check-guest-snapshot-schedule-run.ts';
/// ```
use git_policy_cli_e2e::check_guest_snapshot_schedule_run::run_check_guest_snapshot_schedule;
/// Import the runner a check home names for this driver's children.
///
/// What:
///     `supervisor_runner_from_process_check_home` builds the runner that applies a named
///     check home or inherits this process's environment;
///     the sibling recording runners answer scripted outputs.
/// Why:
///     a real driver starts `mvm`,
///     the recipe `node` and `tar`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supervisorRunnerFromProcessCheckHome } from './guest-check-home.ts';
/// ```
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
/// Import the operating system's own string type for argument words.
///
/// What:
///     `OsString` is an owned string as the operating system gives it,
///     not necessarily valid UTF-8;
///     its sibling `String` would refuse a word that is not valid text.
/// Why:
///     the binary reads raw argument words without trusting their encoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv;
/// ```
use std::ffi::OsString;
/// Import the standard output and error handles.
///
/// What:
///     `std::io` holds the standard output and error handles;
///     its sibling `println!` would panic on a closed standard output.
/// Why:
///     the binary hands its own handles to the run so tests can capture them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout;
/// ```
use std::io;
/// Import the `Write` trait that gives the standard handles their writing methods.
///
/// What:
///     `Write` is the trait with a byte sink's writing methods;
///     its sibling `BufWriter` would buffer the output the run writes.
/// Why:
///     the run writes its lines to the handles this binary hands it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(line);
/// ```
use std::io::Write;
/// Import the owned filesystem path type.
///
/// What:
///     `PathBuf` is an owned,
///     growable filesystem path and `Path` its borrowed sibling;
///     its sibling a `String` would lose the platform's own path handling.
/// Why:
///     the binary holds the package folders it resolves as owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns and flushes its streams before it;
///     its sibling `process::exit` would end the process without flushing.
/// Why:
///     the executable prints its lines and returns status zero or one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// What:
///  The program name clap parses as argv zero.
///  `&'static str` is a fixed parser label and not printed on success.
/// Why:
///  Clap requires a program name in the argument list it parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv[0];
/// ```
const PARSER_PROGRAM_NAME: &str = "check_guest_snapshot_schedule";

/// What:
///  The sentinel first positional word that keeps a leading `--` as a word.
///  `&'static str` is a fixed marker removed before the driver scans flags.
/// Why:
///  Clap would otherwise consume a leading `--` as its options terminator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentinel = 'check-guest-snapshot-schedule-first-word';
/// ```
const ARGUMENT_SENTINEL: &str = "check-guest-snapshot-schedule-first-word";

/// What:
///  The clap grammar that captures every word after the executable name.
///  `words` is one trailing positional list with hyphen values allowed;
///  the sibling struct with declared flags could not ignore unknown flags.
/// Why:
///  The TypeScript driver treats every word as raw argv and its shared scanner ignores unknown flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = process.argv.slice(2);
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "check-guest-snapshot-schedule",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct CheckGuestSnapshotScheduleWords {
    /// Every word after the executable name,
    /// in order.
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "WORDS"
    )]
    words: Vec<String>,
}

/// What:
///  Parse the raw words through clap and return them unchanged.
///  `raw_words` is borrowed and the result owns a copy for the driver scan.
/// Why:
///  The shared option scanner must see exactly the words the process received.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = process.argv.slice(2);
/// ```
fn parse_raw_words(raw_words: &[String]) -> Result<Vec<String>, String> {
    // What: `argv` gives clap a program word, the sentinel and every raw word.
    // Why: The sentinel keeps a leading `--` as a positional value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['check_guest_snapshot_schedule', sentinel, ...rawWords];
    // ```
    let mut argv: Vec<String> = Vec::with_capacity(raw_words.len().saturating_add(2));
    argv.push(String::from(PARSER_PROGRAM_NAME));
    argv.push(String::from(ARGUMENT_SENTINEL));
    argv.extend(raw_words.iter().cloned());
    // What: Parse with clap and map a parser failure to a sentence.
    // Why: Every word should parse as a positional; a failure still reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // clap parse
    // ```
    let parsed: CheckGuestSnapshotScheduleWords =
        match CheckGuestSnapshotScheduleWords::try_parse_from(argv) {
            Ok(words) => words,
            Err(error) => return Err(error.to_string()),
        };
    // What: `words` is the parsed positional list with the sentinel first.
    // Why: The sentinel is removed before the driver reads the words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = parsed.words.slice(1);
    // ```
    let mut words: Vec<String> = parsed.words;
    if words.first().map(String::as_str) != Some(ARGUMENT_SENTINEL) {
        return Err(String::from(
            "the argument parser did not return its leading word",
        ));
    }
    let _removed_sentinel: String = words.remove(0);
    return Ok(words);
}

/// What:
///  Read the process argument words after the executable name.
///  Non-Unicode arguments become lossy text as Node's argv strings do.
/// Why:
///  The shared legacy scanner takes owned string words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
fn process_words() -> Vec<String> {
    // What: `arguments` collects argv zero and every following word.
    // Why: Skipping the first selects the words after the executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let mut arguments: Vec<OsString> = std::env::args_os().collect();
    if !arguments.is_empty() {
        let _program: OsString = arguments.remove(0);
    }
    // What: Convert every argument to owned lossy text and return it.
    // Why: The shared option scanner works on `String` words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words;
    // ```
    return arguments
        .into_iter()
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
}

/// What:
///  Resolve the wrapper package folder and repository package root from this crate's build-time manifest folder.
///  The pair owns both paths so they outlive the run call.
/// Why:
///  The default log folder sits below the wrapper package folder,
///  while the wrapper snapshot copies entries below the repository package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', 'sanoid-coverage-guest-logs');
/// resolve(import.meta.dirname, '../../..');
/// ```
fn package_folders() -> Result<(PathBuf, PathBuf), String> {
    // What: `manifest_folder` is this crate's package folder from the build.
    // Why: The paths must not depend on the current working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifestFolder = import.meta.dirname;
    // ```
    let manifest_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // What: `git_policy_folder` is the parent folder that holds `cli` and
    // `cli.e2e`.
    // Why: The wrapper's TS package folder is its `cli` child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitPolicyFolder = dirname(manifestFolder);
    // ```
    let git_policy_folder: PathBuf = match manifest_folder.parent() {
        Some(folder) => folder.to_path_buf(),
        None => {
            return Err(String::from(
                "the Git policy folder above this crate is missing",
            ));
        }
    };
    // What: `cli_package_directory` points at the wrapper's TS package folder.
    // Why: Its `target` folder holds the default log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cliPackage = join(gitPolicyFolder, 'cli');
    // ```
    let cli_package_directory: PathBuf = git_policy_folder.join("cli");
    // What: `package_root` is the repository `package` folder two ancestors up.
    // Why: Snapshot entries are listed relative to that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(manifestFolder, '../../..');
    // ```
    let package_root: PathBuf = match manifest_folder.ancestors().nth(2) {
        Some(folder) => folder.to_path_buf(),
        None => return Err(String::from("the package root above this crate is missing")),
    };
    return Ok((cli_package_directory, package_root));
}

/// What:
///  Run one command line and return its process exit status.
/// Why:
///  The executable parses clap-collected raw words,
///  resolves its host environment and runs the shared driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level module execution with uncaught errors ending status 1.
/// ```
fn main() -> ExitCode {
    // What: `raw_words` are the process words after the executable name.
    // Why: The shared option scanner needs the exact raw words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let raw_words: Vec<String> = process_words();
    // What: Parse the raw words through clap, returning status one on failure.
    // Why: A parser failure must print one sentence and end nonzero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parse(words);
    // ```
    let argv: Vec<String> = match parse_raw_words(raw_words.as_slice()) {
        Ok(words) => words,
        Err(message) => {
            eprintln!("Error: {message}");
            return ExitCode::from(1);
        }
    };
    // What: `folders` gives the wrapper package folder and package root.
    // Why: The driver resolves its default log folder and snapshot entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // module-relative paths
    // ```
    let (cli_package_directory, package_root): (PathBuf, PathBuf) = match package_folders() {
        Ok(folders) => folders,
        Err(message) => {
            eprintln!("Error: {message}");
            return ExitCode::from(1);
        }
    };
    // What: `env_word` is `MVM_BACKEND` when the process environment sets it.
    // Why: A `--backend` flag wins over this environment word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const envWord = process.env.MVM_BACKEND;
    // ```
    let env_word: Option<String> =
        std::env::var_os("MVM_BACKEND").map(|value| return value.to_string_lossy().into_owned());
    // What: `environment` carries the home and provider record override.
    // Why: The virtual provider record is read from this host environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // process.env values are read at use time
    // ```
    let environment: CheckGuestSnapshotScheduleEnvironment =
        CheckGuestSnapshotScheduleEnvironment::from_process_environment();
    // What: `runner` is the production supervisor-backed program runner.
    // Why: Its children inherit this process's environment and PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // spawn uses process.env
    // ```
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_process_check_home() {
        Ok(built) => built,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return ExitCode::from(1);
        }
    };
    // What: `stdout` and `stderr` are this process's standard streams.
    // Why: The run writes its driver lines and errors to them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout; process.stderr;
    // ```
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    // What: `result` is the driver's typed outcome for this invocation.
    // Why: A failure is printed as `Name: message` and ends status one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // top-level await with uncaught error handling
    // ```
    let result = run_check_guest_snapshot_schedule(
        argv.as_slice(),
        env_word.as_deref(),
        cli_package_directory.as_path(),
        package_root.as_path(),
        &environment,
        &mut runner,
        &mut stdout,
        &mut stderr,
    );
    return match result {
        Ok(()) => {
            let _flushed: io::Result<()> = stdout.flush();
            ExitCode::SUCCESS
        }
        Err(failure) => {
            let _written: io::Result<()> = writeln!(stderr, "{failure}");
            ExitCode::from(1)
        }
    };
}
