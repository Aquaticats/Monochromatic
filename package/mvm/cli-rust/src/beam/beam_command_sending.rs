//! What:
//!     Sends one guest script once to a Beam machine with `beam vm exec`,
//!     passes its output on byte for byte while it comes,
//!     and answers what came of that one sending.
//! Why:
//!     A run-commit guest phase must know whether its command ended,
//!     whether the connection broke,
//!     or whether nothing was answered,
//!     before a later half of this work watches the start and sends again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/stream-beam-command.ts and beam-command-sending.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder and streams.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The sending reads its environment and streams from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     The guest status file's text is trimmed the way today's program trims it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the provider-neutral outcome type,
/// sentences and statuses.
/// What:
///     `GuestCommandOutcome` answers exited,
/// connection-lost or unanswered,
///     `RunCommitMachineGoneReason` says why a machine is gone,
///     the sentence builders word a gone machine and a broke connection,
///     and the status numbers name today's run endings.
///     Their siblings are the guest script builders of the same crate,
///     which this file does not need.
/// Why:
///     What one sending came to is run-commit's vocabulary,
///     and no provider name belongs in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandOutcomeOf, runCommitMachineGoneSentence } from '../run-commit/connection-lost.ts';
/// ```
use monochromatic_mvm_command_and_machine::sentences_and_exit_statuses::{
    CONNECTION_LOST_EXIT_STATUS,
    GuestCommandOutcome,
    RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    RunCommitMachineGoneReason,
    connection_broke_unanswered_sentence,
    connection_broke_while_running_sentence,
    guest_command_outcome_of,
    run_commit_command_was_lost,
    run_commit_machine_gone_sentence,
};

/// Import the shared Beam runner and its remedy sentence.
/// What:
///     `BeamCommand` and `BEAM_REMEDY` name the configured client and its missing-program advice,
///     and `run_with` makes one `--json` call with a deadline.
///     Their sibling is this module's streaming call.
/// Why:
///     The streaming sending and the short status question start the same configured client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCommand } from './config.ts';
/// ```
use crate::beam::beam_list_command::{
    BEAM_REMEDY,
    BeamCommand,
    run_with,
};

/// Import the end-marker wrapper,
/// gone-words check,
/// deadline words and gone listing resolution shared with `beam exec`.
/// What:
///     `beam_script_with_end_marker` wraps the script so its end stands in standard error,
///     `beam_client_ends_with_gone_words` spots Beam's own gone line,
///     `deadline_message` words a deadline,
///     and `gone_resolution` asks the listing once after gone words.
///     Their sibling is `exec`'s own answer,
///     which words the same resolution for its callers.
/// Why:
///     Both streaming calls strip the marker,
/// spot the same gone words and ask the same listing,
/// so the pieces stand in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamScriptWithEndMarker, beamClientEndsWithGoneWords } from './beam-client-end.ts';
/// ```
use crate::beam::beam_exec_words::{
    GoneKind,
    beam_client_ends_with_gone_words,
    beam_script_with_end_marker,
    deadline_message,
    deadline_ms,
    gone_resolution,
};

/// Import the configured Beam client reader.
/// What:
///     `parse_beam_command` reads the client executable and its leading words from the environment.
///     Its sibling is `run_with`,
///     which runs one captured Beam call.
/// Why:
///     One sending takes only a machine name and a script,
///     so it reads the configured client itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCommand } from './config.ts';
/// ```
use crate::beam::beam_list_command::parse_beam_command;

/// Import the machine name prefix.
/// What:
///     `VM_PREFIX` is the prefix Beam knows every machine by.
///     Its sibling is the full name builder on run-commit's side,
///     which adds the same prefix.
/// Why:
///     The listing names the machine with this prefix before the plain name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fullBeamNameOf } from '../run-commit/commit-source.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::VM_PREFIX;

/// Import the end-marker stderr reader and the output-size check.
/// What:
///     `stream_stderr_forwarding_client_lines` forwards standard error without
///     the end marker and keeps every other line,
///     and `is_beam_output_too_large` recognises Beam's message ceiling refusal.
///     Their sibling is the shared streaming runner,
///     which forwards standard output without reading it here.
/// Why:
///     Today's run-commit sending passes the client's own lines on,
///     and its refusal must be told from the command's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forwardBeamStderr } from './beam-stream-stderr.ts';
/// ```
use crate::beam::beam_streamed_stderr::{
    is_beam_output_too_large,
    stream_stderr_forwarding_client_lines_for,
};

