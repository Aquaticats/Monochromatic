//! What:
//!     Answers `mvm --backend beam exec <name> -- <command…>` from one streaming Beam call,
//!     keeping today's shell quoting,
//!     standard input refusal,
//!     deadlines,
//!     gone-machine statuses and sentences,
//!     and output-size refusal,
//!     without starting Node.
//! Why:
//!     The ordinary call is a command without `--stdin` in a valid Beam machine,
//!     and every other form is handed over before Beam is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/cli.ts, run-exec-command.ts, backend/beam/exec.ts,
//! // stream-beam-command.ts, beam-exec-answer.ts, machine-after-client-gone.ts and exec-shell.ts
//! ```

/// Import clap's parsed option values of the `exec` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word,
///     `--stdin` and the guest's words were validated by clap,
///     and are read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's refusal sentences quote command words and reasons after JavaScript trimmed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = maskBeamText(text.trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the provider-neutral gone reason.
/// What:
///     `RunCommitMachineGoneReason` says why a machine is gone without naming a provider.
///     Its siblings are the run's sentences and status numbers.
/// Why:
///     A streamed run-commit sending answers the same reason today's program carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunCommitMachineGoneReason } from '../run-commit/machine-gone.ts';
/// ```
use monochromatic_mvm_run_commit::sentences_and_exit_statuses::RunCommitMachineGoneReason;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the answer type of the command line dispatcher.
/// Why:
///     The dispatcher prints the streams and status this answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the checks that decide whether the call is the plain case.
/// What:
///     `logging_differs_from_plain` spots another logger destination and `valid_beam_name` checks
///     the machine name rule.
///     Their sibling is the name refusal that a hand-over prints.
/// Why:
///     Every unusual logger setting or invalid name is handed over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateBeamName } from './backend/beam/config.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    logging_differs_from_plain,
    valid_beam_name,
};

/// Import the lines today's command line prints for a thrown failure.
/// What:
///     `refused` builds exit status one with `mvm: ` and the message on standard error.
///     Its sibling is this module's gone-machine answer,
///     whose sentence already carries `mvm: `.
/// Why:
///     Every thrown failure prints the same prefix and status without starting Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::refused;

/// Import the shared Beam runner and raw-flag checks.
/// What:
///     `BeamCommand` and `parse_beam_command` read the configured command once,
///     `run_with` makes the gone listing call,
///     `names_host` and `names_verbose` spot calls handed over before Beam,
///     and `LIST_TIMEOUT_MS` is today's listing deadline.
///     Their sibling is this module's streaming runner.
/// Why:
///     A gone command asks Beam once whether the machine still runs with today's deadline,
///     and streaming uses the same configured command words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamMachines } from './backend/beam/machine-presence.ts';
/// ```
use crate::beam::beam_list_command::{
    BEAM_REMEDY,
    BeamCommand,
    LIST_TIMEOUT_MS,
    parse_beam_command,
    run_with,
};
/// Import more names from the shared module.
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the machine listing reader.
/// What:
///     `machines_from_list_answer`,
///     `Machine` and `ListFailure` read Beam's listing and its reason.
///     Their sibling is the gone answer that chooses status 121 or 123.
/// Why:
///     The listing after the client's gone words tells a gone machine from a running one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machinesFromListAnswer } from './backend/beam/records.ts';
/// ```
use crate::beam::beam_list_reading::{
    ListFailure,
    machines_from_list_answer,
};
/// Import more names from the shared module.
use crate::reading_words_and_printing::machine_listing_record::{
    Machine,
    VM_PREFIX,
};

/// Import the masking of provider identifiers and addresses.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens and bounds long output.
///     Its sibling is the parser that quotes its result in failure sentences.
/// Why:
///     No provider identifier or address may reach a refusal line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::mask_beam_text;

/// Import the streaming runner.
/// What:
///     `run_streaming` starts one program with streamed output and a deadline.
///     Its sibling is the answer type it hands back.
/// Why:
///     One ordinary exec uses this streaming call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { streamBeamCommand } from './backend/beam/stream-beam-command.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_streamed_output::run_streaming;

/// Import the streaming answer type and its write refusal sentence.
/// What:
///     `StreamingAnswer` carries the status,
///     both streams' tails and the marker fields the runner answered,
///     and `standard_output_write_message` words a failed write of the caller's output.
///     Their sibling is the gone listing runner's answer.
/// Why:
///     Every field below decides a gone machine,
///     an output refusal,
///     a timeout or the exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { streamBeamCommand } from './backend/beam/stream-beam-command.ts';
/// ```
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    StreamingAnswer,
    standard_output_write_message,
};

