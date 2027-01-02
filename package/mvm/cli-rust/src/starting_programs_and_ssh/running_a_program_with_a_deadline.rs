//! What:
//!     Reads a program command from its environment variable,
//!     and runs one program with its words,
//!     optional environment entries and optional deadline.
//! Why:
//!     Beam's,
//!     Podman's and libvirt's listings each start one configured program with today's words and limit,
//!     and keeping that in one file keeps their answers and failure cases alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/spawn.ts and libvirt-tools.ts: parseToolCommand and spawn.
//! ```

/// Import the JSON value type that parses a configured command.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed `Vec<String>`,
/// which refuses every other shape with its own error message.
/// Why:
///     Today's parser accepts only a JSON array of non-empty strings and hands every other value to today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder and truth of the command.
///     Its sibling is this process's own value,
/// which a compatibility path still builds.
/// Why:
///     A started program gets the caller's environment and working folder,
/// not this process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the file type that gives one program standard input from a file.
/// What:
///     `std::fs::File` is an open handle to one file,
/// borrowed from the kernel by descriptor number.
///     Its sibling `std::io::Stdin` is this process's own standard input,
/// which a child cannot open through `/dev/fd/0` after it is replaced.
/// Why:
///     The SSH call's message file is that file,
/// opened and then unlinked so no name stays on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// Import the standard-input kind.
/// What:
///     `Stdio::null` gives a child an empty standard input,
///     `Stdio::piped` opens a pipe for caller text,
///     and `Stdio::from(File)` names an already open file.
///     Their sibling `Stdio::inherit` shares this process's input.
/// Why:
///     A tool without input gets an empty one,
/// an SSH call writes its script to a pipe,
/// and the SSH message file is an already open file its child opens as `/dev/fd/0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn(..., { stdio: ['ignore', 'pipe', 'pipe'] }).
/// ```
use std::process::Stdio;

/// Import the completed child's output type.
/// What:
///     `Output` holds a finished child's exit status and both output streams.
///     Its sibling `Child` is a still-running process.
/// Why:
///     One answer carries these fields to each listing's reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: { status, stdout, stderr } from child_process.
/// ```
use std::process::Output;

/// Import the span type that names a deadline.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     A listing may run at most its configured number of milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(60_000).
/// ```
use std::time::Duration;

/// Import the process-tree reader and killer used at the deadline.
/// What:
///     `descendants_of_read` lists the processes below a child before it dies,
///     and `kill_members` signals each through the descriptor that proves its identity.
///     Their sibling is killing only the child itself.
/// Why:
///     A deadline ends everything the program started,
/// not only the program itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = descendantsOf(child.pid); for (const member of tree) member.kill('SIGKILL');
/// ```
use monochromatic_starting_and_watching_programs::{
    the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::descendants_of_read,
    watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::kill_members,
};
/// Import safe signalling of one process and the process id type.
/// What:
///     `Pid`,
///     `Signal::KILL` and `kill_process` end one process by its number.
///     Their sibling is `kill_process_group` for a whole group.
/// Why:
///     The child stays in this program's own process group,
///     so Ctrl-C at the terminal reaches it too,
///     and a deadline therefore ends it by its own number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(child.pid, 'SIGKILL');
/// ```
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Import the async writer that hands standard input to the child whole.
/// What:
///     `AsyncWriteExt::write_all` writes every input byte before closing the pipe.
///     Its sibling `write` may write only part.
/// Why:
///     A PowerShell script on standard input must arrive whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.stdin.write(input); child.stdin.end();
/// ```
use tokio::io::AsyncWriteExt as _;
/// Import the process builder that can be given up at a deadline.
/// What:
///     tokio's `Command` starts a program whose `output` is awaited.
///     Its sibling `std::process::Command` blocks until the program ends and knows no deadline.
/// Why:
///     Linux,
/// macOS and Windows give this one call the same meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use tokio::process::Command;