/// Import the streaming runner that hears a first output.
/// What:
///     `run_streaming_with_first_output` starts one program,
/// forwards both pipes as bytes arrive and calls the place once when output first comes.
///     Its sibling is `run_streaming`,
///     which answers the same without a first-output place.
/// Why:
///     A later start watch wakes on the first sign instead of a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnBeamSending } from './beam-command-sending.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_streamed_output::run_streaming_for;

/// Import the streaming answer type and its write refusal sentence.
/// What:
///     `StreamingAnswer` carries the status,
/// the deadline flag,
/// the marker fields and both tails,
///     and `standard_output_write_message` words a failed write of the caller's output.
///     Their sibling is the shared pump's fuller answer.
/// Why:
///     Every field below decides an exit,
/// a deadline,
/// a gone machine or an output refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the record spawnBeamSending's streams collect
/// ```
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    StreamingAnswer,
    standard_output_write_message,
};

/// Import the JSON value type for the status question's answer.
/// What:
///     `Value` is one parsed JSON tree.
///     Its sibling is the text the `run_with` call captured.
/// Why:
///     The status question answers JSON whose stdout field holds the guest status file's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = JSON.parse(stdout);
/// ```
use serde_json::Value;

/// Guest file holding a streamed command's exit status,
/// copied from `RUN_COMMIT_COMMAND_STATUS_PATH` in
/// `package/mvm/cli/src/backend/run-commit/run-commit-command-status.ts:25`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_COMMAND_STATUS_PATH = '/root/.mvm/command-status';
/// ```
const RUN_COMMIT_COMMAND_STATUS_PATH: &str = "/root/.mvm/command-status";

/// Sentence for a refused long output whose guest left no status file,
/// copied from `BEAM_COMMAND_STATUS_LOST_MESSAGE` in `package/mvm/cli/src/backend/beam/stream-beam-command.ts:49`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_COMMAND_STATUS_LOST_MESSAGE = 'the command at Beam printed output larger than Beam passes on, and the machine left no exit status file, so its exit status was lost; write its output to a file in the guest and bring that back with `--pull` of `mvm run-commit`';
/// ```
const BEAM_COMMAND_STATUS_LOST_MESSAGE: &str = "the command at Beam printed output larger than Beam passes on, and the machine left no exit status file, so its exit status was lost; write its output to a file in the guest and bring that back with `--pull` of `mvm run-commit`";

/// Longest one short question to the machine may take,
/// copied from `MACHINE_QUESTION_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/beam-machine-question.ts:32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_QUESTION_TIMEOUT_MS = 15_000;
/// ```
const MACHINE_QUESTION_TIMEOUT_MS: u64 = 15_000;

/// Environment variable overriding the machine question bound,
/// copied from `MACHINE_QUESTION_TIMEOUT_ENV` in `package/mvm/cli/src/backend/beam/beam-machine-question.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_QUESTION_TIMEOUT_ENV = 'MVM_BEAM_MACHINE_QUESTION_TIMEOUT_MS';
/// ```
const MACHINE_QUESTION_TIMEOUT_ENV: &str = "MVM_BEAM_MACHINE_QUESTION_TIMEOUT_MS";

/// Read the machine question bound from its environment override,
/// or answer today's fifteen-second bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questionTimeoutMs = millisecondsFromEnv({ fallback: MACHINE_QUESTION_TIMEOUT_MS, name: MACHINE_QUESTION_TIMEOUT_ENV });
/// ```
pub(crate) fn question_timeout_ms(who: &WhoAsked) -> u64 {
    return crate::reading_words_and_printing::positive_milliseconds_from_the_environment::positive_milliseconds_for(who, MACHINE_QUESTION_TIMEOUT_ENV, MACHINE_QUESTION_TIMEOUT_MS);
}

