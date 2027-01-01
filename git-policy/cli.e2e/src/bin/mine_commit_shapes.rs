//! What:
//!  The real commit-shape trace miner CLI:
//!  runs real Git through its fixed options,
//!  parses the log,
//!  collects blob sizes,
//!  anonymizes and writes the trace JSON.
//! Why:
//!  This is the Rust replacement for `e2e/commit-shape-trace-generator.ts`,
//!  keeping its repository,
//!  revision and limit options and its byte-for-byte output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await generateCommitShapeTrace(process.argv.slice(2));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  `PathBuf` names the default trace destination and an optional output path.
/// Why:
///  The destination is built from the package folder and never resolved through a relative process directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///  `Command` and `Stdio` start real Git with captured streams and a pipe for batch-check input.
/// Why:
///  The miner reads Git's exact standard output and diagnostic without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
///  `Write` writes the object ID list into the batch-check child's standard input.
/// Why:
///  The child blocks until its input closes,
///  so the writer runs beside the output collection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile } from 'node:fs/promises';
/// ```
use std::io::Write;

/// What:
///  `Parser` derives the command line flags from the option struct.
/// Why:
///  The accepted port plan parses new flags with clap while keeping the reference options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;

/// What:
///  The crate's trace parsing and writing functions.
/// Why:
///  The CLI stays thin and all pure conversions live in tested library modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anonymizeCommitShapes, collectBlobOids, parseBlobSizes, serializeCommitShapeTrace } from '../commit_shape_trace.ts';
/// ```
use git_policy_cli_e2e::commit_shape_blob_sizes::{
    collect_blob_oids,
    parse_blob_sizes,
};
/// What:
///  The log parser entry point.
/// Why:
///  The Git log stream becomes parsed commit changes before anonymization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseCommitShapeLog } from './commit-shape-log-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_shape_log_parser::parse_commit_shape_log;
/// What:
///  The miner option defaults and limit validation.
/// Why:
///  The defaults and `RangeError` text match the captured reference fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_COMMIT_LIMIT, DEFAULT_REVISION, parse_commit_limit } from '../commit_shape_miner_options.ts';
/// ```
use git_policy_cli_e2e::commit_shape_miner_options::{
    DEFAULT_COMMIT_LIMIT,
    DEFAULT_REVISION,
    parse_commit_limit,
};
/// What:
///  Trace anonymization and serialization.
/// Why:
///  The CLI writes the exact one-commit-per-line trace format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anonymizeCommitShapes, serializeCommitShapeTrace } from './commit-shape-trace-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_shape_trace::{
    anonymize_commit_shapes,
    serialize_commit_shape_trace,
};

/// What:
///  Real Git on the host,
///  never the PATH-shadowing wrapper.
/// Why:
///  The reference generator invokes this exact path and its rejection fixture records it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_GIT = '/usr/bin/git';
/// ```
const REAL_GIT: &str = "/usr/bin/git";

/// What:
///  Configuration options that pin Git log output against user settings.
/// Why:
///  Signatures and path quoting must not change the log the miner parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_PINNED_OPTIONS = ['-c', 'log.showSignature=false', '-c', 'core.quotePath=false'];
/// ```
const GIT_PINNED_OPTIONS: [&str; 4] = [
    "-c",
    "log.showSignature=false",
    "-c",
    "core.quotePath=false",
];

/// What:
///  The trace destination beside the package's end-to-end folder when no output flag is given.
/// Why:
///  The reference generator writes the tracked trace file beside its module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACE_PATH = join(import.meta.dirname, 'commit-shape-trace.json');
/// ```
const DEFAULT_TRACE_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../cli/e2e/commit-shape-trace.json"
);

/// What:
///  The default repository folder whose containing repository is mined.
/// Why:
///  The reference resolves the repository from its own module folder when `--repository` is omitted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import.meta.dirname
/// ```
const DEFAULT_REPOSITORY_FOLDER: &str = env!("CARGO_MANIFEST_DIR");

