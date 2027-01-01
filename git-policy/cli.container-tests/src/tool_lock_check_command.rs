//! What:
//!  Command-line parsing,
//!  per-manifest cargo metadata queries and report assembly of the tool lock check.
//! Why:
//!  The command checks each selected manifest with a locked offline query,
//!  optionally refreshes it first,
//!  prints one line per manifest and exits nonzero when any locked query failed.
//!  Captured from `package/git-policy/cli/bin/native-lock-check.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const options = gateOptions({ argv, knownOptions: ['--checkout'], flagOptions: ['--refresh'] });
//! // const results = []; for (const directory of directories) results.push(await checkOne({ checkout, directory, refresh }));
//! // for (const result of results) printLine(result.line);
//! // return failures.length === 0 ? 0 : gateRefusalExitCode;
//! ```

/// Import the exact shared gate option parser and its parsed record.
///
/// What:
///  `gate_options` reproduces Node `parseArgs` strict mode refusals,
///  and `GateOptions` holds the values and positionals it read.
/// Why:
///  The deployed command rejects unknown,
///  repeated and value-less options with those exact sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions } from './native-gate-arguments.ts';
/// ```
use crate::gate_arguments::gate_options;
/// Import the trait-based shared program runner for cargo metadata.
///
/// What:
///  `GateCommandLayer` runs one bounded request,
///  and `DefaultGateCommandLayer` runs it through the shared program supervisor.
/// Why:
///  Production runs use the shared supervisor,
///  while tests can inject a deadline outcome without starting cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommand } from './native-gate-run.ts';
/// ```
use crate::gate_checks_command::{
    DefaultGateCommandLayer,
    GateCommandLayer,
    GateCommandOutcome,
    GateCommandRequest,
    run_gate_command_with,
};
/// Import the line printer shared with the gate commands.
///
/// What:
///  `print_line` writes one product line to standard output with a newline.
/// Why:
///  One line per manifest is the command's product.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printLine } from './native-gate-main.ts';
/// ```
use crate::gate_scope_gate_main::print_line;
/// Import the parsed option record used by the fallback parser.
///
/// What:
///  `GateOptions` holds an ordered map of flag values and a positional list.
/// Why:
///  The fallback converts a TypeScript-accepted line into the clap record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type GateOptions = { values: ReadonlyMap<string, string>; positionals: readonly string[] };
/// ```
use crate::gate_verdict_arguments::GateOptions;
/// Import the shared refusal exit status.
///
/// What:
///  `GATE_REFUSAL_EXIT_CODE` is the status one every gate command refusal earns.
/// Why:
///  A failed locked check returns the same status as a refused command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateRefusalExitCode } from './native-gate-main.ts';
/// ```
use crate::gate_verdict_constants::GATE_REFUSAL_EXIT_CODE;
/// Import the ordered gate refusal type.
///
/// What:
///  `NativeGateError` holds one refusal sentence and the stable class name;
///  its sibling an I/O error would not be caught by the gate command boundary.
/// Why:
///  A bad option or empty manifest list is a refusal a person can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import lexical path resolution with Node `path.resolve` semantics.
///
/// What:
///  `resolve_path` removes `.` and `..` segments without touching the filesystem;
///  its sibling `std::fs::canonicalize` follows links and needs the path to exist.
/// Why:
///  The checkout and each manifest directory are resolved before cargo runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use crate::sidecar_locks_traversal::resolve_path;
/// Import the pure readers and constants of this command.
///
/// What:
///  `first_error_line`,
///  `metadata_arguments`,
///  `recorded_manifest_directories`,
///  the option names,
///  program name,
///  deadline and usage sentence.
/// Why:
///  The command shares those spellings with the pure fixture tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firstErrorLine, metadataArguments, recordedManifestDirectories } from './native-lock-check.ts';
/// ```
use crate::tool_lock_check_options::{
    CARGO_PROGRAM,
    CHECKOUT_OPTION,
    COMMAND_NAME,
    METADATA_DEADLINE_MILLISECONDS,
    REFRESH_OPTION,
    USAGE,
    first_error_line,
    metadata_arguments,
    recorded_manifest_directories,
};
/// Import clap's derive macro for the typed command line.
///
/// What:
///  `Parser` derives a command parser from the fields of a struct;
///  its siblings `Args` and `Subcommand` describe option groups and named subcommands.
/// Why:
///  The command declares its long options and positionals through clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import path types for the checkout and one manifest directory.
///
/// What:
///  `PathBuf` owns a path;
///  its sibling `&Path` borrows one.
/// Why:
///  The resolved checkout outlives each manifest query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The parsed command line of the tool lock check.
/// Why:
///  clap declares the accepted long options and positionals,
///  and a counter accepts repeated `--refresh` as the TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { checkout?: string; refresh: boolean; directories: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Parser)]
#[command(name = COMMAND_NAME, disable_help_flag = true, disable_version_flag = true)]
pub struct ToolLockCheckCli {
    /// The checkout whose manifests are read.
    #[arg(long = "checkout", value_name = "path")]
    pub checkout: Option<String>,
    /// How many times `--refresh` was given,
    /// zero when absent.
    #[arg(long = "refresh", action = clap::ArgAction::Count)]
    pub refresh: u8,
    /// Directories to check,
    /// relative to the checkout or absolute.
    #[arg(value_name = "directory")]
    pub directories: Vec<String>,
}