/// Parse one guest status text into an exit status.
/// What:
///     `fn status_from_text` answers the status only when the trimmed text
///     is that status's own digits and fits zero to 255.
///     Its sibling is the status question below,
///     which hands this text in.
/// Why:
///     A status file holding anything else stands for no status at all,
///     as today's reader rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandStatusFromText(text: string): number | undefined { ... }
/// ```
fn status_from_text(text: &str) -> Option<i32> {
    let trimmed: &str = trim_javascript(text);
    if trimmed.is_empty() {
        return Option::None;
    }
    let parsed: i32 = match trimmed.parse::<i32>() {
        Ok(found) => found,
        Err(_not_a_number) => return Option::None,
    };
    if !(0..=255).contains(&parsed) || parsed.to_string() != trimmed {
        return Option::None;
    }
    return Some(parsed);
}

/// Ask the guest for the status file one refused long output left.
/// What:
///     `fn status_after_refusal` runs one short `--json` exec reading the status path and answers its status,
/// or nothing when no readable status stood.
///     Its sibling is `send_script_once_to_beam` below,
///     which asks only after Beam's refusal words.
/// Why:
///     The guest command finished and wrote its status in the guest,
///     even though its output never reached this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await streamedCommandStatusOnBeam({ name, questionTimeoutMs });
/// ```
fn status_after_refusal(
    who: &WhoAsked,
    command_words: &BeamCommand,
    full_name: &str,
    question_timeout_ms: u64,
) -> Option<i32> {
    // What: the short exec's shell words, reading the status path.
    // Why:  the refusal words name no guest file, so the path stands here.
    let cat_words: String = format!("cat -- '{RUN_COMMIT_COMMAND_STATUS_PATH}'");
    let args: Vec<&str> = vec![
        "vm",
        "exec",
        "--cwd",
        "/root",
        full_name,
        "--",
        "sh",
        "-c",
        cat_words.as_str(),
    ];
    let answer = run_with(who, command_words, args.as_slice(), question_timeout_ms).ok()?;
    if answer.timed_out || answer.status != Some(0) {
        return Option::None;
    }
    let parsed: Value = serde_json::from_str(answer.stdout.as_str()).ok()?;
    let held: &str = parsed.get("stdout")?.as_str()?;
    return status_from_text(held);
}

/// Wrap one guest exit status the way today's port wraps it.
/// What:
///     `fn outcome_of_code` answers a lost-status connection-lost outcome
///     for 121,
/// 122 and 123,
///     and today's classifier for every other status.
///     Its sibling is `guest_command_outcome_of` in command-and-machine-rust.
/// Why:
///     A status the run ends with on its own is never the command's answer,
///     while 255 stays the transport's own word for a lost connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (runCommitCommandWasLost(code)) return { code, detail: `the command stream ended with status ${code}`, kind: 'connection-lost' };
/// return guestCommandOutcomeOf({ code, detail: `beam vm exec exited ${code}` });
/// ```
fn outcome_of_code(code: i32) -> GuestCommandOutcome {
    if run_commit_command_was_lost(code) {
        return GuestCommandOutcome::ConnectionLost {
            code: Some(code),
            gone_reason: if code == RUN_COMMIT_MACHINE_GONE_EXIT_STATUS {
                Some(RunCommitMachineGoneReason::Unknown)
            } else {
                Option::None
            },
            detail: format!("the command stream ended with status {code}"),
        };
    }
    let detail: String = format!("beam vm exec exited {code}");
    return guest_command_outcome_of(code, Some(detail.as_str()));
}

