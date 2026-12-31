//! What:
//!  Asking Git for one checkout's common Git directory through a bounded child process.
//! Why:
//!  The install reads the commit timing record beside that directory,
//!  which a linked worktree shares with the repository it belongs to rather than holding itself.
//!  Captured from `gitCommonDirectory` in `package/git-policy/cli/bin/native-install-steps.ts`,
//!  running through `runGateCommandOrThrow` in `package/git-policy/cli/bin/native-gate-run.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export async function gitCommonDirectory({ repository }: { repository: string }): Promise<string>
//! ```

/// Import the standard process builder that the watch library starts on the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // execFile(program, args, options) builds the child command.
/// ```
use std::process::Command;
/// Import the deadline type for one bounded query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // timeout: deadlineMilliseconds
/// ```
use std::time::Duration;
/// Import the shared refusal type returned by a failed or timed-out query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeGateError(...)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import JavaScript-compatible trimming for Git's answer and the last-line refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // .trim()
/// ```
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import the watch library's bounded captured child run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runGateCommandOrThrow(...)
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// What:
///  `GIT_DEADLINE_MILLISECONDS` is the captured ten-minute bound for one Git query of a gate command.
/// Why:
///  The captured gate commands give every Git step this bound so none waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gitDeadlineMilliseconds = 600_000;
/// ```
pub const GIT_DEADLINE_MILLISECONDS: u64 = 600_000;

/// What:
///  `GIT_PROGRAM` is the Git program name found on `PATH`.
/// Why:
///  The captured rule names plain `git`,
///  never an absolute binary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gitProgram = 'git';
/// ```
pub const GIT_PROGRAM: &str = "git";

/// What:
///  `STEP_NAME` is the captured first-argument step name for a refusal from this query.
/// Why:
///  `runGateCommandOrThrow` names a command by its program and first argument,
///  here `git -C`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = stepNameOf({ program: 'git', args: ['-C', repository, ...] });
/// ```
const STEP_NAME: &str = "git -C";

/// What:
///  `PROMPTLESS_GIT_SETTINGS` are the two variables that keep a Git query from asking for a password.
/// Why:
///  A prompt would hold the install open with no terminal to answer it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const promptlessGitSettings = { GIT_ASKPASS: '', GIT_TERMINAL_PROMPT: '0' };
/// ```
const PROMPTLESS_GIT_SETTINGS: [(&str, &str); 2] =
    [("GIT_ASKPASS", ""), ("GIT_TERMINAL_PROMPT", "0")];

/// What:
///  `last_lines` returns the last ten non-blank lines of a failed command's output,
///  trimmed.
/// Why:
///  The captured refusal quotes the command's last lines in one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastLines(output: string): readonly string[] {
///   const quotedLineCount = 10;
///   return output.split('\n').filter(line => line.trim() !== '').slice(-quotedLineCount).map(line => line.trim());
/// }
/// ```
fn last_lines(output: &str) -> Vec<String> {
    // What:
    //  `kept` owns a `Vec<String>` (sibling `Vec<&str>` borrows from the temporary combined output).
    // Why:
    //  The caller joins these trimmed lines after the function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string[] = [];
    // ```
    let mut kept: Vec<String> = Vec::new();
    // What:
    //  `.split('\n')` visits every segment of the combined output.
    // Why:
    //  Empty lines are dropped before taking the last ten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of output.split('\n')) { ... }
    // ```
    for line in output.split('\n') {
        // What: `trimmed` borrows the line with ECMAScript whitespace removed.
        // Why:
        //  Both the blank filter and the quoted text use the same trim.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = javascript_trimmed(line);
        // What: A blank trimmed line is skipped.
        // Why:
        //  The captured refusal does not quote blank output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (trimmed !== '') kept.push(trimmed);
        // ```
        if !trimmed.is_empty() {
            // What: `.to_owned()` copies the trimmed text into the owned vector.
            // Why:
            //  The joined refusal owns its lines.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kept.push(trimmed);
            // ```
            kept.push(trimmed.to_owned());
        }
    }
    // What:
    //  `start` is the index where the last ten lines begin, or zero when fewer exist.
    // Why:
    //  The captured slice keeps only the last ten lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = Math.max(0, kept.length - 10);
    // ```
    let start: usize = kept.len().saturating_sub(10);
    // What:
    //  `kept.split_off(start)` moves indices from `start` onward into a new owned `Vec<String>`.
    // Why:
    //  This returns the captured last ten lines without cloning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept.slice(-10);
    // ```
    return kept.split_off(start);
}