/// Import the shell-line builder shared with Podman's exec.
/// What:
///     `shell_line_from_words` turns the caller's words into one line a POSIX shell reads.
///     Its sibling is the Beam wrapper that gives that line its end marker.
/// Why:
///     Beam and Podman quote their words the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellLineFromWords } from './exec-shell.ts';
/// ```
use crate::reading_words_and_printing::shell_line_from_exec_words::shell_line_from_words;

/// Import the end marker and Beam's output-too-large words.
/// What:
///     `BEAM_STREAM_END_MARKER` is the marker the guest wrapper prints,
///     `is_beam_output_too_large` recognises Beam's message ceiling refusal,
///     and `stream_stderr` reads standard error while stripping the marker.
///     Their sibling is the shared streaming runner that forwards standard output.
/// Why:
///     The wrapper prints the marker,
///     and the refusal names the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BEAM_STREAM_END_MARKER, isBeamOutputTooLarge } from './backend/beam/beam-exec-answer.ts';
/// ```
use crate::beam::beam_streamed_stderr::{
    BEAM_STREAM_END_MARKER,
    is_beam_output_too_large,
    stream_stderr,
};

/// Import the atomic counter and clock for the guest script's heredoc delimiter.
/// What:
///     `AtomicU64` counts delimiters inside this process,
///     and `Ordering::Relaxed` lets each fetch add one.
///     Their siblings are `SystemTime` and `UNIX_EPOCH`,
///     which name wall-clock time.
/// Why:
///     Two wrapper scripts in one process must not share a delimiter,
///     and a guest script must not contain its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the wall clock and its zero moment for the heredoc delimiter.
/// What:
///     `SystemTime` reads wall-clock time,
///     and `UNIX_EPOCH` names its zero.
///     Its sibling `Instant` is monotonic and measures spans.
/// Why:
///     A delimiter gets a fresh time part on every loop turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now().
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Longest one streaming Beam exec may run,
/// copied from `STREAM_EXEC_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/beam-command-sending.ts:39`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STREAM_EXEC_TIMEOUT_MS = 3_600_000;
/// ```
const STREAM_EXEC_TIMEOUT_MS: u64 = 3_600_000;

/// Environment variable overriding the streaming exec deadline,
/// copied from `STREAM_EXEC_TIMEOUT_ENV` in `package/mvm/cli/src/backend/beam/beam-command-sending.ts:45`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STREAM_EXEC_TIMEOUT_ENV = 'MVM_BEAM_STREAM_EXEC_TIMEOUT_MS';
/// ```
const STREAM_EXEC_TIMEOUT_ENV: &str = "MVM_BEAM_STREAM_EXEC_TIMEOUT_MS";

/// Exit status meaning Beam's listing no longer names the machine,
/// copied from `RUN_COMMIT_MACHINE_GONE_EXIT_STATUS` in `package/mvm/cli/src/backend/run-commit/machine-gone.ts:26`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS = 121;
/// ```
const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS: i32 = 121;

/// Exit status meaning the connection broke while the machine still runs,
/// copied from `RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS` in
/// `package/mvm/cli/src/backend/run-commit/connection-gave-up.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS = 123;
/// ```
const RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS: i32 = 123;

/// Last line Beam's client prints when its sandbox process manager address is unavailable,
/// copied from `BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE` in `package/mvm/cli/src/backend/beam/beam-client-end.ts:37`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE = '✗ sandbox process manager address unavailable';
/// ```
const BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE: &str =
    "✗ sandbox process manager address unavailable";

/// Tail every gone-machine sentence ends with,
/// copied from `runCommitMachineGoneSentence` in `package/mvm/cli/src/backend/run-commit/machine-gone.ts:115`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tail = "so the run cannot read the command's output or exit status any more; the command is lost with the machine";
/// ```
const GONE_MACHINE_TAIL: &str = "so the run cannot read the command's output or exit status any more; the command is lost with the machine";

/// Counter keeping two wrapper delimiters apart inside one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // randomUUID() differs every time.
/// ```
static NEXT_DELIMITER: AtomicU64 = AtomicU64::new(0);