/// Send one guest script once to a Beam machine and answer what came of it.
/// What:
///     `pub(crate) fn send_script_once_to_beam` wraps `script` with the end marker,
/// streams one `beam vm exec` call to its deadline,
/// forwards standard output unchanged and standard error without the marker,
///     calls `on_first_output` once when output first comes,
///     asks the listing once when the client's own lines end with gone words and prints that sentence,
///     asks the guest for its status file when Beam refused the output,
///     and answers one provider-neutral outcome.
///     Its sibling is `exec`'s answer in `beam_exec_answer.rs`,
///     which words the same streaming for a plain exec caller.
/// Why:
///     A caller deciding whether a command started,
/// ended or was lost needs those three answers apart,
/// from one sending,
/// before any watching or sending again happens around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const code = await streamBeamCommand({ name, words });
/// ```
pub(crate) fn send_script_once_to_beam(
    who: &WhoAsked,
    name: &str,
    script: &str,
    on_first_output: &mut dyn FnMut(),
) -> GuestCommandOutcome {
    let Some(command_words) = parse_beam_command(who) else {
        return GuestCommandOutcome::Unanswered {
            detail: String::from("beamCommand answered no executable"),
        };
    };
    let full_name: String = format!("{VM_PREFIX}{name}");
    let question_timeout_ms: u64 = question_timeout_ms(who);
    // What: the words after `--`: a shell whose script carries the end marker.
    // Why:  standard error then tells the guest's own end from the client's lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = withBeamStreamEndMarker({ words: ['sh', '-c', script] });
    // ```
    let wrapped: String = beam_script_with_end_marker(script);
    // What: Beam's fixed streaming words before the machine name.
    // Why:  today's sending asks for no input and runs in `/root`.
    let args: Vec<String> = vec![
        String::from("--no-input"),
        String::from("vm"),
        String::from("exec"),
        String::from("--cwd"),
        String::from("/root"),
        full_name.clone(),
        String::from("--"),
        String::from("sh"),
        String::from("-c"),
        wrapped,
    ];
    // What: what one sending answered, or the sentence that it never started.
    // Why:  a client that cannot start leaves no status to read.
    // What: the caller's error stream, carried into the reader thread.
    // Why:  the stderr reader forwards client lines to this caller's error stream.
    let error_who: WhoAsked = who.clone();
    let answer: StreamingAnswer = match run_streaming_for(
        who,
        command_words.executable.as_str(),
        command_words.leading.as_slice(),
        BEAM_REMEDY,
        args.as_slice(),
        deadline_ms(who),
        move |pipe, progress| {
            return stream_stderr_forwarding_client_lines_for(&error_who, pipe, progress);
        },
        Some(on_first_output),
    ) {
        Ok(found) => found,
        Err(message) => {
            return GuestCommandOutcome::Unanswered {
                detail: message,
            };
        }
    };
    if let Some(reason) = answer.stdout_write_error.as_deref() {
        return GuestCommandOutcome::Unanswered {
            detail: standard_output_write_message(reason),
        };
    }
    let stderr_text: &str = answer.stderr_tail.as_str();
    let stdout_text: &str = answer.stdout_tail.as_str();
    if answer.timed_out {
        return GuestCommandOutcome::Unanswered {
            detail: deadline_message(stderr_text, stdout_text),
        };
    }
    // What: the client's own lines, after the marker when it arrived.
    // Why:  the guest's own words naming the same loss stay command output.
    let client_text: &str = if answer.saw_command_end_marker {
        answer.stderr_after_command_end.as_str()
    } else {
        stderr_text
    };
    if beam_client_ends_with_gone_words(client_text) {
        let resolution = gone_resolution(who, full_name.as_str(), &command_words);
        let sentence: String = match resolution.kind {
            GoneKind::Unanswered => {
                connection_broke_unanswered_sentence(full_name.as_str(), "Beam")
            }
            GoneKind::StillRuns => connection_broke_while_running_sentence(full_name.as_str()),
            GoneKind::MachineGone => run_commit_machine_gone_sentence(
                full_name.as_str(),
                "beam",
                "Beam",
                resolution.reason.as_ref(),
            ),
        };
        // What: the gone sentence on the caller's error stream.
        // Why:  today's sending prints it before answering the outcome.
        let _written = who.write_error(format!("{sentence}\n").as_bytes());
        return GuestCommandOutcome::ConnectionLost {
            code: Some(resolution.status),
            gone_reason: resolution.reason,
            detail: format!("the command stream ended with status {}", resolution.status),
        };
    }
    if is_beam_output_too_large(stderr_text) {
        return match status_after_refusal(
            who,
            &command_words,
            full_name.as_str(),
            question_timeout_ms,
        ) {
            Some(code) => outcome_of_code(code),
            Option::None => GuestCommandOutcome::Unanswered {
                detail: String::from(BEAM_COMMAND_STATUS_LOST_MESSAGE),
            },
        };
    }
    return match answer.status {
        Some(code) => outcome_of_code(code),
        // What: the transport's own lost status through today's classifier.
        // Why:  a client that died mid-stream answered no status of its own.
        Option::None => guest_command_outcome_of(CONNECTION_LOST_EXIT_STATUS, Option::None),
    };
}

/// Controls for `send_script_once_to_beam` against the Beam stand-in.
#[cfg(all(test, unix))]
#[path = "beam_command_sending_tests.rs"]
mod tests;
