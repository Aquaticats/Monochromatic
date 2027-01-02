//! What:
//!     Builds the lines,
//!     refusal sentences and answer shape that today's destroy commands print.
//! Why:
//!     Both Beam's delete failure and its listing timeout print the same sentence,
//!     every info line carries the same timestamp shape,
//!     and every destroy's refusal is one `mvm: ` line,
//!     so the wording lives here once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/destroy-and-list.ts, machine-presence.ts and cli-failure-report.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentences quote the command's words after JavaScript trimmed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the Beam answer type whose streams a failed delete quotes.
/// What:
///     `ProgramAnswer` holds a call's exit status,
/// both streams and whether its deadline ended it.
///     Its sibling is the command words this file never reads.
/// Why:
///     Both the exit status and the two streams decide the reason sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the prefix mvm gives every machine name.
/// What:
///     `VM_PREFIX` is the text `mvm-` that every full name and failure sentence carries.
///     Its sibling is the caller's unprefixed word.
/// Why:
///     Both sentences name the full machine name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from './config.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::VM_PREFIX;

/// Import the masking of provider identifiers and addresses.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens and bounds long output.
///     Its sibling is the parser that quotes its result in failure sentences.
/// Why:
///     The failed delete's words are quoted masked,
/// as today's program prints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::mask_beam_text;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command.
/// Why:
///     The dispatcher prints the streams and status this file's refusal carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the UTC ISO 8601 timestamp formatter today's logger prints.
/// What:
///     `format_iso_millis` writes milliseconds since the epoch as `toISOString` does.
///     Its sibling is the parser that reads such a moment back.
/// Why:
///     Each info line starts with the moment it was logged at,
/// in today's exact shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date(Date.now()).toISOString();
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::format_iso_millis;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's standard output destination.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each info line reaches the output of the command's caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the clock types for logger timestamps.
/// What:
///     `SystemTime` is wall-clock time and `UNIX_EPOCH` names its zero.
///     Their sibling `Instant` is monotonic and measures spans,
/// which this file does not need.
/// Why:
///     Each info line prints the wall-clock moment it was logged at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now().
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Write one today's logger info line with the given tags and flush it.
/// What:
///     `fn write_info_line(tags: &str, message: String)` writes one line with the ISO moment and the tags
///     to standard output,
///     flushes it,
/// and ignores a failed write or flush.
///     Its siblings are `say_info_line` and `say_mvm_info_line`,
/// which build the tags.
/// Why:
///     Today's logger writes the same shape for root-tagged and command-tagged lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeInfoLine(tags: string, message: string): void { process.stdout.write(`[info] [${new Date().toISOString()}] ${tags} ${message}\n`); }
/// ```
pub(crate) fn write_info_line(
    tags: &str,
    message: String,
) {
    return write_info_line_for(&WhoAsked::of_this_process(), tags, message);
}

/// Write one today's logger info line to the output of who asked and flush it.
/// What:
///     `write_info_line_for` writes one line with the ISO moment and the tags to the caller's output,
///     and ignores a failed write or flush.
///     Its sibling `write_info_line` keeps the process value for providers not moved yet.
/// Why:
///     Each info line reaches the output of the caller this command serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeInfoLineFor(who, tags, message) { ... }
/// ```
pub(crate) fn write_info_line_for(
    who: &WhoAsked,
    tags: &str,
    message: String,
) {
    // What: milliseconds since the Unix epoch now, or zero on a clock before it.
    // Why:  today's logger formats its record's timestamp the same way.
    let millis: i64 = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(span) => i64::try_from(span.as_millis()).unwrap_or(i64::MAX),
        Err(_) => 0,
    };
    // What: the line's text with the moment in `toISOString`'s shape.
    // Why:  every other byte matches today's logged line.
    let line: String = format!("[info] [{}] {tags} {message}\n", format_iso_millis(millis));
    // What: the write's result, discarded.
    // Why:  a closed output stops no destroy.
    let _ = who.write_output(line.as_bytes());
}

/// Write one today's logger info line with the `mvm` root tag and a caller's tag.
/// What:
///     `pub(crate) fn say_info_line(tag: &str, message: String)` writes the line with the ISO moment,
///     the `mvm` tag and the caller's tag to standard output.
///     Its sibling is `say_mvm_info_line`,
/// for a line carrying only the root tag.
/// Why:
///     Today's destroy prints each line when it becomes true,
///     and a reader whose pipe is closed still leaves the machine to be ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayInfoLine(tag: string, message: string): void { process.stdout.write(`[info] [${new Date().toISOString()}] [mvm] [${tag}] ${message}\n`); }
/// ```
pub(crate) fn say_info_line(
    tag: &str,
    message: String,
) {
    return say_info_line_for(&WhoAsked::of_this_process(), tag, message);
}