/// What:
///  Converts the fallback option record into the clap command record.
/// Why:
///  Every TypeScript-accepted line keeps its exact meaning when clap reports a shape difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cliFromOptions(options: GateOptions): Cli {
///   return { checkout: options.values.get('--checkout'), refresh: options.values.has('--refresh'), directories: options.positionals };
/// }
/// ```
fn cli_from_gate_options(options: GateOptions) -> ToolLockCheckCli {
    let checkout: Option<String> = options.values.get(CHECKOUT_OPTION).cloned();
    let refresh: u8 = if options.values.contains_key(REFRESH_OPTION) {
        1
    } else {
        0
    };
    return ToolLockCheckCli {
        checkout,
        refresh,
        directories: options.positionals,
    };
}

/// What:
///  Splits the command line into its checkout,
///  refresh presence and manifest directories.
/// Why:
///  Rejections keep the captured Node parseArgs sentences,
///  including unknown options,
///  repeated value options and missing or ambiguous values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOptions(argv: string[]): Cli {
///   return gateOptions({ argv, knownOptions: ['--checkout'], flagOptions: ['--refresh'] });
/// }
/// ```
pub fn parse_options(argv: &[String]) -> Result<ToolLockCheckCli, NativeGateError> {
    let mut with_program: Vec<String> = vec![String::from(COMMAND_NAME)];
    with_program.extend(argv.iter().cloned());
    let parsed: Result<ToolLockCheckCli, clap::Error> =
        ToolLockCheckCli::try_parse_from(with_program);
    match parsed {
        Ok(cli) => {
            return Ok(cli);
        }
        Err(_error) => {
            let options: GateOptions = gate_options(argv, &[CHECKOUT_OPTION], &[REFRESH_OPTION])?;
            return Ok(cli_from_gate_options(options));
        }
    }
}

/// What:
///  Resolves the checkout from the option or the caller's working directory.
/// Why:
///  The command reads manifests relative to this resolved directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkout = resolve(textOption({ options, name: '--checkout', fallback: process.cwd() }));
/// ```
pub fn resolve_checkout(cli: &ToolLockCheckCli) -> Result<PathBuf, NativeGateError> {
    let path: PathBuf = match &cli.checkout {
        Some(text) => PathBuf::from(text),
        None => std::env::current_dir().map_err(|error| -> NativeGateError {
            return NativeGateError::new(error.to_string());
        })?,
    };
    return resolve_path(path.as_path()).map_err(|error| -> NativeGateError {
        return NativeGateError::new(error.to_string());
    });
}

