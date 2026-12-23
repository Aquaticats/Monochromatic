//! What:
//!  The ending of a guest step command:
//!  the command as a refusal names it,
//!  the kept copy of a failed step's output and its last lines,
//!  and the refusal a failed or overdue step earns.
//! Why:
//!  A step's own log is opened again by the next call of the same task,
//!  so a failed call keeps its whole output beside it and quotes its last
//!  non-empty lines in the refusal a person reads.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { stepTextOf, keepTheFailedStepsOutput, failedStepRefusal } from './mvm-guest-step-command-the-step-ending.ts';
//! ```

/// Import the POSIX join helper so the kept failed log path is built the captured way.
use crate::guest_script_host_paths::join_posix;
/// Import the guest driver refusal type that a failed or overdue step answers.
use crate::guest_script_refusal::GuestScriptRefusal;
/// Import the JavaScript-compatible trimmer so quoted output lines match what `trim()` left.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;
/// Import `OpenOptions` to open the kept failed-step log file for writing.
use std::fs::OpenOptions;
/// Import the standard I/O module whose error type a failed log write returns.
use std::io;
/// Import the `Write` trait:
/// the kept failed output is written through its `write_all` method.
use std::io::Write;
/// Import the Unix extension that sets the kept log's owner-only mode when it is created.
use std::os::unix::fs::OpenOptionsExt;

/// The status a command that ended without exiting reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_EXIT_STATUS = -1;
/// ```
pub const NO_EXIT_STATUS: i32 = -1;

/// The owner-only mode a kept failed log has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_FILE_MODE = 0o600;
/// ```
pub const KEPT_FAILED_LOG_MODE: u32 = 0o600;

/// How many of a run's last non-empty lines a refusal quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quotedLineCount = 10;
/// ```
const QUOTED_LINE_COUNT: usize = 10;

/// The suffix a failed step's kept log carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILED_STEP_LOG_SUFFIX = '.failed';
/// ```
const FAILED_STEP_LOG_SUFFIX: &str = ".failed";

/// The program and its arguments as a refusal spells them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepTextOf({ program, argumentWords }): string {
///   return `${program} ${argumentWords.join(' ')}`;
/// }
/// ```
pub fn step_text_of(
    program: &str,
    argument_words: &[String],
) -> String {
    return format!("{program} {}", argument_words.join(" "));
}

/// The refusal of a step that outran its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${step} was still running after ${timeoutMilliseconds} ms, the bound it is given, so it and everything it started were stopped.`;
/// ```
pub fn timeout_refusal(
    step: &str,
    timeout_milliseconds: i64,
) -> String {
    return format!(
        "{step} was still running after {timeout_milliseconds} ms, the bound it is given, so it and everything it started were stopped."
    );
}

/// The last non-empty lines of text,
/// trimmed with JavaScript's rules.
///
/// This helper mirrors `lastLines` of `native-release-host-control-requirements.ts`;
/// bind it to that module's port when it lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.split('\n')
///   .filter((line) => line.trim() !== '')
///   .slice(-10)
///   .map((line) => line.trim());
/// ```
pub fn last_lines(output: &str) -> Vec<String> {
    let mut kept: Vec<&str> = Vec::new();
    for line in output.split('\n') {
        if !trim_javascript(line).is_empty() {
            kept.push(line);
        }
    }
    let start: usize = kept.len().saturating_sub(QUOTED_LINE_COUNT);
    let mut lines: Vec<String> = Vec::new();
    for line in &kept[start..] {
        lines.push(String::from(trim_javascript(line)));
    }
    return lines;
}

/// Where a failed step's output is kept,
/// beside its own log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(logDirectory, `${log}.failed`);
/// ```
pub fn failed_step_log_path(
    log_directory: &str,
    log: &str,
) -> String {
    return join_posix(&[
        log_directory.to_owned(),
        format!("{log}{FAILED_STEP_LOG_SUFFIX}"),
    ]);
}

/// One step command a guest driver runs with its own log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface StepRequest { logDirectory: string; program: string; argumentWords: readonly string[]; log: string; timeoutMilliseconds: number }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestStepCommandRequest {
    /// The folder the step's logs live in.
    pub log_directory: String,
    /// The program to run.
    pub program: String,
    /// Its argument words,
    /// each passed whole.
    pub argument_words: Vec<String>,
    /// The log's name inside the log directory.
    pub log: String,
    /// How long it may run.
    pub timeout_milliseconds: i64,
}