/// Read the streaming deadline from its environment override,
/// or answer today's one-hour bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = millisecondsFromEnv({ fallback: STREAM_EXEC_TIMEOUT_MS, name: STREAM_EXEC_TIMEOUT_ENV });
/// ```
pub(crate) fn deadline_ms() -> u64 {
    let raw: String = std::env::var(STREAM_EXEC_TIMEOUT_ENV).unwrap_or_default();
    let trimmed: &str = trim_javascript(raw.as_str());
    if trimmed.is_empty() {
        return STREAM_EXEC_TIMEOUT_MS;
    }
    let parsed: f64 = trimmed.parse::<f64>().unwrap_or(f64::NAN);
    if parsed.is_finite() && parsed > 0.0 {
        return parsed as u64;
    }
    return STREAM_EXEC_TIMEOUT_MS;
}

/// Build one heredoc delimiter that the guest script does not contain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const delimiter = `MVM_BEAM_SCRIPT_${randomUUID().replaceAll('-', '')}`;
/// ```
fn unique_heredoc_delimiter(script: &str) -> String {
    loop {
        let nanos: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let count: u64 = NEXT_DELIMITER.fetch_add(1, Ordering::Relaxed);
        // What: the candidate delimiter for this loop turn.
        // Why:  a delimiter the script already contains would end its heredoc early.
        let delimiter: String = format!(
            "MVM_BEAM_SCRIPT_{:x}{:x}{:x}",
            std::process::id(),
            nanos,
            count
        );
        if !script.contains(delimiter.as_str()) {
            return delimiter;
        }
    }
}

/// Wrap a guest script so its standard error carries the end marker after it exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamScriptWithEndMarker({ script }): string { ... }
/// ```
pub(crate) fn beam_script_with_end_marker(script: &str) -> String {
    let delimiter: String = unique_heredoc_delimiter(script);
    return format!(
        "mvm_beam_script=$(cat <<'{delimiter}'\n{script}\n{delimiter}\n)\nsh -c \"$mvm_beam_script\"\nmvm_beam_status=$?\nprintf '%s' '{BEAM_STREAM_END_MARKER}' >&2\nexit \"$mvm_beam_status\""
    );
}

/// Whether streamed standard error ends with Beam's process manager gone line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamClientEndsWithGoneWords(text: string): boolean { ... }
/// ```
pub(crate) fn beam_client_ends_with_gone_words(text: &str) -> bool {
    let without_carriage_returns: String = text.replace('\r', "");
    let trimmed: &str = trim_javascript(without_carriage_returns.as_str());
    let last: &str = trimmed.split('\n').next_back().unwrap_or("");
    let last_line: &str = trim_javascript(last);
    return last_line == BEAM_CLIENT_PROCESS_MANAGER_ERROR_LINE;
}

/// Build today's sentence for a gone Beam machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitMachineGoneSentence({ fullName, provider: 'beam', reason }): string { ... }
/// ```
fn gone_machine_sentence(
    full_name: &str,
    reason: Option<&str>,
) -> String {
    let Some(reason_text) = reason else {
        return format!("mvm: the machine {full_name} on beam is gone, {GONE_MACHINE_TAIL}");
    };
    let trimmed: &str = trim_javascript(reason_text);
    if trimmed.is_empty() {
        return format!(
            "mvm: the machine {full_name} on beam is gone and no reason is known, {GONE_MACHINE_TAIL}"
        );
    }
    if trimmed == "preempted" {
        return format!(
            "mvm: the spot machine {full_name} on beam was taken back by Beam, {GONE_MACHINE_TAIL}"
        );
    }
    let masked: String = mask_beam_text(trimmed);
    return format!(
        "mvm: the machine {full_name} on beam is gone because Beam reported {masked}, {GONE_MACHINE_TAIL}"
    );
}

/// Build today's sentence for a connection that broke while the machine still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const connectionBrokeWhileRunningSentence = ({ fullName }) => `mvm: the connection to ${fullName} broke off while its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest`;
/// ```
fn connection_broke_while_running_sentence(full_name: &str) -> String {
    return format!(
        "mvm: the connection to {full_name} broke off while its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest"
    );
}

/// Build today's sentence for a connection that broke when Beam could not be asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const connectionBrokeBeamUnansweredSentence = ({ fullName }) => `mvm: the connection to ${fullName} broke off and Beam could not be asked whether its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest`;
/// ```
fn connection_broke_unanswered_sentence(full_name: &str) -> String {
    return format!(
        "mvm: the connection to {full_name} broke off and Beam could not be asked whether its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest"
    );
}

