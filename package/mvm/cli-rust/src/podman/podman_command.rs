//! What:
//!     Runs Podman commands with today's words,
//!     environment and deadlines.
//! Why:
//!     Podman's listing and destroy share one `podman` command with the same limit,
//!     stream capture and command variable today's program uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/podman/runner.ts, config.ts and lifecycle.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     Podman calls read their command from who asked and write to who asked's streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared program runner and its command reader.
/// What:
///     `run_program` starts one configured program with its words and deadline,
///     `command_from_variable` reads the JSON array a tool variable holds,
///     `missing_program_sentence` builds today's two-line missing-program sentence,
///     and `ProgramAnswer` holds one run's streams and status.
///     Their sibling is the TypeScript `PodmanAnswer` type,
/// which also carries a signal name this crate never reads.
/// Why:
///     Podman's calls share the process start,
///     deadline handling and missing-program words with Beam's and libvirt's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPodman } from './backend/podman/runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    ProgramAnswer,
    answer_from_result,
    command_from_variable_for,
    missing_program_sentence,
    run_program_for,
};

/// Import the shared run that the deadline and an ending signal can end.
/// What:
///     `run_program_ending_on_a_signal` starts one program for who asked and answers its kept output and ending signal.
///     Its sibling is the shared `run_program_for`,
/// which knows only a deadline.
/// Why:
///     A stopped create must kill Podman's call and clean up what it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runProgramEndingOnASignal } from '../ending-a-started-program/running-a-program-that-ends-on-a-signal.ts';
/// ```
use crate::ending_a_started_program::running_a_program_that_ends_on_a_signal::run_program_ending_on_a_signal;
/// Import the streaming answer type and the plain standard-error reader.
/// What:
///     `StreamingAnswer` carries the status and stream tails of one streaming call,
///     and `stream_stderr_plain` forwards standard error bytes unchanged.
///     Their sibling is the runner that reads them on their own threads.
/// Why:
///     Podman's `exec` reads its standard error without stripping any marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnPodmanSending } from './backend/podman/exec.ts';
/// ```
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    StreamingAnswer,
    stream_stderr_plain_for,
};

/// Import the error kind that names a missing program.
/// What:
///     `ErrorKind::NotFound` is the standard library's name for a path with no entry.
///     Its sibling `ErrorKind::PermissionDenied` names a program that exists but may not run.
/// Why:
///     A missing Podman program gets today's missing-program sentence,
/// and another start failure keeps the operating system's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ENOENT'.
/// ```
use std::io::ErrorKind;

/// Environment variable naming the command that runs Podman,
/// as a JSON array of non-empty strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_COMMAND_ENV = 'MVM_PODMAN_COMMAND';
/// ```
const PODMAN_COMMAND_ENV: &str = "MVM_PODMAN_COMMAND";

/// Advice today's program prints when the Podman command cannot be started,
/// copied from `PODMAN_REMEDY` in `package/mvm/cli/src/backend/podman/config.ts:27`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_REMEDY = 'The podman route needs the Podman command (`podman`) on PATH, or MVM_PODMAN_COMMAND set to a JSON array naming it (for example ["podman"]).';
/// ```
const PODMAN_REMEDY: &str = "The podman route needs the Podman command (`podman`) on PATH, or MVM_PODMAN_COMMAND set to a JSON array naming it (for example [\"podman\"]).";

/// Longest one Podman listing or confirmation read may take before mvm kills it,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/podman/lifecycle.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
pub(crate) const LIST_TIMEOUT_MS: u64 = 60_000;

/// Environment variable overriding `LIST_TIMEOUT_MS`.
/// Holds milliseconds,
/// mirroring today's `LIST_TIMEOUT_ENV` in `package/mvm/cli/src/backend/podman/lifecycle.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_ENV = 'MVM_PODMAN_LIST_TIMEOUT_MS';
/// ```
const LIST_TIMEOUT_ENV: &str = "MVM_PODMAN_LIST_TIMEOUT_MS";