/// What:
///  One `cargo metadata` run's status and report detail.
/// Why:
///  The report line carries the status and either cargo's first error line or the deadline sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CargoMetadata = { status: number; detail: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CargoMetadataOutcome {
    /// Exit status,
    /// or minus one when the run timed out or never exited.
    pub status: i32,
    /// Cargo's first error line cut to the report width,
    /// the operating system's error when the run failed,
    /// or the deadline sentence.
    pub detail: String,
}

/// What:
///  Queries one directory through an injected program layer and deadline.
/// Why:
///  Production fixes cargo and the recorded deadline,
///  while a test can name a stand-in program and short deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function cargoMetadata({ directory, locked }): Promise<{ status: number; detail: string }> {
///   const run = await runGateCommand({ program: 'cargo', args: metadataArguments({ locked }), deadlineMilliseconds: 600_000, workingDirectory: directory });
///   return { status: run.timedOut ? -1 : run.status, detail: run.timedOut ? 'the run was still going at its deadline' : firstErrorLine({ stderr: run.stderr }) };
/// }
/// ```
pub fn cargo_metadata_with(
    directory: &Path,
    locked: bool,
    program: &str,
    deadline_milliseconds: u64,
    layer: &dyn GateCommandLayer,
) -> CargoMetadataOutcome {
    let arguments: Vec<String> = metadata_arguments(locked);
    let request: GateCommandRequest<'_> = GateCommandRequest {
        program,
        args: arguments.as_slice(),
        deadline_milliseconds,
        environment: None,
        working_directory: Some(directory),
    };
    let run: GateCommandOutcome = run_gate_command_with(layer, &request);
    let status: i32 = if run.timed_out { -1 } else { run.status };
    let detail: String = if run.timed_out {
        String::from("the run was still going at its deadline")
    } else if let Some(problem) = run.problem {
        format!(
            "Could not run {program} metadata in {} ({problem}). Check the directory and {program} on PATH.",
            directory.display()
        )
    } else {
        first_error_line(run.stderr.as_str())
    };
    return CargoMetadataOutcome {
        status,
        detail,
    };
}

/// What:
///  Queries one directory through the shared supervisor with the recorded cargo program and deadline.
/// Why:
///  This is the production cargo metadata path of the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await cargoMetadata({ directory, locked });
/// ```
pub fn cargo_metadata(
    directory: &Path,
    locked: bool,
) -> CargoMetadataOutcome {
    let layer: DefaultGateCommandLayer = DefaultGateCommandLayer;
    return cargo_metadata_with(
        directory,
        locked,
        CARGO_PROGRAM,
        METADATA_DEADLINE_MILLISECONDS,
        &layer,
    );
}

/// What:
///  The line one manifest prints and whether its locked check failed.
/// Why:
///  The exit status counts only locked failures,
///  while a refresh status is still printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestCheck = { line: string; failed: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestCheckResult {
    /// The one line printed for this manifest.
    pub line: String,
    /// Whether the locked resolution failed.
    pub failed: bool,
}