/// What one program run answered.
/// What:
///     `ProgramAnswer` holds the exit status when the program ended by itself,
///     both streams and whether the deadline ended it.
///     Its sibling is the TypeScript answer types of Beam,
///     Podman and libvirt,
/// which also carry a signal name the listings never read.
/// Why:
///     Every listing words its failures from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean };
/// ```
pub(crate) struct ProgramAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended the program.
    pub(crate) status: Option<i32>,
    /// Everything the program wrote on standard output.
    pub(crate) stdout: String,
    /// Everything the program wrote on standard error.
    pub(crate) stderr: String,
    /// Whether this call's deadline ended the program.
    pub(crate) timed_out: bool,
}

/// Read a configured command from its text value.
/// What:
///     `pub(crate) fn parse_json_command(value: &str) -> Option<(String, Vec<String>)>`
///     answers the parsed JSON array's first word and the rest,
///     or nothing when the text is not a non-empty array of non-empty strings.
///     Its sibling is `command_from_variable`,
/// which supplies a default executable for an unset variable.
/// Why:
///     A malformed variable is handed over to today's precise refusal before the program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseToolCommand(value: string): readonly [string, ...string[]] | undefined { ... }
/// ```
pub(crate) fn parse_json_command(value: &str) -> Option<(String, Vec<String>)> {
    // What: the parsed JSON value, or nothing when the text is not JSON.
    // Why:  a malformed variable is today's refusal to print.
    let parsed: Value = serde_json::from_str(value).ok()?;
    // What: the array elements.
    // Why:  every element must be a non-empty string.
    let elements = parsed.as_array()?;
    if elements.is_empty() {
        return None;
    }
    // What: the array's words collected in order.
    // Why:  the first is the executable and the rest lead its arguments.
    let mut words: Vec<String> = Vec::with_capacity(elements.len());
    for element in elements {
        // What: this element as text, or a hand-over for any other JSON shape.
        // Why:  today's parser accepts only non-empty strings.
        let word: &str = element.as_str()?;
        if word.is_empty() {
            return None;
        }
        words.push(word.to_owned());
    }
    // What: the words split into executable and leading arguments.
    // Why:  Command::new takes only the executable.
    let mut iterator = words.into_iter();
    let executable: String = iterator.next()?;
    let leading: Vec<String> = iterator.collect();
    return Some((executable, leading));
}

/// Read a listing's command from its environment variable.
/// What:
///     `pub(crate) fn command_from_variable(variable: &str, default_executable: &str) -> Option<(String, Vec<String>)>`
///     answers the bare default executable when the variable is unset or empty,
///     or the parsed JSON array's first word and the rest.
///     Its sibling is `parse_json_command`,
///which reads the value without a default.
/// Why:
///     An unset variable means the program name on PATH,
/// and a malformed one is handed over to today's precise refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamCommand(): readonly [string, ...string[]] { const value = process.env.MVM_BEAM_COMMAND ?? ''; return value === '' ? ['beam'] : parseToolCommand(value); }
/// ```
pub(crate) fn command_from_variable(
    variable: &str,
    default_executable: &str,
) -> Option<(String, Vec<String>)> {
    return command_from_variable_for(&WhoAsked::of_this_process(), variable, default_executable);
}

/// Read a listing's command from the environment of who asked.
/// What:
///     `command_from_variable_for` reads one variable from who asked and answers the configured command or the default.
///     Its sibling `command_from_variable` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server read their own commands from their own environments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandFromVariable(who, variable, default_executable) { ... }
/// ```
pub(crate) fn command_from_variable_for(
    who: &WhoAsked,
    variable: &str,
    default_executable: &str,
) -> Option<(String, Vec<String>)> {
    // What: the variable's text value, empty when unset or not UTF-8.
    // Why:  empty means the bare executable name on PATH.
    let value: String = who
        .environment_text(variable)
        .unwrap_or_default()
        .to_owned();
    if value.is_empty() {
        return Some((default_executable.to_owned(), Vec::new()));
    }
    return parse_json_command(value.as_str());
}

/// Declare the helpers that configure a started program for who asked.
#[path = "configuring_a_started_program.rs"]
mod configuring_a_started_program;
/// Export the two helpers that give a started program and a PATH lookup the caller's facts.
pub(crate) use configuring_a_started_program::{
    configure_command_for,
    path_folders_for,
};