/// Read one listing's deadline from the environment or today's default.
/// What:
///     `pub(crate) fn list_timeout_ms() -> u64`.
///     It answers the positive whole number `MVM_PODMAN_LIST_TIMEOUT_MS` holds,
///     or `LIST_TIMEOUT_MS`.
///     Its sibling is today's `podmanListTimeoutMs`.
/// Why:
///     A test that cannot wait a real minute sets the bound to two seconds for both programs.
///     An invalid or missing value keeps today's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function podmanListTimeoutMs(): number { const configured = Math.trunc(Number(process.env.MVM_PODMAN_LIST_TIMEOUT_MS ?? '')); return Number.isFinite(configured) && configured > 0 ? configured : 60_000; }
/// ```
pub(crate) fn list_timeout_ms() -> u64 {
    return crate::reading_words_and_printing::positive_milliseconds_from_the_environment::positive_milliseconds(LIST_TIMEOUT_ENV, LIST_TIMEOUT_MS);
}

/// The command words one Podman call starts with.
/// What:
///     `PodmanCommand` holds the executable and its leading arguments.
///     Its sibling is the parsed words from the stand-in command variable.
/// Why:
///     The runner needs both parts separately to build a `Command`,
/// and one parse feeds every call of one command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PodmanCommand = { executable: string; leading: string[] };
/// ```
pub(crate) struct PodmanCommand {
    /// Executable name or path of Podman.
    executable: String,
    /// Arguments placed before today's own words.
    leading: Vec<String>,
}

/// Read the configured Podman command once for a command that starts Podman more than once.
/// What:
///     `pub(crate) fn parse_podman_command() -> Option<PodmanCommand>` answers the executable
///     and its leading arguments,
/// or nothing when the variable is malformed.
///     Its sibling is today's `podmanCommand`.
/// Why:
///     A malformed variable is handed over before anything changes,
/// and the same words then reach every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePodmanCommand(): PodmanCommand | undefined { const [executable, ...leading] = podmanCommand(); return { executable, leading }; }
/// ```
pub(crate) fn parse_podman_command(who: &WhoAsked) -> Option<PodmanCommand> {
    // What: the configured executable and leading words, or nothing when the variable is malformed.
    // Why:  a malformed variable is handed over to today's precise refusal.
    let (executable, leading) = command_from_variable_for(who, PODMAN_COMMAND_ENV, "podman")?;
    // What: the pair kept as one command for every call of this command line.
    // Why:  the executable and its leading words are passed together to `run_with`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { executable, leading };
    // ```
    return Some(PodmanCommand {
        executable,
        leading,
    });
}

/// Run one Podman call with a chosen deadline and answer its result or today's failure text.
/// What:
///     `pub(crate) fn run_with` passes the call's own words after any leading ones
///     and hands back the answer or the sentence today's program throws when the program cannot start.
///     Its sibling is today's `runPodman` callers.
/// Why:
///     A listing asks for one call,
/// and a destroy asks for a delete and repeated confirmation reads with two deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runWith(commandWords, args, deadlineMs) { return await runPodman({ args, deadlineMs }); }
/// ```
pub(crate) fn run_with(
    who: &WhoAsked,
    command_words: &PodmanCommand,
    args: &[&str],
    deadline_ms: u64,
) -> Result<ProgramAnswer, String> {
    return match run_program_for(
        who,
        command_words.executable.as_str(),
        command_words.leading.as_slice(),
        args,
        &[],
        Option::None,
        Some(deadline_ms),
    ) {
        // Podman answered; its streams and status are ready for today's readers.
        Ok(answer) => Ok(answer),
        // A start failure gets today's sentence for a missing program or the operating system's words.
        Err(error) => Err(start_failure_sentence(command_words, &error)),
    };
}

/// Turn one Podman start failure into today's sentence.
/// What:
///     `fn start_failure_sentence` answers today's missing-program sentence for `NotFound`
///     and the operating system's own words for any other error.
/// Why:
///     Every captured Podman call words its start failure the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFailureSentence(command, error) { return error.code === 'ENOENT' ? missingProgramSentence(command.executable, PODMAN_REMEDY) : error.message; }
/// ```
fn start_failure_sentence(
    command_words: &PodmanCommand,
    error: &std::io::Error,
) -> String {
    if error.kind() == ErrorKind::NotFound {
        return missing_program_sentence(command_words.executable.as_str(), PODMAN_REMEDY);
    }
    return error.to_string();
}