/// One quiet step command whose output a run does not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface QuietRequest { program: string; argumentWords: readonly string[]; timeoutMilliseconds: number }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestQuietCommandRequest {
    /// The program to run.
    pub program: String,
    /// Its argument words,
    /// each passed whole.
    pub argument_words: Vec<String>,
    /// How long it may run.
    pub timeout_milliseconds: i64,
}

/// One host query run without a log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface HostRequest { program: string; args: readonly string[]; timeoutMilliseconds: number }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestHostCommandRequest {
    /// The program to run.
    pub program: String,
    /// Its arguments,
    /// each passed whole.
    pub args: Vec<String>,
    /// How long it may run.
    pub timeout_milliseconds: i64,
}

/// What one host query printed and how it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface HostAnswer { status: number; stdout: string }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestHostCommandAnswer {
    /// The exit status,
    /// or minus one when it never ran to an exit.
    pub status: i32,
    /// What it printed on standard output.
    pub stdout: String,
}

/// Run one required step command and refuse with the command and the kept output of a failed call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runRequiredStepCommand(input): Promise<void> {
///   const status = await runStepCommand(input);
///   if (status !== 0) throw new GuestDriverError(failedStepRefusal({ step: stepTextOf(input), status, log, failed: await keepTheFailedStepsOutput(input) }));
/// }
/// ```
pub fn run_required_step_command<Run>(
    log_directory: &str,
    program: &str,
    argument_words: &[String],
    log: &str,
    timeout_milliseconds: i64,
    mut run: Run,
) -> Result<(), GuestScriptRefusal>
where
    Run: FnMut(&GuestStepCommandRequest) -> Result<i32, GuestScriptRefusal>,
{
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: log_directory.to_owned(),
        program: program.to_owned(),
        argument_words: argument_words.to_vec(),
        log: log.to_owned(),
        timeout_milliseconds,
    };
    let status: i32 = run(&request)?;
    if status == 0 {
        return Ok(());
    }
    let failed: FailedStepRecord = keep_the_failed_steps_output(log_directory, log)
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    let step: String = step_text_of(program, argument_words);
    let message: String = failed_step_refusal(&step, status, log, &failed);
    return Err(GuestScriptRefusal::guest_driver(message));
}

/// What a failed step's own log is kept as,
/// and the last lines it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface FailedStepRecord { kept: string; tail: readonly string[] }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedStepRecord {
    /// The path the failed call's whole output was kept under.
    pub kept: String,
    /// The last non-empty trimmed lines the failed command wrote.
    pub tail: Vec<String>,
}

/// Keep one failed step's whole output beside the log it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function keepTheFailedStepsOutput({ logDirectory, log }): Promise<FailedStepRecord> {
///   const written = await readFile(join(logDirectory, log), 'utf8');
///   const kept = join(logDirectory, `${log}.failed`);
///   await writeFile(kept, written, { mode: 0o600 });
///   return { kept, tail: lastLines(written) };
/// }
/// ```
pub fn keep_the_failed_steps_output(
    log_directory: &str,
    log: &str,
) -> io::Result<FailedStepRecord> {
    let log_path: String = join_posix(&[log_directory.to_owned(), log.to_owned()]);
    let bytes: Vec<u8> = std::fs::read(log_path)?;
    let written: String = String::from_utf8_lossy(&bytes).into_owned();
    let kept: String = failed_step_log_path(log_directory, log);
    let mut file: std::fs::File = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(KEPT_FAILED_LOG_MODE)
        .open(&kept)?;
    file.write_all(written.as_bytes())?;
    return Ok(FailedStepRecord {
        kept,
        tail: last_lines(written.as_str()),
    });
}

/// The refusal one failed step command is reported with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedStepRefusal({ step, status, log, failed }): string
/// ```
pub fn failed_step_refusal(
    step: &str,
    status: i32,
    log: &str,
    failed: &FailedStepRecord,
) -> String {
    if failed.tail.is_empty() {
        return format!(
            "{step} exited {status} and wrote nothing; what it wrote is kept in {}",
            failed.kept
        );
    }
    let mut lines: Vec<String> = vec![format!(
        "{step} exited {status}, and the last lines it wrote are:"
    )];
    lines.extend(failed.tail.iter().cloned());
    lines.push(format!(
        "its whole output is kept in {}, which a later call cannot write over;",
        failed.kept
    ));
    lines.push(format!(
        "{log} holds this call's output alone, and the next call of this task opens it again"
    ));
    return lines.join("\n");
}

/// Sidecar tests for the guest step ending helpers.
#[cfg(test)]
#[path = "guest_script_step_ending_tests.rs"]
mod tests;