/// Build today's missing-program sentence for one configured executable and its remedy.
/// What:
///     `pub(crate) fn missing_program_sentence(executable: &str, remedy: &str) -> String`
///     answers the two lines `ExecutableNotFoundError` builds for a name not found or a path that does not exist,
///     adding the remedy line when it is not empty.
///     Its sibling is `run_program`,
/// which answers the operating system's start error.
/// Why:
///     Beam's and Podman's destroy calls print today's words without starting Node
///     when their configured program cannot start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingProgramSentence(executable: string, remedy: string): string { return (executable.includes('/') ? `The executable ${executable} does not exist, so nothing ran.` : `The executable \`${executable}\` was not found in any directory of PATH, so nothing ran.`) + (remedy === '' ? '' : `\n${remedy}`); }
/// ```
pub(crate) fn missing_program_sentence(
    executable: &str,
    remedy: &str,
) -> String {
    // What: the first line, which names the executable and whether it was a path or a word.
    // Why:  today's error class picks the wording from whether the text holds a slash.
    let first_line: String = if executable.contains('/') {
        format!("The executable {executable} does not exist, so nothing ran.")
    } else {
        format!(
            "The executable `{executable}` was not found in any directory of PATH, so nothing ran."
        )
    };
    if remedy.is_empty() {
        return first_line;
    }
    // What: both lines joined by a newline, as today's message property holds them.
    // Why:  the command line prints this text after `mvm: `.
    return format!("{first_line}\n{remedy}");
}

/// Build one answer from a finished child.
/// What:
///     `fn answer_from_output(output: Output, timed_out: bool) -> ProgramAnswer` copies the status and decodes both streams lossily.
///     Its sibling is `run_program`,
///which obtains the output.
/// Why:
///     Node's stream collector decodes text with replacement characters,
/// so lossy UTF-8 matches what today's program prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerFromOutput = (output, timedOut) => ({ status: output.status.code(), stdout: output.stdout.toString(), stderr: output.stderr.toString(), timedOut });
/// ```
fn answer_from_output(
    output: Output,
    timed_out: bool,
) -> ProgramAnswer {
    return ProgramAnswer {
        status: output.status.code(),
        stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        timed_out,
    };
}

/// Run one program with its words,
/// optional environment entries and optional deadline.
/// What:
///     `pub(crate) fn run_program` starts `executable` with `leading` and `args`,
///     overlays `env` on the inherited environment,
///     writes optional standard input,
///     waits with the deadline when one is given and ends the whole process tree at it,
///     and answers its streams and status or the operating system's start error.
///     Its siblings are `run_program_that_ends_when_asked`,
/// which also stops when a signal handler asks,
/// and today's `spawn`,
///which also trims its standard output and raises typed errors.
/// Why:
///     Every listing and host call needs one complete answer or a hand-over before the program starts,
/// and destroy reads the error's kind to tell a missing program from another start failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProgram(executable, leading, args, env, deadlineMs) { ... }
/// ```
pub(crate) fn run_program(
    executable: &str,
    leading: &[String],
    args: &[&str],
    env_entries: &[(&str, &str)],
    input: Option<&str>,
    deadline_ms: Option<u64>,
) -> Result<ProgramAnswer, std::io::Error> {
    return run_program_for(
        &WhoAsked::of_this_process(),
        executable,
        leading,
        args,
        env_entries,
        input,
        deadline_ms,
    );
}

/// Run one program for who asked.
/// What:
///     `run_program_for` starts the program with who asked's environment and working folder.
///     Its sibling `run_program` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server start their programs with their own environments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProgramFor(who, executable, leading, args, envEntries, input, deadlineMs) { ... }
/// ```
pub(crate) fn run_program_for(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    args: &[&str],
    env_entries: &[(&str, &str)],
    input: Option<&str>,
    deadline_ms: Option<u64>,
) -> Result<ProgramAnswer, std::io::Error> {
    return run_program_with_stop(
        who,
        executable,
        leading,
        args,
        env_entries,
        input,
        Option::None,
        deadline_ms,
        Option::None,
    )
    .map(without_stopped_flag);
}