/// What:
///  Runs the one or two cargo resolutions of one manifest directory.
/// Why:
///  Refresh resolves once without `--locked` before the locked run,
///  and the locked run is the one the report and exit status answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkOne({ checkout, directory, refresh }): Promise<ManifestCheckResult> {
///   const refreshRun = refresh ? await cargoMetadata({ directory: resolve(checkout, directory), locked: false }) : undefined;
///   const lockedRun = await cargoMetadata({ directory: resolve(checkout, directory), locked: true });
///   return { line: refreshRun === undefined ? `${lockedRun.status} ${directory} ${lockedRun.detail}` : `refresh=${refreshRun.status} locked=${lockedRun.status} ${directory} ${lockedRun.detail}`, failed: lockedRun.status !== 0 };
/// }
/// ```
pub fn check_one(
    checkout: &Path,
    directory: &str,
    refresh: bool,
) -> Result<ManifestCheckResult, NativeGateError> {
    let joined: PathBuf = checkout.join(directory);
    let resolved: PathBuf = resolve_path(joined.as_path()).map_err(|error| -> NativeGateError {
        return NativeGateError::new(error.to_string());
    })?;
    let refresh_run: Option<CargoMetadataOutcome> = if refresh {
        Some(cargo_metadata(resolved.as_path(), false))
    } else {
        None
    };
    let locked_run: CargoMetadataOutcome = cargo_metadata(resolved.as_path(), true);
    let line: String = match refresh_run {
        None => {
            format!("{} {} {}", locked_run.status, directory, locked_run.detail)
        }
        Some(run) => {
            format!(
                "refresh={} locked={} {} {}",
                run.status, locked_run.status, directory, locked_run.detail
            )
        }
    };
    return Ok(ManifestCheckResult {
        line,
        failed: locked_run.status != 0,
    });
}

/// What:
///  The lines one run prints and its process exit status.
/// Why:
///  The binary prints every line before it answers the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Report = { lines: string[]; exitCode: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolLockCheckReport {
    /// One line per checked manifest,
    /// in the caller's order.
    pub lines: Vec<String>,
    /// Zero when every locked check passed,
    /// the refusal status otherwise.
    pub exit_code: i32,
}

/// What:
///  Checks every selected manifest directory in order and builds the report.
/// Why:
///  The two cargo runs of one directory finish before the next directory starts,
///  because a refresh writes a lockfile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkManifests({ checkout, directories, refresh }): Promise<Report> {
///   const results = [];
///   for (const directory of directories) results.push(await checkOne({ checkout, directory, refresh }));
///   return { lines: results.map((result) => result.line), exitCode: results.some((result) => result.failed) ? 1 : 0 };
/// }
/// ```
pub fn check_manifests(
    checkout: &Path,
    directories: &[String],
    refresh: bool,
) -> Result<ToolLockCheckReport, NativeGateError> {
    let mut results: Vec<ManifestCheckResult> = Vec::new();
    for directory in directories {
        results.push(check_one(checkout, directory.as_str(), refresh)?);
    }
    let failed: bool = results.iter().any(|result| -> bool {
        return result.failed;
    });
    let exit_code: i32 = if failed { GATE_REFUSAL_EXIT_CODE } else { 0 };
    let lines: Vec<String> = results
        .into_iter()
        .map(|result| -> String {
            return result.line;
        })
        .collect();
    return Ok(ToolLockCheckReport {
        lines,
        exit_code,
    });
}

/// What:
///  Parses the command line,
///  checks the selected manifests and prints their lines.
/// Why:
///  This is the command body the binary wraps with the shared refusal exit path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<number> {
///   const options = gateOptions(...);
///   const checkout = resolve(textOption(...));
///   ...
///   for (const result of results) printLine(result.line);
///   return failures.length === 0 ? 0 : gateRefusalExitCode;
/// }
/// ```
pub fn run_tool_lock_check(argv: &[String]) -> Result<i32, NativeGateError> {
    let cli: ToolLockCheckCli = parse_options(argv)?;
    let checkout: PathBuf = resolve_checkout(&cli)?;
    let recorded: Vec<String> = recorded_manifest_directories();
    if cli.directories.is_empty() && recorded.is_empty() {
        return Err(NativeGateError::new(format!(
            "native:lock:check knows no manifest directory to check. {USAGE}"
        )));
    }
    let directories: Vec<String> = if cli.directories.is_empty() {
        recorded
    } else {
        cli.directories.clone()
    };
    let report: ToolLockCheckReport =
        check_manifests(checkout.as_path(), directories.as_slice(), cli.refresh > 0)?;
    for line in &report.lines {
        print_line(line.as_str());
    }
    return Ok(report.exit_code);
}
