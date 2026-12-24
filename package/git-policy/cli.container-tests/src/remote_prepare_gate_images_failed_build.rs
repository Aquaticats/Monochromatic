//! What a failed image build of the rented gate says,
//! and where everything it printed is kept.
//!
//! In dependency order:
//! the two file names,
//! the excerpt's sizes,
//! the line test,
//! the excerpt,
//! the file,
//! the message.

/// What:
///     `GateCommandOutcome` is the record of one finished command:
///     its exit status,
///     both printed streams,
///     and whether it was stopped or never ran.
/// Why:
///     The message is made from that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCommandOutcome } from './remote_prepare_gate_command.ts';
/// ```
use crate::remote_prepare_gate_command::GateCommandOutcome;
/// What:
///     `status_text` writes the exit status as digits,
///     or `none` when there is none.
/// Why:
///     Every refusal of the rented gate words a status this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statusText } from './remote_prepare_verification_command.ts';
/// ```
use crate::remote_prepare_verification_command::status_text;
/// What:
///     `Path` is a borrowed file-system path,
///     the read-only sibling of the owned `PathBuf`.
/// Why:
///     The log folder is only read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// The file a failed base image build keeps in the log folder.
pub const BASE_IMAGE_BUILD_LOG: &str = "rented-gate-base-image-build.log";

/// The file a failed test image build keeps in the log folder.
pub const TEST_IMAGE_BUILD_LOG: &str = "rented-gate-test-image-build.log";

/// Every file a failed build can keep,
/// for the call that copies them off the machine.
pub const FAILED_BUILD_LOGS: [&str; 2] = [BASE_IMAGE_BUILD_LOG, TEST_IMAGE_BUILD_LOG];

/// Lines quoted before the first error:
/// the command that was running stands there.
const LINES_BEFORE_THE_ERROR: usize = 5;

/// Lines quoted from the first error on:
/// a compiler's error with its notes,
/// kept short enough that the gate log's quoted tail on the calling computer still holds it.
const LINES_FROM_THE_ERROR: usize = 20;

/// What stands before each quoted line,
/// so that no line of a build reads as a line of the gate.
const QUOTE_MARK: &str = "  | ";

/// What:
///     Whether a line begins an error the way `cargo`,
///     `rustc`,
///     a C compiler or a package manager writes one.
///     The engine's own closing line begins `Error:` with a capital and is not one.
/// Why:
///     The excerpt is taken around the first such line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startsAnError = (line: string): boolean => /^\s*error[:[]|: (fatal )?error:/.test(line);
/// ```
fn starts_an_error(line: &str) -> bool {
    // What:     `trim_start()` answers a view of the line without its leading spaces.
    // Why:      A compiler may indent the line that names an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = line.trimStart();
    // ```
    let trimmed: &str = line.trim_start();
    // Tail expression: the answer is the function's value.
    return trimmed.starts_with("error:")
        || trimmed.starts_with("error[")
        || trimmed.contains(": error:")
        || trimmed.contains(": fatal error:");
}

/// What:
///     The lines from `start` up to `end`,
///     each after the quote mark,
///     as one text.
/// Why:
///     Both excerpts are written this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quoted = (lines: string[]) => lines.map((line) => `  | ${line}`).join('\n');
/// ```
fn quoted(lines: &[&str]) -> String {
    // What:     `String::new()` is an empty owned text;  `mut` lets it grow.
    // Why:      Each line is appended to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    for line in lines {
        text.push('\n');
        text.push_str(QUOTE_MARK);
        text.push_str(line);
    }
    return text;
}

