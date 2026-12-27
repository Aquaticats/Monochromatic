//! The one way this program runs another:
//! with no input,
//! its output kept in files,
//! waited for within a bound.

/// What:
/// `use std::process::{Command, Output, Stdio};` imports the builder of a child process,
/// what it ended with,
/// and where its streams lead.
/// Why:
/// Every call here builds one child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};

/// What:
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// Every call is waited for within one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;` imports two anonymous files that collect what a child writes.
/// Why:
/// A program that `podman` leaves behind cannot keep the read waiting,
/// as it could on a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child.stdout collected into a file
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;

/// What:
/// `use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;` imports the trait that gives a command the start which tries again when the kernel is short of processes.
/// Why:
/// A full process table passes,
/// and a pass should not fail on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnRetrying } from 'starting-and-watching';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;

/// What:
/// `use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;` imports the wait for a child that ends at a bound and kills it there.
/// Why:
/// No `podman` call may wait without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.race([child.exited, sleep(limit)])
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;

/// What:
/// `use super::INSPECT_LIMIT;` imports how long a short question may take.
/// Why:
/// The two questions asked before a pass are short ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { INSPECT_LIMIT } from '../podman_real.ts';
/// ```
use super::INSPECT_LIMIT;

/// What:
///     `fn output_of(program, arguments, limit) -> Result<Output, String>` runs the program with no input,
///     keeps all it
///     writes in two anonymous files and answers how it ended.
///     `Err` is the failure side of `Result` and holds a sentence.
/// Why:
///     The whole output is read,
///     because a list cut short would not parse and nothing would ever be removed.
///     At `limit` the child is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputOf(program: string, args: string[], limit: number): Output // throws
/// ```
pub(super) fn output_of(
    program: &std::path::Path,
    arguments: &[&str],
    limit: Duration,
) -> Result<Output, String> {
    // What: `format!` builds the call as a person would type it.
    // Why: a failure names the call it is about.
    let what: String = format!("podman {}", arguments.join(" "));
    let mut command: Command = Command::new(program);
    command.args(arguments);
    return collected(command, &what, limit);
}

/// What:
///     `run_program` runs any program by its name with the arguments given,
///     under the same bound and with the same empty input as a call of `podman`.
///     `&str` is borrowed text.
/// Why:
///     The automatic service asks the user manager this way when it takes the old installed units away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProgram(program: string, args: string[], limit: number): Output // throws
/// ```
pub fn run_program(
    program: &str,
    arguments: &[&str],
    limit: Duration,
) -> Result<Output, String> {
    let what: String = format!("{program} {}", arguments.join(" "));
    let mut command: Command = Command::new(program);
    command.args(arguments);
    return collected(command, &what, limit);
}

/// What:
///     `collected` runs a built command with no input,
///     keeps all it writes and waits at most `limit`.
///     `mut command: Command` takes the command over and may change it.
/// Why:
///     The calls of `podman` and the one of `git` are bounded the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collected(command: Command, what: string, limit: number): Output // throws
/// ```
fn collected(
    mut command: Command,
    what: &str,
    limit: Duration,
) -> Result<Output, String> {
    // What: `.map_err(..)` turns an error into its text and `?` returns it at once.
    // Why: every failure here is reported as a sentence.
    let capture: Capture = Capture::new().map_err(|error| return format!("{what}: {error}"))?;
    let (standard_output, standard_error) = capture
        .stdio()
        .map_err(|error| return format!("{what}: {error}"))?;
    // What: `Stdio::null()` gives the child an input that is at its end from the start.
    // Why: a pass started by a timer has no terminal, and no call may wait for one.
    let child = command
        .stdin(Stdio::null())
        .stdout(standard_output)
        .stderr(standard_error)
        .spawn_retrying()
        .map_err(|error| return format!("{what}: {error}"))?;
    let status = match wait_within(child, limit) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
            return Err(format!(
                "{what} did not finish within {} s",
                limit.as_secs()
            ));
        }
        Err(error) => return Err(format!("{what}: {error}")),
    };
    // What: `usize::MAX` as the limit of the snapshot is every byte the child wrote.
    // Why: see this function's own reason.
    let captured = capture.snapshot(usize::MAX);
    return Ok(Output {
        status,
        stdout: captured.stdout,
        stderr: captured.stderr,
    });
}

/// What:
/// `fn run(arguments: &[&str], limit: Duration) -> Result<String, String>` runs `podman` with a deadline and returns standard output.
/// Why:
/// Every Podman call goes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(args: string[], limit: number): string  // throws
/// ```
pub(crate) fn run(
    program: &std::path::Path,
    arguments: &[&str],
    limit: Duration,
) -> Result<String, String> {
    let output: Output = output_of(program, arguments, limit)?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).to_string());
    }
    return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
}

/// What:
///     `why_podman_cannot_be_used` runs `podman info` and answers why it failed,
///     or nothing.
/// Why:
///     A missing `podman` and one that refuses are said once,
///     before any list is asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyPodmanCannotBeUsed(program: string): string | undefined
/// ```
pub fn why_podman_cannot_be_used(program: &std::path::Path) -> Option<String> {
    return run(
        program,
        &["info", "--format", "{{.Store.GraphRoot}}"],
        INSPECT_LIMIT,
    )
    .err();
}

/// What:
///     `repository_of` is the main checkout of the repository a folder lies in:
///     the parent of the Git directory all its
///     worktrees share,
///     which `git rev-parse --git-common-dir` names.
///     `?` returns a failed call's sentence at once.
/// Why:
///     The words of the current sources are read from the main checkout,
///     from whichever worktree a pass is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryOf(folder: string): string // throws
/// ```
pub fn repository_of(folder: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let mut command: Command = Command::new("git");
    command
        .arg("-C")
        .arg(folder)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    let output: Output = collected(command, "git rev-parse", INSPECT_LIMIT)?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let shared: std::path::PathBuf =
        std::path::PathBuf::from(String::from_utf8_lossy(&output.stdout).trim_end_matches('\n'));
    return match shared.parent() {
        Some(found) => Ok(found.to_path_buf()),
        None => Err(String::from("git named no directory")),
    };
}
