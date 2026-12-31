//! What:
//!     Starts the `duplicate-prose` command,
//!     runs the `places` scan,
//!     the `embed` step or the `score` step,
//!     and reports failures on standard error with a nonzero exit status.
//! Why:
//!     The binary stays a thin shell around the library so every rule is testable without process startup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // main(): run command, write errors to stderr, set exit code
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Declare the command-line module beside the binary.
/// What:
///     `mod command_line;` links `src/command_line.rs` into the binary crate.
/// Why:
///     Only the binary parses arguments;
/// the library takes no command-line input.
mod command_line;

/// Import the clap trait that provides `parse`.
/// What:
///     `Parser::parse` reads the process arguments and exits with clap's own error for bad usage.
/// Why:
///     The subcommand enum is parsed through this trait.
use clap::Parser;
/// Import the library functions that run the place scan,
/// the embedding step and the scoring step.
/// What:
///     `list_places` checks settings and tracked files and writes JSON lines to any writer,
///     `embed_places` stores missing Voyage vectors,
///     and `score_places` scores nearest place pairs with Voyage's rerankers.
/// Why:
///     The binary supplies standard output as the writer and prints each error text to standard error.
use monochromatic_duplicate_prose::{
    check_places,
    embed_places,
    list_places,
    report_places,
    score_places,
};
/// Import the standard stream handles and the write macros.
/// What:
///     `io::stdout` and `io::stderr` return handles to the process streams,
///     `Write` is their trait,
///     and `writeln!` writes one formatted line.
/// Why:
///     Place records go to standard output,
/// and every diagnostic goes to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stderr, stdout } from 'node:process';
/// ```
use std::io::{
    self,
    Write,
};
/// Import the exit status type.
/// What:
///     `ExitCode::SUCCESS` and `ExitCode::FAILURE` report the result to the shell;
///     their sibling is a raw `i32` chosen with `process::exit`.
/// Why:
///     Returning an exit code lets every local value drop before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.exitCode.
/// ```
use std::process::ExitCode;

/// What:
///     Entry point of the `duplicate-prose` executable.
/// Why:
///     It parses the subcommand and returns success only when the scan writes every place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number
/// ```
fn main() -> ExitCode {
    // `Cli::parse` reads the process arguments and handles `--help` and `--version`.
    let cli = command_line::Cli::parse();
    // `match` runs the chosen subcommand.
    return match cli.command {
        command_line::Command::Places => run_places(),
        command_line::Command::Embed {
            estimate,
        } => run_embed(estimate),
        command_line::Command::Score {
            estimate,
            threads,
            requests_at_once,
        } => run_score(estimate, threads, requests_at_once),
        command_line::Command::Check {
            base,
            json,
            estimate,
            threads,
            requests_at_once,
        } => run_check(base.as_str(), json, estimate, threads, requests_at_once),
        command_line::Command::Report {
            json,
            from,
            all,
            limit,
            paths,
        } => run_report(from, json, all, limit, paths.as_slice()),
    };
}

/// What:
///     Runs the `places` scan with standard output and standard error.
/// Why:
///     Keeping the stream handling beside the error reporting makes failures plain and logs go only to stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPlaces(): number { try { listPlaces(stdout); return 0 } catch (error) { stderr.write(...); return 1 } }
/// ```
fn run_places() -> ExitCode {
    // `io::stdout()` gives the process's standard output handle.
    let stdout = io::stdout();
    // `lock()` borrows the handle exclusively for the whole scan, avoiding a lock per line.
    let mut output = stdout.lock();
    // `list_places` returns the first failure as a message naming the file and the fix.
    if let Err(message) = list_places(&mut output) {
        // `io::stderr()` gives the diagnostic stream, kept separate from the JSON lines.
        let stderr = io::stderr();
        // `lock()` borrows the diagnostic stream for the one message.
        let mut errors = stderr.lock();
        // Writing the diagnostic may itself fail when stderr is closed; the exit code still reports failure.
        let _ = writeln!(errors, "duplicate-prose: {message}");
        return ExitCode::FAILURE;
    }
    return ExitCode::SUCCESS;
}

/// What:
///     Runs the `embed` step with standard output and standard error.
/// Why:
///     Keeping the stream handling beside the error reporting makes failures plain and keeps the key off stdout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runEmbed(estimate: boolean): number { try { embedPlaces(stdout, estimate); return 0 } catch (error) { stderr.write(...); return 1 } }
/// ```
fn run_embed(estimate: bool) -> ExitCode {
    // `io::stdout()` gives the process's standard output handle.
    let stdout = io::stdout();
    // `lock()` borrows the handle for the command's summary lines.
    let mut output = stdout.lock();
    // `embed_places` prints the estimate and stores missing vectors, returning the first failure.
    if let Err(message) = embed_places(&mut output, estimate) {
        // `io::stderr()` gives the diagnostic stream, kept separate from the summary.
        let stderr = io::stderr();
        // `lock()` borrows the diagnostic stream for the one message.
        let mut errors = stderr.lock();
        // Writing the diagnostic may itself fail when stderr is closed; the exit code still reports failure.
        let _ = writeln!(errors, "duplicate-prose: {message}");
        return ExitCode::FAILURE;
    }
    return ExitCode::SUCCESS;
}