/// Drop the stopped flag from one run answer.
/// What:
///     `without_stopped_flag` keeps the program answer of a pair.
///     Its sibling is the run that produces the pair.
/// Why:
///     The plain runner never asks to stop and returns only the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutStoppedFlag = ([answer]) => answer;
/// ```
fn without_stopped_flag(pair: (ProgramAnswer, bool)) -> ProgramAnswer {
    let (answer, _stopped) = pair;
    return answer;
}

/// Run one program whose standard input is an already open file.
/// What:
///     `pub(crate) fn run_program_with_stdin_file` starts `executable` with `leading` and `args`,
///     giving it `stdin_file` as standard input and no text written from this process,
///     and answers its streams and status or the operating system's start error.
///     Its sibling is `run_program`,
///which writes optional text to a pipe and gives no input otherwise.
/// Why:
///     One SSH call opens its message file,
///     unlinks it,
///     and lets the child write there through `/dev/fd/0` while its own standard input reads nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProgramWithStdinFile(executable, leading, args, env, stdinFile, deadlineMs) { ... }
/// ```
pub(crate) fn run_program_with_stdin_file(
    executable: &str,
    leading: &[String],
    args: &[&str],
    env_entries: &[(&str, &str)],
    stdin_file: File,
    deadline_ms: Option<u64>,
) -> Result<ProgramAnswer, std::io::Error> {
    return run_program_with_stop(
        &WhoAsked::of_this_process(),
        executable,
        leading,
        args,
        env_entries,
        None,
        Some(stdin_file),
        deadline_ms,
        None,
    )
    .map(without_stopped_flag);
}

/// Run one program and end its whole process tree when a signal asks it to stop.
/// What:
///     `pub(crate) fn run_program_that_ends_when_asked` runs the same call as `run_program`
///     and answers whether `stop` had asked it to end before it finished by itself.
///     Its sibling is `run_program`,
/// which never asks.
/// Why:
///     A stopped create must kill Podman's running call and clean up what it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProgramThatEndsWhenAsked(executable, leading, args, stop, deadlineMs) { ... }
/// ```
pub(crate) fn run_program_that_ends_when_asked(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    args: &[&str],
    deadline_ms: Option<u64>,
) -> Result<(ProgramAnswer, bool), std::io::Error> {
    return run_program_with_stop(
        who,
        executable,
        leading,
        args,
        &[],
        Option::None,
        Option::None,
        deadline_ms,
        Some(who),
    );
}

