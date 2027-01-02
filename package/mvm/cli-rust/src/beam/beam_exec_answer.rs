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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and output streams.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The exec streams its output to the caller and reads its environment from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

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
    logging_differs_from_plain_for,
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
///     and `list_timeout_ms()` is today's listing deadline.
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
    list_timeout_ms,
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
use crate::starting_programs_and_ssh::running_a_program_with_streamed_output::run_streaming_for;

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
///     `typed_exec_shell_line_from_words` turns the caller's words into one line a POSIX shell reads.
///     Its sibling is the Beam wrapper that gives that line its end marker.
/// Why:
///     Beam and Podman quote their words the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellLineFromWords } from './exec-shell.ts';
/// ```
use crate::reading_words_and_printing::shell_line_from_exec_words::typed_exec_shell_line_from_words;

/// Import Beam's output-too-large words and its streamed stderr reader.
/// What:
///     `is_beam_output_too_large` recognises Beam's message ceiling refusal,
///     and `stream_stderr` reads standard error while stripping the end marker.
///     Their sibling is the shared streaming runner that forwards standard output.
/// Why:
///     The refusal names the limit,
///     and the reader keeps the marker out of the caller's stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isBeamOutputTooLarge } from './backend/beam/beam-exec-answer.ts';
/// ```
use crate::beam::beam_streamed_stderr::{
    is_beam_output_too_large,
    stream_stderr_for,
};

/// Import the deadline,
/// wrapper script and gone-word reader of one exec.
/// What:
///     `deadline_ms` reads the streaming deadline,
///     `beam_script_with_end_marker` wraps the guest script,
///     `beam_client_ends_with_gone_words` spots Beam's gone line,
///     and `beam_gone_reason_of` maps Beam's reason words to the shared reason.
///     Their sibling is the listing this answer asks after a client end.
/// Why:
///     Every printed byte and status of a gone or broke exec comes from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommitMachineGoneSentence } from './backend/run-commit/machine-gone.ts';
/// ```
use crate::beam::beam_exec_words::{
    beam_client_ends_with_gone_words,
    beam_gone_reason_of,
    beam_script_with_end_marker,
    deadline_ms,
};

/// Import the shared fate statuses and sentences.
/// What:
///     `run_commit_machine_gone_sentence`,
///     `connection_broke_while_running_sentence` and `connection_broke_unanswered_sentence` word the three failures,
///     and the two `RUN_COMMIT_` constants carry their exit statuses.
/// Why:
///     `mvm/cli-rust` and `package/run-commit/core-rust` say these words and statuses the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommitMachineGoneSentence } from './backend/run-commit/machine-gone.ts';
/// ```
use monochromatic_mvm_command_and_machine::sentences_and_exit_statuses::{
    RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
    RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    connection_broke_unanswered_sentence,
    connection_broke_while_running_sentence,
    run_commit_machine_gone_sentence,
};

/// Ask Beam once whether the machine still runs and answer today's status and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveBeamMachineAfterClientGone({ fullName }): Promise<{ code: number; sentence: string }> { ... }
/// ```
fn gone_answer(
    who: &WhoAsked,
    full_name: &str,
    command: &BeamCommand,
) -> SizesAnswer {
    let answer = match run_with(who, command, &["vm", "list"], list_timeout_ms(who)) {
        Ok(found) => found,
        Err(_cannot_start) => {
            return SizesAnswer::Answered {
                stdout: String::new(),
                stderr: format!(
                    "{}\n",
                    connection_broke_unanswered_sentence(full_name, "Beam")
                ),
                status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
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
            return SizesAnswer::Answered {
                stdout: String::new(),
                stderr: format!(
                    "{}\n",
                    connection_broke_unanswered_sentence(full_name, "Beam")
                ),
                status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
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
        return SizesAnswer::Answered {
            stdout: String::new(),
            stderr: format!("{}\n", connection_broke_while_running_sentence(full_name)),
            status: RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
        };
    }
    let reason = match listed {
        Some(machine) => beam_gone_reason_of(machine.reason.as_deref()),
        None => Option::None,
    };
    let sentence: String =
        run_commit_machine_gone_sentence(full_name, "beam", "Beam", reason.as_ref());
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("{sentence}\n"),
        status: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
    };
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
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String], who: &WhoAsked) -> SizesAnswer` reads the name,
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
    who: &WhoAsked,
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
    if logging_differs_from_plain_for(who) {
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
    let Some(command_words) = parse_beam_command(who) else {
        return SizesAnswer::HandOver;
    };
    let command_line: String = typed_exec_shell_line_from_words(words.as_slice());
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
    // What: the caller's error stream, carried into the reader thread.
    // Why:  the stderr reader forwards command errors to this caller's error stream.
    let error_who: WhoAsked = who.clone();
    let answer: StreamingAnswer = match run_streaming_for(
        who,
        command_words.executable.as_str(),
        command_words.leading.as_slice(),
        BEAM_REMEDY,
        args.as_slice(),
        deadline_ms(who),
        move |pipe, progress| return stream_stderr_for(&error_who, pipe, progress),
        Option::None,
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
        let combined: String = format!("{stderr_text}{stdout_text}");
        let said: String = mask_beam_text(trim_javascript(combined.as_str()));
        let message: String = if said.is_empty() {
            String::from("the beam command for vm exec did not finish before its deadline")
        } else {
            format!(
                "the beam command for vm exec did not finish before its deadline; it said: {said}"
            )
        };
        return refused(message);
    }
    let client_text: &str = if answer.saw_command_end_marker {
        answer.stderr_after_command_end.as_str()
    } else {
        stderr_text
    };
    if beam_client_ends_with_gone_words(client_text) {
        return gone_answer(who, full_name.as_str(), &command_words);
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