/// What:
///     The part of a failed build's output that says why.
///     Standard error is read first,
///     where a compiler writes,
///     then standard output;
///     the two arrive apart,
///     so which error came first between them is not known.
/// Why:
///     The message has to say why without the whole output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excerptOf(outcome: GateCommandOutcome): string
/// ```
fn excerpt_of(outcome: &GateCommandOutcome) -> String {
    // What:     A fixed list of two pairs: a name and a borrowed view (`&str`) of that stream.
    //           `.as_str()` lends the owned `String`'s bytes without copying them.
    // Why:      The same search runs over both, standard error first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const streams = [['standard error', outcome.stderr], ['standard output', outcome.stdout]];
    // ```
    let streams: [(&str, &str); 2] = [
        ("standard error", outcome.stderr.as_str()),
        ("standard output", outcome.stdout.as_str()),
    ];
    for (name, text) in streams {
        // What:     `.lines().collect()` splits the text at its line ends into a growable list
        //           (`Vec`) of views into the text.
        // Why:      The excerpt is chosen by line numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = text.split('\n');
        // ```
        let lines: Vec<&str> = text.lines().collect();
        // What:     `.iter().position(...)` answers `Some(index)` for the first line the closure accepts,
        //           else `None`;  `.copied()` hands each line on as it is rather than as a reference to it,
        //           and `if let` opens the `Some`.
        // Why:      Find where the first error stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = lines.findIndex(startsAnError);
        // ```
        if let Some(at) = lines.iter().copied().position(starts_an_error) {
            // `saturating_sub` stops at zero where plain subtraction would fail.
            let start: usize = at.saturating_sub(LINES_BEFORE_THE_ERROR);
            let end: usize = lines.len().min(at + LINES_FROM_THE_ERROR);
            // What:     `&lines[start..end]` lends that stretch of the list without copying it.
            // Why:      Only those lines are quoted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lines.slice(start, end)
            // ```
            return format!(
                "The first error it printed on {name}, with the lines around it:{}",
                quoted(&lines[start..end])
            );
        }
    }
    for (name, text) in streams {
        let lines: Vec<&str> = text.lines().collect();
        if !lines.is_empty() {
            let start: usize = lines
                .len()
                .saturating_sub(LINES_BEFORE_THE_ERROR + LINES_FROM_THE_ERROR);
            return format!(
                "No line that begins an error was found; the last lines it printed on {name}:{}",
                quoted(&lines[start..])
            );
        }
    }
    // What:     `String::from` copies the fixed text into an owned `String`.
    // Why:      The function's answer is an owned text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'It printed nothing.';
    // ```
    return String::from("It printed nothing.");
}

/// What:
///     Writes both streams whole into the named file of the log folder,
///     and answers the sentence that says where they stand.
///     When the file cannot be written the sentence holds the whole output itself.
/// Why:
///     Nothing a failed build printed is dropped.
///     A lost write is reported by the call that writes,
///     and the file is copied off the machine in minutes,
///     so no `fsync` is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keep(outcome: GateCommandOutcome, logFolder: string, logName: string): string
/// ```
fn keep(
    outcome: &GateCommandOutcome,
    log_folder: &Path,
    log_name: &str,
) -> String {
    // What:     `format!` builds an owned text with the values put into the braces.
    // Why:      One file holds both streams, each under its own heading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whole = `==== standard error ====\n${stderr}\n==== standard output ====\n${stdout}`;
    // ```
    let whole: String = format!(
        "==== standard error ====\n{}\n==== standard output ====\n{}",
        outcome.stderr, outcome.stdout
    );
    let path = log_folder.join(log_name);
    // What:     `std::io::Result<()>` is `Ok(())` or `Err(error)`, with nothing else to carry;
    //           `mut` lets the write's answer replace the folder's,
    //           and `&path` and `whole.as_bytes()` lend the path and the text's bytes.
    // Why:      One `match` answers for both steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(logFolder, { recursive: true }); writeFileSync(path, whole); } catch (error) { ... }
    // ```
    let mut written: std::io::Result<()> = std::fs::create_dir_all(log_folder);
    if written.is_ok() {
        written = std::fs::write(&path, whole.as_bytes());
    }
    // What:     `match` picks the arm for success or failure;  `path.display()` makes a path printable.
    // Why:      A failure must not lose the output, so it travels in the message instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error === undefined ? `... in ${path}` : `... ${whole}`;
    // ```
    return match written {
        Ok(()) => format!("The whole output of the build is in {}", path.display()),
        Err(error) => format!(
            "The whole output of the build could not be kept in {} ({error}); it follows.\n{whole}",
            path.display()
        ),
    };
}

/// What:
///     The message of a build that did not succeed:
///     the stage,
///     the command's status,
///     the lines around the first error and where the whole output stands.
///     A build stopped at its bound,
///     or one that could not be started,
///     handed back no output,
///     so its message says that and no file is written.
/// Why:
///     The person who started the gate reads why without going onto the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedBuildMessage(stage, outcome, deadlineMilliseconds, logFolder, logName): string
/// ```
pub(crate) fn failed_build_message(
    stage: &str,
    outcome: &GateCommandOutcome,
    deadline_milliseconds: u64,
    log_folder: &Path,
    log_name: &str,
) -> String {
    if outcome.timed_out {
        return format!(
            "podman build in stage {stage} was still running after {deadline_milliseconds} ms, the bound it is given, so it and everything it started were stopped. Nothing it printed reached the gate."
        );
    }
    // What:     `outcome.problem.as_deref()` views the optional owned text as an optional borrowed one;
    //           `if let Some(problem)` runs only when there is one.
    // Why:      A command that never ran has no status and printed nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.problem !== undefined) return ...;
    // ```
    if let Some(problem) = outcome.problem.as_deref() {
        return format!("podman build in stage {stage} could not be run: {problem}");
    }
    return format!(
        "podman build failed (status {}, signal none) in stage {stage}. {}\n{}",
        status_text(outcome),
        excerpt_of(outcome),
        keep(outcome, log_folder, log_name)
    );
}