/// What Beam's one listing after gone words came to.
/// What:
///     `GoneResolution` carries the run's status,
///     which of the three listings it was,
///     the provider-neutral gone reason when the machine is gone,
///     and the listed machine's own reason words for `exec`'s sentence.
///     Its sibling is `SizesAnswer`,
///     which `exec` answers from this resolution.
/// Why:
///     `exec` and one streamed run-commit sending read the same listing once
///     and word it their own ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Resolution = { code: number; machineGone: boolean; reason?: RunCommitMachineGoneReason; sentence: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GoneKind {
    /// The listing no longer names a running machine.
    MachineGone,
    /// The listing names the machine still running or starting.
    StillRuns,
    /// Beam could not be asked,
    /// or its listing could not be read.
    Unanswered,
}

/// What Beam's one listing after gone words came to,
/// with today's status.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GoneResolution {
    /// Exit status today's program ends such a call with.
    pub(crate) status: i32,
    /// Which of the three listings answered.
    pub(crate) kind: GoneKind,
    /// Why the machine is gone,
    /// when it is gone.
    pub(crate) reason: Option<RunCommitMachineGoneReason>,
    /// The listed machine's own reason words,
    /// when it gave any.
    pub(crate) machine_reason: Option<String>,
}

/// Ask Beam once whether the machine still runs.
/// What:
///     `pub(crate) fn gone_resolution` makes one `vm list` call and answers
///     the status,
/// the listing kind,
/// the gone reason and the machine's own
///     reason words.
///     Its sibling is `gone_answer`,
///     which words this resolution as an `exec` answer.
/// Why:
///     One streamed run-commit sending reads the same listing and carries
///     the provider-neutral reason today's program carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveBeamMachineAfterClientGone({ fullName }): Promise<{ code: number; machineGone: boolean; reason?: RunCommitMachineGoneReason; sentence: string }> { ... }
/// ```
pub(crate) fn gone_resolution(
    full_name: &str,
    command: &BeamCommand,
) -> GoneResolution {
    let answer = match run_with(command, &["vm", "list"], LIST_TIMEOUT_MS) {
        Ok(found) => found,
        Err(_cannot_start) => {
            return GoneResolution {
                status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
                kind: GoneKind::Unanswered,
                reason: Option::None,
                machine_reason: Option::None,
            };
        }
    };
    let machines: Vec<Machine> = match machines_from_list_answer(&answer) {
        Ok(found) => found,
        Err(ListFailure::Failed {
            ..
        })
        | Err(ListFailure::Incomplete {
            ..
        }) => {
            return GoneResolution {
                status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
                kind: GoneKind::Unanswered,
                reason: Option::None,
                machine_reason: Option::None,
            };
        }
    };
    let mut listed: Option<&Machine> = None;
    for machine in machines.iter() {
        if machine.full_name == full_name {
            listed = Some(machine);
            break;
        }
    }
    if let Some(machine) = listed
        && (machine.status == "running" || machine.status == "starting")
    {
        return GoneResolution {
            status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
            kind: GoneKind::StillRuns,
            reason: Option::None,
            machine_reason: Option::None,
        };
    }
    let machine_reason: Option<String> = match listed {
        Some(machine) => machine.reason.clone(),
        None => Option::None,
    };
    let reason: RunCommitMachineGoneReason = match machine_reason.as_deref() {
        Some(words) if trim_javascript(words) == "preempted" => {
            RunCommitMachineGoneReason::SpotTakenBack
        }
        Some(words) if !trim_javascript(words).is_empty() => {
            RunCommitMachineGoneReason::Because {
                words: format!(
                    "Beam reported {}",
                    mask_beam_text(trim_javascript(words))
                ),
                by_provider: false,
            }
        }
        _any_other => RunCommitMachineGoneReason::Unknown,
    };
    return GoneResolution {
        status: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
        kind: GoneKind::MachineGone,
        reason: Some(reason),
        machine_reason,
    };
}

/// Ask Beam once whether the machine still runs and answer today's status and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveBeamMachineAfterClientGone({ fullName }): Promise<{ code: number; sentence: string }> { ... }
/// ```
fn gone_answer(
    full_name: &str,
    command: &BeamCommand,
) -> SizesAnswer {
    let resolution: GoneResolution = gone_resolution(full_name, command);
    let sentence: String = match resolution.kind {
        GoneKind::Unanswered => connection_broke_unanswered_sentence(full_name),
        GoneKind::StillRuns => connection_broke_while_running_sentence(full_name),
        GoneKind::MachineGone => {
            gone_machine_sentence(full_name, resolution.machine_reason.as_deref())
        }
    };
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("{sentence}\n"),
        status: resolution.status,
    };
}