/// Run one Podman call that ends when an ending signal comes.
/// What:
///     `pub(crate) fn run_with_stop` runs the same call as `run_with`
///     and answers its answer,
///     or nothing when an ending signal ended the call.
///     Its sibling is `run_with`,
/// which never watches for a signal.
/// Why:
///     A create that is stopped must kill Podman's call and then clean up what it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runWithStop(commandWords, args, deadlineMs) { return await runPodman({ args, deadlineMs, signal }); }
/// ```
pub(crate) fn run_with_stop(
    who: &WhoAsked,
    command_words: &PodmanCommand,
    args: &[&str],
    deadline_ms: u64,
) -> Result<Option<ProgramAnswer>, String> {
    return match run_program_ending_on_a_signal(
        who,
        command_words.executable.as_str(),
        command_words.leading.as_slice(),
        args,
        deadline_ms,
    ) {
        // An ending signal stopped the call; the caller removes what it made and ends by that signal.
        Ok(found) if found.signal.is_some() => Ok(Option::None),
        // Podman answered; its status and streams are ready for today's readers.
        Ok(found) => {
            return Ok(Some(answer_from_result(
                command_words.executable.as_str(),
                found.result,
                found.timed_out,
            )));
        }
        // A start failure gets today's sentence for a missing program or the operating system's words.
        Err(error) => Err(start_failure_sentence(command_words, &error)),
    };
}

/// Run one Podman call with streamed output,
/// a chosen deadline and answer its result or today's failure text.
/// What:
///     `pub(crate) fn run_streaming_with` passes the call's own words after any leading ones,
///     gives the program no standard input,
///     forwards both streams while it runs,
///     and hands back the answer or the sentence today's program throws when the program cannot start.
///     Its sibling is `run_with`,
///     which captures both streams to their end.
/// Why:
///     Podman's `exec` passes the command's output through as it arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runStreamingWith(commandWords, args, deadlineMs) { return await runPodman({ args, deadlineMs, streaming: true }); }
/// ```
pub(crate) fn run_streaming_with(
    who: &WhoAsked,
    command_words: &PodmanCommand,
    args: &[String],
    deadline_ms: u64,
) -> Result<StreamingAnswer, String> {
    // What: the error stream of who asked, carried into the reader thread.
    // Why:  the reader forwards standard error to this caller's error stream.
    let error_who: WhoAsked = who.clone();
    // What: the shared streaming run of the configured Podman executable and its words.
    // Why:  a missing program gets today's missing-program sentence and another start failure its own reason.
    return crate::starting_programs_and_ssh::running_a_program_with_streamed_output::run_streaming_for(
        who,
        command_words.executable.as_str(),
        command_words.leading.as_slice(),
        PODMAN_REMEDY,
        args,
        deadline_ms,
        move |pipe, progress| return stream_stderr_plain_for(&error_who, pipe, progress),
        Option::None,
    );
}

/// Run one Podman listing call,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing() -> Option<ProgramAnswer>` reads the configured Podman command,
///     starts it with today's words and deadline and answers its result.
///     Its sibling is today's `podmanList`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function podmanList() { const command = podmanCommand(); return runPodman(command, ['ps', '--all', '--filter', 'label=mvm=true', '--format', 'json'], 60_000); }
/// ```
pub(crate) fn run_listing(who: &WhoAsked) -> Option<ProgramAnswer> {
    // What: the configured Podman command, or nothing when the variable is malformed.
    // Why:  a malformed command variable is handed over to today's precise refusal.
    let command_words: PodmanCommand = parse_podman_command(who)?;
    // What: the one listing call, with any start failure handed over.
    // Why:  today's program prints the precise refusal.
    return run_with(
        who,
        &command_words,
        &[
            "ps",
            "--all",
            "--filter",
            "label=mvm=true",
            "--format",
            "json",
        ],
        list_timeout_ms(),
    )
    .ok();
}