/// What:
///  The command line options accepted by the miner.
/// Why:
///  `--repository`,
///  `--revision` and `--limit` keep the reference CLI,
///  and `--output` sends disposable test runs away from the tracked trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { repository?: string; revision: string; limit: string; output?: string };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "mine-commit-shapes",
    about = "Mine anonymized commit shapes from Git history",
    args_override_self = true
)]
struct Cli {
    /// The repository whose history is read;
    ///  defaults to the repository containing this package.
    #[arg(long)]
    repository: Option<String>,
    /// The revision whose history is mined;
    ///  defaults to `DEFAULT_REVISION`.
    #[arg(long)]
    revision: Option<String>,
    /// The number of newest non-merge commits mined;
    ///  defaults to `DEFAULT_COMMIT_LIMIT`.
    #[arg(long)]
    limit: Option<String>,
    /// An optional trace destination;
    ///  defaults to the tracked trace path.
    #[arg(long)]
    output: Option<PathBuf>,
}

/// What:
///  A miner failure with the error name and message the reference printed.
/// Why:
///  The captured fixtures compare the error name and message,
///  and Git failures name the failing arguments and stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TraceGitError extends Error {}
/// ```
#[derive(Debug)]
struct MinerError {
    /// The reference error class name.
    name: &'static str,
    /// The error message without a stack frame.
    message: String,
}

/// What:
///  Build a miner failure.
/// Why:
///  Every error path keeps the same name-and-message pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new MinerError(name, message);
/// ```
impl MinerError {
    /// What:
    ///  Create an error carrying its name and message.
    /// Why:
    ///  The main function prints both to standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { name, message };
    /// ```
    fn new(
        name: &'static str,
        message: String,
    ) -> MinerError {
        return MinerError {
            name,
            message,
        };
    }
}

/// What:
///  Run real Git with pinned configuration and optional standard input.
/// Why:
///  Git's exact standard output feeds the parser and its stderr feeds a failed trace error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runRealGit({ repository, args, input }): Promise<string>;
/// ```
fn run_real_git(
    repository: &str,
    args: &[String],
    input: &str,
) -> Result<String, MinerError> {
    let mut command: Command = Command::new(REAL_GIT);
    let _ = command.arg("-C").arg(repository);
    for option in GIT_PINNED_OPTIONS {
        let _ = command.arg(option);
    }
    for argument in args {
        let _ = command.arg(argument);
    }
    let _ = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(spawned) => spawned,
        Err(error) => {
            return Err(MinerError::new(
                "TraceGitError",
                format!("{REAL_GIT} {} failed to start: {error}", args.join(" ")),
            ));
        }
    };
    let mut stdin = match child.stdin.take() {
        Some(handle) => handle,
        None => {
            return Err(MinerError::new(
                "TraceGitError",
                format!("{REAL_GIT} {} has no standard input pipe", args.join(" ")),
            ));
        }
    };
    let input_bytes: Vec<u8> = input.as_bytes().to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input_bytes);
    });
    let waited = child.wait_with_output();
    let _ = writer.join();
    let output = match waited {
        Ok(collected) => collected,
        Err(error) => {
            return Err(MinerError::new(
                "TraceGitError",
                format!(
                    "{REAL_GIT} {} could not be awaited: {error}",
                    args.join(" ")
                ),
            ));
        }
    };
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    if !output.status.success() {
        let exit_text: String = match output.status.code() {
            Some(code) => code.to_string(),
            None => "null".to_string(),
        };
        return Err(MinerError::new(
            "TraceGitError",
            format!("{REAL_GIT} {} exited {exit_text}\n{stderr}", args.join(" ")),
        ));
    }
    return Ok(stdout);
}