/// Run one program with the internal optional stop check shared by both entry points.
/// What:
///     `fn run_program_with_stop` carries the process start,
///     deadline and stop selection and answers the program's streams and whether `stop` ended it.
/// Why:
///     Both entry points share one process-tree kill and one answer shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProgramWithStop(...) { ... }
/// ```
fn run_program_with_stop(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    args: &[&str],
    env_entries: &[(&str, &str)],
    input: Option<&str>,
    stdin_file: Option<File>,
    deadline_ms: Option<u64>,
    stop: Option<&WhoAsked>,
) -> Result<(ProgramAnswer, bool), std::io::Error> {
    // What: the complete command builder with the executable and leading words.
    // Why:  the caller's own words and environment entries follow it.
    let mut command: Command = Command::new(executable);
    command.args(leading);
    command.args(args);
    // What: this command's own environment rather than this process's.
    // Why:  a server starts each command's program with that caller's environment.
    command.env_clear();
    command.envs(who.environment_entries().iter());
    // What: this command's working folder when one is known.
    // Why:  relative paths passed to the program resolve against the caller's folder.
    if let Some(folder) = who.working_folder() {
        command.current_dir(folder);
    }
    // What: the standard input the program gets, an open file, a pipe for text to write, or nothing.
    // Why:  only a call with text needs a pipe written from this process.
    let stdin: Stdio = match stdin_file {
        Some(file) => Stdio::from(file),
        None if input.is_some() => Stdio::piped(),
        None => Stdio::null(),
    };
    command.stdin(stdin);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    for (name, value) in env_entries {
        command.env(name, value);
    }
    // A program given up at the deadline is killed instead of running on.
    command.kill_on_drop(true);
    // What: the loop that waits for the program and for the clock on this thread; `?` returns a failed build's error.
    // Why:  one call needs no second thread.
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    // What: one complete run's answer, or its start error.
    // Why:  both deadline paths return the same answer fields.
    let answer = runtime.block_on(async {
        // What: the started child.
        // Why:  its number names the tree to end at the deadline.
        let mut child = command.spawn()?;
        let child_number: Option<u32> = child.id();
        let stdin_handle = child.stdin.take();
        // What: the input bytes owned by the wait task.
        // Why:  writing may finish after this borrow of the caller's text ends.
        let input_bytes: Vec<u8> = input.unwrap_or("").as_bytes().to_vec();
        // What: writing the input and waiting for both streams.
        // Why:  the child reads the script while its output is collected.
        let waited = async move {
            if let Some(mut handle) = stdin_handle {
                let _ = handle.write_all(input_bytes.as_slice()).await;
                let _ = handle.shutdown().await;
            }
            return child.wait_with_output().await;
        };
        tokio::pin!(waited);
        // What: the future that completes when a signal handler asks this program to end.
        // Why:  neither a deadline nor a finished child can see the signal flag.
        let stop_requested = async move {
            match stop {
                Some(asked_by) => loop {
                    if asked_by.asked_to_end() {
                        return;
                    }
                    tokio::time::sleep(Duration::from_millis(10)).await;
                },
                None => std::future::pending::<()>().await,
            }
        };
        tokio::pin!(stop_requested);
        // What: the finished run, unless the deadline or a stop request came first.
        // Why:  the tree is read before the child is killed.
        let mut stopped: bool = false;
        let ended: Option<std::io::Result<Output>> = match (deadline_ms, stop.is_some()) {
            (Some(limit_ms), _) => tokio::select! {
                result = &mut waited => Some(result),
                _ = tokio::time::sleep(Duration::from_millis(limit_ms)) => None,
                _ = &mut stop_requested => {
                    stopped = true;
                    None
                }
            },
            (None, true) => tokio::select! {
                result = &mut waited => Some(result),
                _ = &mut stop_requested => {
                    stopped = true;
                    None
                }
            },
            (None, false) => Some(waited.await),
        };
        return match ended {
            // The program ended by itself or by a signal; its streams are decoded like Node's collector.
            Some(Ok(output)) => Ok((answer_from_output(output, false), false)),
            // The program could not start; the caller reads the error's kind.
            // What: A program that was started and whose answer could not be read is answered, and is no error.
            // Why:  An error says that nothing ran, and callers then hand the whole call to the TypeScript program, which
            //       would run the command a second time.
            Some(Err(cannot_read)) => Ok((
                ProgramAnswer {
                    status: None,
                    stdout: String::new(),
                    stderr: format!(
                        "{executable} was started, and its answer could not be read: {cannot_read}\n"
                    ),
                    timed_out: false,
                },
                false,
            )),
            // The deadline or a stop request ended the program and everything it started.
            None => {
                if let Some(number) = child_number
                    && let Ok(raw) = i32::try_from(number)
                {
                    // The tree is read while the child still leads it;
                    // the child ends first so that it starts nothing more.
                    let below = descendants_of_read(raw);
                    if let Some(own) = Pid::from_raw(raw) {
                        let _ = kill_process(own, Signal::KILL);
                    }
                    let _ = kill_members(below.as_deref().unwrap_or_default());
                }
                Ok((
                    ProgramAnswer {
                        status: None,
                        stdout: String::new(),
                        stderr: String::new(),
                        timed_out: !stopped,
                    },
                    stopped,
                ))
            }
        };
    });
    return answer;
}

/// Controls for the process group of a started program and for what its deadline ends.
#[cfg(test)]
#[path = "running_a_program_with_a_deadline_tests.rs"]
mod tests;