/// Write one today's logger info line with the `mvm` root tag for who asked.
/// What:
///     `say_info_line_for` writes the line with the ISO moment,
///     the `mvm` tag and the caller's tag to who asked's output.
///     Its sibling `say_info_line` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server print their info lines to their own outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayInfoLineFor(who, tag, message) { who.output.write(`[info] [${new Date().toISOString()}] [mvm] [${tag}] ${message}\n`); }
/// ```
pub(crate) fn say_info_line_for(
    who: &WhoAsked,
    tag: &str,
    message: String,
) {
    return write_info_line_for(who, format!("[mvm] [{tag}]").as_str(), message);
}

/// Write one today's logger info line with the `mvm` root tag and a caller's tag to who asked's output.
/// What:
///     `say_info_line_for` writes the line with the ISO moment,
///     the `mvm` tag and the caller's tag to who asked's standard output.
///     Its sibling `say_info_line` keeps the process value for providers not moved yet.
/// Why:
///     Each info line reaches the output of the caller this command serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayInfoLineFor(who, tag, message) { who.output.write(`[info] [${new Date().toISOString()}] [mvm] [${tag}] ${message}\n`); }
/// ```
pub(crate) fn say_info_line_for(
    who: &WhoAsked,
    tag: &str,
    message: String,
) {
    return write_info_line_for(who, format!("[mvm] [{tag}]").as_str(), message);
}

/// Write one today's logger info line carrying only the `mvm` root tag to who asked's output.
/// What:
///     `say_mvm_info_line_for` writes the line with the ISO moment and `[mvm]` to who asked's standard output.
///     Its sibling is `say_info_line_for`,
///for a command-tagged line.
/// Why:
///     Each HTTPS write logs its success line to the output of the caller this command serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayMvmInfoLineFor(who, message) { who.output.write(`[info] [${new Date().toISOString()}] [mvm] ${message}\n`); }
/// ```
pub(crate) fn say_mvm_info_line_for(
    who: &WhoAsked,
    message: String,
) {
    return write_info_line_for(who, "[mvm]", message);
}

/// Build today's answer for a failure message.
/// What:
///     `pub(crate) fn refused(message: String) -> SizesAnswer` answers
///     exit status one with `mvm: ` and the message on standard error,
///     and nothing on standard output,
/// whose lines were already written.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message: string): SizesAnswer { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
pub(crate) fn refused(message: String) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("mvm: {message}\n"),
        status: 1,
    };
}

/// Build today's sentence for a destroy that did not confirm its machine gone.
/// What:
///     `pub(crate) fn destroy_not_confirmed(name: &str, reason: &str) -> String` names the full machine name,
///     the reason and both commands today's sentence gives.
///     Its sibling is `destroyNotConfirmedMessage` in the TypeScript program.
/// Why:
///     A failed or unanswered delete and a listing wait that runs out print the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destroyNotConfirmed(name: string, reason: string): string { return `the destroy of mvm-${name} did not confirm it gone: ${reason}. It may still stand and bill; check with \`mvm --backend beam list\` and end it with \`mvm --backend beam destroy ${name}\`.`; }
/// ```
pub(crate) fn destroy_not_confirmed(
    name: &str,
    reason: &str,
) -> String {
    return format!(
        "the destroy of {VM_PREFIX}{name} did not confirm it gone: {reason}. It may still stand and bill; check with `mvm --backend beam list` and end it with `mvm --backend beam destroy {name}`."
    );
}

/// Read the command's failure words when its delete fails or never answers.
/// What:
///     `pub(crate) fn rm_failure_reason(answer: &ProgramAnswer) -> String` builds the part
///     of the sentence after `beam vm rm `,
///     naming a timeout or the exit status and quoting the masked streams when there are words.
///     Its sibling is today's inline template at `destroy-and-list.ts:234-238`.
/// Why:
///     Both a failed and an unanswered delete print this exact reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rmFailureReason(answer: BeamAnswer): string { const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim()); return `beam vm rm ${answer.timedOut ? 'did not finish before its deadline' : `exited ${String(answer.status)}`}${said === '' ? '' : `: ${said}`}`; }
/// ```
pub(crate) fn rm_failure_reason(answer: &ProgramAnswer) -> String {
    // What: both streams joined in today's order and JavaScript-trimmed.
    // Why:  the sentence quotes the command's words from the two streams masked.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    // What: the masked words, empty when the command said nothing.
    // Why:  no identifier or address may reach the sentence.
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
    // What: what the status is printed as, `undefined` when a signal ended the command.
    // Why:  today's template interpolates `String(undefined)` in that case.
    let status_text: String = match answer.status {
        Some(code) => format!("{code}"),
        None => String::from("undefined"),
    };
    // What: the timeout phrase or the exit phrase.
    // Why:  today's program words the two apart.
    let how: String = if answer.timed_out {
        String::from("did not finish before its deadline")
    } else {
        format!("exited {status_text}")
    };
    if said.is_empty() {
        return format!("beam vm rm {how}");
    }
    return format!("beam vm rm {how}: {said}");
}