/// What:
///  `refusal_for_status` builds the captured refusal when Git exited fresh with a nonzero status.
/// Why:
///  The install reports the step,
///  its status and the last lines it printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeGateError(`${step} failed with status ${status} and said: ${lastLines(stderr + '\n' + stdout).join(' | ')}`);
/// ```
fn refusal_for_status(
    status: Option<i32>,
    stdout_text: &str,
    stderr_text: &str,
) -> InstallationGateError {
    // What:
    //  `status_number` is the captured exit status, or `-1` when the child ended without one.
    // Why:
    //  `runGateCommand`'s `statusFieldOf` records minus one when no status field exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const statusNumber = status ?? -1;
    // ```
    let status_number: i32 = match status {
        Some(code) => code,
        None => -1,
    };
    // What:
    //  `combined` owns stderr then a newline then stdout, in the captured order.
    // Why:
    //  The refusal quotes the failed command's last lines from both streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = `${stderr}\n${stdout}`;
    // ```
    let combined: String = format!("{stderr_text}\n{stdout_text}");
    // What:
    //  `quoted` joins the last trimmed lines with `" | "`.
    // Why:
    //  The captured refusal puts all quoted lines on one sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = lastLines(combined).join(' | ');
    // ```
    let quoted: String = last_lines(combined.as_str()).join(" | ");
    // What:
    //  `InstallationGateError::new` wraps the exact refusal sentence in the error type.
    // Why:
    //  The caller reports the named step and output as one NativeGateError sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new NativeGateError(`${STEP_NAME} failed with status ${statusNumber} and said: ${quoted}`);
    // ```
    return InstallationGateError::new(format!(
        "{STEP_NAME} failed with status {status_number} and said: {quoted}"
    ));
}