/// What:
///  Resolve the repository to mine when `--repository` is omitted.
/// Why:
///  The reference asks Git for the top level of the folder containing the generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await runRealGit({ repository: import.meta.dirname, args: ['rev-parse', '--show-toplevel'] })).trim()
/// ```
fn resolve_repository(repository: Option<&str>) -> Result<String, MinerError> {
    if let Some(provided) = repository {
        return Ok(provided.to_string());
    }
    let args: Vec<String> = vec!["rev-parse".to_string(), "--show-toplevel".to_string()];
    let top: String = run_real_git(DEFAULT_REPOSITORY_FOLDER, &args, "")?;
    return Ok(top.trim().to_string());
}

/// What:
///  Mine,
///  anonymize and write the trace for the parsed options.
/// Why:
///  The sequence of Git calls and the source text match the reference generator step by step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function generateCommitShapeTrace(argv: readonly string[]): Promise<void>;
/// ```
fn run(cli: Cli) -> Result<(), MinerError> {
    let limit_text: &str = match cli.limit.as_deref() {
        Some(value) => value,
        None => DEFAULT_COMMIT_LIMIT,
    };
    let limit: u64 = match parse_commit_limit(limit_text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(MinerError::new(error.name(), error.message().to_string())),
    };
    let revision: String = match cli.revision {
        Some(value) => value,
        None => DEFAULT_REVISION.to_string(),
    };
    let repository: String = resolve_repository(cli.repository.as_deref())?;
    let log_args: Vec<String> = vec![
        "log".to_string(),
        "--no-merges".to_string(),
        format!("--max-count={limit}"),
        "--reverse".to_string(),
        "-z".to_string(),
        "--format=%x1ecommit".to_string(),
        "--raw".to_string(),
        "--numstat".to_string(),
        "--no-abbrev".to_string(),
        "-M".to_string(),
        "--no-color".to_string(),
        "--no-ext-diff".to_string(),
        "--no-textconv".to_string(),
        revision,
        "--".to_string(),
    ];
    let log_text: String = run_real_git(&repository, &log_args, "")?;
    let commits = match parse_commit_shape_log(&log_text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(MinerError::new(error.name(), error.message().to_string())),
    };
    let oids: Vec<String> = collect_blob_oids(&commits);
    let batch_input: String = format!("{}\n", oids.join("\n"));
    let batch_args: Vec<String> = vec![
        "cat-file".to_string(),
        "--batch-check=%(objectname) %(objectsize)".to_string(),
    ];
    let batch_output: String = run_real_git(&repository, &batch_args, &batch_input)?;
    let blob_sizes = match parse_blob_sizes(&batch_output) {
        Ok(parsed) => parsed,
        Err(error) => return Err(MinerError::new(error.name(), error.message().to_string())),
    };
    let source: String = format!(
        "newest {} non-merge commits of the Monochromatic repository, oldest first",
        commits.len()
    );
    let trace = match anonymize_commit_shapes(&commits, &blob_sizes, &source) {
        Ok(parsed) => parsed,
        Err(error) => return Err(MinerError::new(error.name(), error.message().to_string())),
    };
    let destination: PathBuf = match cli.output {
        Some(path) => path,
        None => PathBuf::from(DEFAULT_TRACE_PATH),
    };
    let serialized: String = serialize_commit_shape_trace(&trace);
    if let Err(error) = std::fs::write(&destination, serialized) {
        return Err(MinerError::new(
            "Error",
            format!("cannot write {}: {error}", destination.display()),
        ));
    }
    return Ok(());
}

/// What:
///  Parse the command line,
///  run the miner and report failures on standard error.
/// Why:
///  The process exits with code 1 for a rejected option,
///  Git failure or malformed trace data,
///  matching the reference fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await generateCommitShapeTrace(process.argv.slice(2));
/// ```
fn main() {
    let cli: Cli = Cli::parse();
    if let Err(error) = run(cli) {
        eprintln!("{}: {}", error.name, error.message);
        std::process::exit(1);
    }
}