/// Build today's sentence for a streaming call its deadline ended.
/// What:
///     `pub(crate) fn deadline_message` masks both tails trimmed together
///     and adds them when any words arrived.
///     Its sibling is the timeout branch of `answer` below.
/// Why:
///     `exec` and one streamed run-commit sending refuse a deadline in the
///     same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `the beam command for vm exec did not finish before its deadline${said === '' ? '' : `; it said: ${said}`}`
/// ```
pub(crate) fn deadline_message(
    stderr_text: &str,
    stdout_text: &str,
) -> String {
    let combined: String = format!("{stderr_text}{stdout_text}");
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
    if said.is_empty() {
        return String::from(
            "the beam command for vm exec did not finish before its deadline",
        );
    }
    return format!(
        "the beam command for vm exec did not finish before its deadline; it said: {said}"
    );
}

/// Build today's sentence for output larger than Beam passes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamOutputTooLargeMessage({ answer, command }): string { ... }
/// ```
fn output_too_large_message(
    command: &str,
    stderr_text: &str,
    stdout_text: &str,
) -> String {
    let named: String = if trim_javascript(command).is_empty() {
        String::from("the command")
    } else {
        format!("the command `{command}`")
    };
    let combined: String = format!("{stderr_text}{stdout_text}");
    let arrived: String = mask_beam_text(trim_javascript(combined.as_str()));
    let base: String = format!(
        "{named} at Beam printed output larger than Beam passes on, so its output and exit status were lost; write its output to a file in the guest and bring that back with `mvm pull` or `--pull` of `mvm run-commit`"
    );
    if arrived.is_empty() {
        return base;
    }
    return format!("{base}; what arrived: {arrived}");
}

/// Answer a `exec` call on the Beam backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer` reads the name,
///     `--stdin` and guest words,
///     hands over every form whose behavior today's program keeps without streaming,
///     streams one Bash command,
///     and answers the guest's status or today's failure.
///     Its sibling is today's `runExecCommand` with `beamExec` and `streamBeamCommand`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerBeamExec(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    if matches.get_flag("stdin") {
        return SizesAnswer::HandOver;
    }
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    if logging_differs_from_plain() {
        return SizesAnswer::HandOver;
    }
    if !valid_beam_name(name.as_str()) {
        return SizesAnswer::HandOver;
    }
    let words: Vec<String> = match matches.get_many::<String>("command") {
        Some(values) => values.cloned().collect(),
        None => Vec::new(),
    };
    if words.is_empty() {
        return SizesAnswer::HandOver;
    }
    let Some(command_words) = parse_beam_command() else {
        return SizesAnswer::HandOver;
    };
    let command_line: String = shell_line_from_words(words.as_slice());
    let wrapped_words: Vec<String> = vec![
        String::from("sh"),
        String::from("-c"),
        beam_script_with_end_marker(command_line.as_str()),
    ];
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: the words Beam's client reads for this one streaming `vm exec` call,
    // including the wrapper that prints the end marker.
    // Why:  the shared streaming runner starts the executable with leading words
    // and then these words in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['--no-input', 'vm', 'exec', '--cwd', '/root', fullName, '--', ...wrappedWords];
    // ```
    let mut args: Vec<String> = vec![
        String::from("--no-input"),
        String::from("vm"),
        String::from("exec"),
        String::from("--cwd"),
        String::from("/root"),
        full_name.clone(),
        String::from("--"),
    ];
    for word in wrapped_words {
        args.push(word);
    }
    // What: what Beam answered, or the missing-program sentence.
    // Why:  the refusal below words whichever failure ended the call.
    let answer: StreamingAnswer = match run_streaming(
        command_words.executable.as_str(),
        command_words.leading.as_slice(),
        BEAM_REMEDY,
        args.as_slice(),
        deadline_ms(),
        stream_stderr,
    ) {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    if let Some(reason) = answer.stdout_write_error.as_deref() {
        return refused(standard_output_write_message(reason));
    }
    let stderr_text: &str = answer.stderr_tail.as_str();
    let stdout_text: &str = answer.stdout_tail.as_str();
    if answer.timed_out {
        return refused(deadline_message(stderr_text, stdout_text));
    }
    let client_text: &str = if answer.saw_command_end_marker {
        answer.stderr_after_command_end.as_str()
    } else {
        stderr_text
    };
    if beam_client_ends_with_gone_words(client_text) {
        return gone_answer(full_name.as_str(), &command_words);
    }
    if !answer.saw_command_end_marker && is_beam_output_too_large(stderr_text) {
        return refused(output_too_large_message(
            command_line.as_str(),
            stderr_text,
            stdout_text,
        ));
    }
    let status: i32 = answer.status.unwrap_or(1);
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status,
    };
}