/// What:
///  `git_common_directory_within` queries one checkout using an explicit environment and deadline.
/// Why:
///  Tests and callers isolate the child's environment without changing the process's own facts,
///  and the watch library enforces the bound and cleanup contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function gitCommonDirectoryWithin({ repository, environment, deadlineMilliseconds }) { ... }
/// ```
pub fn git_common_directory_within(
    repository: &str,
    environment: &[(String, String)],
    deadline: Duration,
) -> Result<String, InstallationGateError> {
    // What:
    //  `command` builds the child command with no shell.
    // Why:
    //  Each argument is passed whole and the watch library starts the child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = execFile('git', ['-C', repository, 'rev-parse', '--path-format=absolute', '--git-common-dir'], options);
    // ```
    let mut command: Command = Command::new(GIT_PROGRAM);
    // What:
    //  The argument array names the checkout and asks for the absolute common Git directory.
    // Why:
    //  The install needs the absolute directory where the timing record sits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args: ['-C', repository, 'rev-parse', '--path-format=absolute', '--git-common-dir']
    // ```
    command.args([
        "-C",
        repository,
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ]);
    // What: `.env_clear()` removes the parent's environment so only explicit pairs reach the child.
    // Why:
    //  A threaded control cannot change process-wide variables, and each query states its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // env: environment
    // ```
    command.env_clear();
    // What:
    //  `for` adds each explicit environment pair to the child command.
    // Why:
    //  The caller states the child's environment instead of sharing process state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of Object.entries(environment)) command.env(name, value);
    // ```
    for (name, value) in environment {
        // What: `.env(name, value)` sets one variable for the child only.
        // Why:
        //  The variable belongs to the started program, not this process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env(name, value);
        // ```
        command.env(name, value);
    }
    // What:
    //  `for` adds the two captured promptless Git settings after the caller's pairs.
    // Why:
    //  The captured caller overlays these settings so no query waits on a password prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // environment: { ...environment, ...promptlessGitSettings }
    // ```
    for (name, value) in PROMPTLESS_GIT_SETTINGS {
        // What: `.env(name, value)` overlays one promptless setting on the child.
        // Why:
        //  The captured settings always win over the caller's environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env(name, value);
        // ```
        command.env(name, value);
    }
    // What:
    //  `output` runs the command to its end or the deadline through the watch library.
    // Why:
    //  The watch library starts, captures and ends the child without blocking a runtime task.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await commandOutputOfWithin(command, deadline);
    // ```
    let output: std::process::Output = match output_of_within_bound(&mut command, deadline) {
        Ok(completed) => completed,
        Err(error) => {
            // What:
            //  `TimedOut` means the captured deadline stopped the child before it answered.
            // Why:
            //  The captured refusal names the bound and never the command's silence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (outcome.timedOut) throw new NativeGateError(`${step} was still running after ${deadlineMs} ms, the bound it is given, so it was stopped and told nothing.`);
            // ```
            if error.kind() == std::io::ErrorKind::TimedOut {
                // What: `deadline.as_millis()` renders the whole millisecond bound for the sentence.
                // Why:
                //  The captured message states the exact bound in milliseconds.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const deadlineMilliseconds = String(deadlineMs);
                // ```
                let deadline_milliseconds: u128 = deadline.as_millis();
                // What:
                //  `Err(InstallationGateError::new(...))` returns the captured timeout refusal.
                // Why:
                //  A stopped query never reports silence as the command's answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new NativeGateError(`${STEP_NAME} was still running after ${deadlineMilliseconds} ms, the bound it is given, so it was stopped and told nothing.`);
                // ```
                return Err(InstallationGateError::new(format!(
                    "{STEP_NAME} was still running after {deadline_milliseconds} ms, the bound it is given, so it was stopped and told nothing."
                )));
            }
            // What:
            //  Any other start or await error is the captured could-not-be-run refusal.
            // Why:
            //  A refused start is reported as a problem rather than as an exit status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`${STEP_NAME} could not be run: ${outcome.problem}`);
            // ```
            return Err(InstallationGateError::new(format!(
                "{STEP_NAME} could not be run: {error}"
            )));
        }
    };
    // What: `output.status.success()` tests for a zero exit status.
    // Why:
    //  Only a zero exit lets the trimmed stdout answer the common directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.status !== 0) throw ...;
    // ```
    if !output.status.success() {
        // What:
        //  `String::from_utf8_lossy` decodes each captured stream into text,
        //  replacing invalid bytes as Node's UTF-8 decoder does.
        // Why:
        //  The refusal quotes what the failed child printed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stdoutText = output.stdout.toString('utf8');
        // ```
        let stdout_text: std::borrow::Cow<'_, str> =
            String::from_utf8_lossy(output.stdout.as_slice());
        // What: `stderr_text` decodes the captured standard error stream.
        // Why:  Git's refusal is usually on standard error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stderrText = output.stderr.toString('utf8');
        // ```
        let stderr_text: std::borrow::Cow<'_, str> =
            String::from_utf8_lossy(output.stderr.as_slice());
        // What:
        //  `refusal_for_status` builds the captured failed-command sentence and wraps it in `Err`.
        // Why:
        //  The caller reports status and quoted lines as one NativeGateError.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw refusalForStatus(output.status.code, stdoutText, stderrText);
        // ```
        return Err(refusal_for_status(
            output.status.code(),
            stdout_text.as_ref(),
            stderr_text.as_ref(),
        ));
    }
    // What:
    //  `decoded` decodes the successful standard output stream as UTF-8 text.
    // Why:
    //  Git printed the common directory on standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded = output.stdout.toString('utf8');
    // ```
    let decoded: std::borrow::Cow<'_, str> = String::from_utf8_lossy(output.stdout.as_slice());
    // What:
    //  `javascript_trimmed` borrows the decoded text without surrounding ECMAScript whitespace.
    // Why:
    //  The captured function returns the trimmed stdout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stdout.trim();
    // ```
    let trimmed: &str = javascript_trimmed(decoded.as_ref());
    // What: `.to_owned()` copies the trimmed directory into an owned `String`.
    // Why:
    //  The decoded buffer is dropped before the caller uses the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trimmed;
    // ```
    return Ok(trimmed.to_owned());
}

/// What:
///  `git_common_directory` queries one checkout with this process's environment and the captured Git bound.
/// Why:
///  The install asks a checkout for its common Git directory without naming its own deadline or environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function gitCommonDirectory({ repository }: { repository: string }): Promise<string>
/// ```
pub fn git_common_directory(repository: &str) -> Result<String, InstallationGateError> {
    // What:
    //  `environment` collects the process environment into owned `String` pairs.
    // Why:
    //  The captured function overlays the current process environment before starting Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // environment: { ...process.env, ...promptlessGitSettings }
    // ```
    let environment: Vec<(String, String)> = std::env::vars().collect();
    // What:
    //  `Duration::from_millis` turns the captured constant into a deadline.
    // Why:
    //  The query is bounded by the captured ten-minute ceiling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Duration.fromMillis(gitDeadlineMilliseconds);
    // ```
    let deadline: Duration = Duration::from_millis(GIT_DEADLINE_MILLISECONDS);
    // What:
    //  `git_common_directory_within` returns the trimmed answer or the captured refusal.
    // Why:
    //  One implementation serves both callers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await gitCommonDirectoryWithin({ repository, environment, deadline });
    // ```
    return git_common_directory_within(repository, environment.as_slice(), deadline);
}