/// What:
///     Runs the `score` step with standard output and standard error.
/// Why:
///     Keeping the stream handling beside the error reporting makes failures plain and keeps the key off stdout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runScore(estimate: boolean, threads: number, requestsAtOnce: number): number { try { scorePlaces(stdout, estimate, threads, requestsAtOnce); return 0 } catch (error) { stderr.write(...); return 1 } }
/// ```
fn run_score(
    estimate: bool,
    threads: usize,
    requests_at_once: usize,
) -> ExitCode {
    // `io::stdout()` gives the process's standard output handle.
    let stdout = io::stdout();
    // `lock()` borrows the handle for the command's summary lines.
    let mut output = stdout.lock();
    // `score_places` prints the estimate and stores missing rerank scores, returning the first failure.
    if let Err(message) = score_places(&mut output, estimate, threads, requests_at_once) {
        // `io::stderr()` gives the diagnostic stream, kept separate from the summary.
        let stderr = io::stderr();
        // `lock()` borrows the diagnostic stream for the one message.
        let mut errors = stderr.lock();
        // Writing the diagnostic may itself fail when stderr is closed; the exit code still reports failure.
        let _ = writeln!(errors, "duplicate-prose: {message}");
        return ExitCode::FAILURE;
    }
    return ExitCode::SUCCESS;
}

/// What:
///     Runs the `check` step with standard output and standard error.
/// Why:
///     Keeping the stream handling beside the error reporting makes failures plain and keeps stdout clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCheck(base: string, json: boolean, estimate: boolean, threads: number, requestsAtOnce: number): number { try { checkPlaces(stdout, base, json, estimate, threads, requestsAtOnce); return 0 } catch (error) { stderr.write(...); return 1 } }
/// ```
fn run_check(
    base: &str,
    json: bool,
    estimate: bool,
    threads: usize,
    requests_at_once: usize,
) -> ExitCode {
    // `io::stdout()` gives the process's standard output handle.
    let stdout = io::stdout();
    // `lock()` borrows the handle for the whole check.
    let mut output = stdout.lock();
    // `check_places` prints the estimate or shown pairs, returning the first failure.
    if let Err(message) = check_places(&mut output, base, json, estimate, threads, requests_at_once)
    {
        // `io::stderr()` gives the diagnostic stream, kept separate from the check output.
        let stderr = io::stderr();
        // `lock()` borrows the diagnostic stream for the one message.
        let mut errors = stderr.lock();
        // Writing the diagnostic may itself fail when stderr is closed; the exit code still reports failure.
        let _ = writeln!(errors, "duplicate-prose: {message}");
        return ExitCode::FAILURE;
    }
    return ExitCode::SUCCESS;
}

/// What:
///     Runs the `report` command with standard output and standard error.
/// Why:
///     Keeping the stream handling beside the error reporting makes failures plain and keeps stdout clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runReport(from: number, json: boolean, all: boolean, limit: number | undefined, paths: string[]): number { try { reportPlaces(stdout, from, json, all, limit, paths); return 0 } catch (error) { stderr.write(...); return 1 } }
/// ```
fn run_report(
    from: f64,
    json: bool,
    all: bool,
    limit: Option<usize>,
    paths: &[String],
) -> ExitCode {
    // `io::stdout()` gives the process's standard output handle.
    let stdout = io::stdout();
    // `lock()` borrows the handle for the whole report.
    let mut output = stdout.lock();
    // `report_places` prints the report or returns the first failure as a message.
    if let Err(message) = report_places(&mut output, from, json, all, limit, paths) {
        // `io::stderr()` gives the diagnostic stream, kept separate from the report lines.
        let stderr = io::stderr();
        // `lock()` borrows the diagnostic stream for the one message.
        let mut errors = stderr.lock();
        // Writing the diagnostic may itself fail when stderr is closed; the exit code still reports failure.
        let _ = writeln!(errors, "duplicate-prose: {message}");
        return ExitCode::FAILURE;
    }
    return ExitCode::SUCCESS;
}

/// What:
///     The unit controls of the binary crate.
/// Why:
///     They check the command-line shape without building a Git fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // main.test.ts
/// ```
#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
