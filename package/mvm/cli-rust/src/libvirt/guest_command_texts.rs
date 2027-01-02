//! What:
//!     Words every failure of a libvirt guest agent command in today's program's exact sentences.
//! Why:
//!     The refused launch,
//!     the unconfirmed start,
//!     the lost result and the unattributed result each print several lines with quoted requests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/guest-exec-errors.ts, agent-command.ts and libvirt-errors.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's messages and the agent's answer are trimmed the way JavaScript trims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = answer.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the shared command-output excerpt builder.
/// What:
///     `excerpt_of_command_output` keeps a short text whole or quotes a long text's first and last thousand UTF-16 units.
///     Its sibling is today's `excerptOfCommandOutput`.
/// Why:
///     An attribution failure shows each discarded result's two ends,
/// never megabytes of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { excerptOfCommandOutput } from './backend/command-output-excerpt.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::excerpt_of_command_output;

/// Import the start advice a virsh call that cannot reach the daemon adds.
/// What:
///     `session_daemon_advice` builds the lines naming how to start libvirt's session daemon by hand.
///     Its sibling is this module's own agent failure sentences.
/// Why:
///     A status request that found the daemon gone prints today's advice with its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sessionDaemonAdvice } from './libvirt-errors.ts';
/// ```
use crate::libvirt::libvirt_list_failure_texts::session_daemon_advice;

/// Import the chosen virsh command.
/// What:
///     `VirshTool` holds the executable,
///     leading arguments and origin today's tool lookup chose.
///     Its sibling is today's `ToolCommand`.
/// Why:
///     Every request and its failure message name this command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ToolCommand } from './libvirt-tools.ts';
/// ```
use crate::libvirt::libvirt_tool::VirshTool;

/// Size of libvirt's one answer in characters,
/// copied from the message in `package/mvm/cli/src/agent-command.ts:195`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_CHARACTERS = 4194304;
/// ```
const ANSWER_CHARACTERS: u32 = 4_194_304;

/// One finished result the agent reported without the awaited command's marker.
/// What:
///     `DiscardedResult` holds the exit status and both decoded streams.
///     Its sibling is today's `DiscardedGuestResult`.
/// Why:
///     Today's attribution failure lists these so a shell error in them is visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DiscardedGuestResult = { exitCode: number; stderr: string; stdout: string };
/// ```
pub(crate) struct DiscardedResult {
    /// Exit status the agent reported.
    pub(crate) exit_code: i32,
    /// Decoded standard error.
    pub(crate) stderr: String,
    /// Decoded standard output.
    pub(crate) stdout: String,
}

/// Build the sentence for an agent command the agent answered with an error.
/// What:
///     `reply_error_message` names the guest and the command and quotes the trimmed standard error.
///     Its sibling is today's `GuestAgentReplyError` message.
/// Why:
///     A launch refused and a forgotten process ID both quote this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `The guest agent in ${domain} answered ${commandName} with an error: ${stderr.trim()}`
/// ```
pub(crate) fn reply_error_message(
    domain: &str,
    command_name: &str,
    stderr: &str,
) -> String {
    return format!(
        "The guest agent in {domain} answered {command_name} with an error: {}",
        trim_javascript(stderr)
    );
}

/// Build the sentence for a request that got no answer.
/// What:
///     `unreachable_error_message` names the guest,
///     the command,
///     the seconds libvirt was told to wait and the trimmed standard error.
///     Its sibling is today's `GuestAgentUnreachableError` message.
/// Why:
///     A launch not confirmed and a failed status request both quote this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `No answer to ${commandName} came back from the guest agent in ${domain} (libvirt waited up to ${timeoutSeconds} seconds). virsh reported: ${stderr.trim()}`
/// ```
pub(crate) fn unreachable_error_message(
    domain: &str,
    command_name: &str,
    stderr: &str,
    timeout_seconds: u64,
) -> String {
    return format!(
        "No answer to {command_name} came back from the guest agent in {domain} (libvirt waited up to {timeout_seconds} seconds). virsh reported: {}",
        trim_javascript(stderr)
    );
}

/// Build the sentence for an answer larger than libvirt hands over.
/// What:
///     `too_large_error_message` names the guest,
///     the command,
///     the answer's size limit and the trimmed standard error.
///     Its sibling is today's `GuestAgentAnswerTooLargeError` message.
/// Why:
///     A launched command's lost result is not told apart from a lost request without this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `The guest agent in ${domain} answered ${commandName}, but the answer is larger than libvirt hands over (4194304 characters), so its content is lost. virsh reported: ${stderr.trim()}`
/// ```
pub(crate) fn too_large_error_message(
    domain: &str,
    command_name: &str,
    stderr: &str,
) -> String {
    return format!(
        "The guest agent in {domain} answered {command_name}, but the answer is larger than libvirt hands over ({ANSWER_CHARACTERS} characters), so its content is lost. virsh reported: {}",
        trim_javascript(stderr)
    );
}

/// Build the sentence for an agent answer of the wrong shape.
/// What:
///     `protocol_error_message` names the command and quotes what came back.
///     Its sibling is today's `GuestAgentProtocolError` message.
/// Why:
///     A malformed answer must not be read as a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `The guest agent answered ${commandName} with an unexpected value: ${received}`
/// ```
pub(crate) fn protocol_error_message(
    command_name: &str,
    received: &str,
) -> String {
    return format!("The guest agent answered {command_name} with an unexpected value: {received}");
}

/// Build the sentence for a launch the agent refused.
/// What:
///     `launch_refused_message` names the guest and embeds the refusal's own sentence.
///     Its sibling is today's `GuestExecLaunchError` with `mayBeRunning` false.
/// Why:
///     The caller learns that nothing ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `The guest agent in ${domain} refused to start the command, so nothing ran: ${cause.message}`
/// ```
pub(crate) fn launch_refused_message(
    domain: &str,
    cause: &str,
) -> String {
    return format!(
        "The guest agent in {domain} refused to start the command, so nothing ran: {cause}"
    );
}

/// Build the sentence for a launch whose start arrived unconfirmed.
/// What:
///     `launch_unconfirmed_message` names the guest,
///     embeds the request's own sentence and adds today's two advice lines.
///     Its sibling is today's `GuestExecLaunchError` with `mayBeRunning` true.
/// Why:
///     The command may be running,
/// so the caller is told before trying again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [`The guest agent in ${domain} did not confirm that the command started: ${cause.message}`, 'The command may or may not be running in the guest. Without a process ID its output and exit status cannot be read.', 'Check that the guest is up and that its agent answers, then run the command again if running it twice is safe.'].join('\n')
/// ```
pub(crate) fn launch_unconfirmed_message(
    domain: &str,
    cause: &str,
) -> String {
    return format!(
        "The guest agent in {domain} did not confirm that the command started: {cause}\nThe command may or may not be running in the guest. Without a process ID its output and exit status cannot be read.\nCheck that the guest is up and that its agent answers, then run the command again if running it twice is safe."
    );
}

/// Build the sentence for a virsh call that could not reach the session daemon.
/// What:
///     `session_unavailable_message` quotes the trimmed standard error and adds the start advice for the chosen tool.
///     Its sibling is today's `LibvirtSessionUnavailableError` message.
/// Why:
///     The reader learns how to start the daemon by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['virsh could not connect to libvirt\'s session daemon:', stderr.trim(), sessionDaemonAdvice(virsh)].join('\n')
/// ```
pub(crate) fn session_unavailable_message(
    tool: &VirshTool,
    stderr: &str,
) -> String {
    return format!(
        "virsh could not connect to libvirt's session daemon:\n{}\n{}",
        trim_javascript(stderr),
        session_daemon_advice(tool)
    );
}

/// Build the sentence for a started command whose status can no longer be read.
/// What:
///     `status_unavailable_message` names the guest,
///     the guest process,
///     what was observed and the last failed status request.
///     Its sibling is today's `GuestExecStatusUnavailableError` message.
/// Why:
///     The caller learns the command ran and that its result was not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [`The command started in ${domain} as guest process ${pid}, but ${reason}.`, 'Its output and exit status were not read; the command may still be running or may have finished.', `Last failed status request: ${cause.message}`].join('\n')
/// ```
pub(crate) fn status_unavailable_message(
    domain: &str,
    pid: i64,
    reason: &str,
    cause: &str,
) -> String {
    return format!(
        "The command started in {domain} as guest process {pid}, but {reason}.\nIts output and exit status were not read; the command may still be running or may have finished.\nLast failed status request: {cause}"
    );
}

/// Build the sentence for a finished result larger than libvirt hands over.
/// What:
///     `output_too_large_message` names the guest,
///     the guest process and the failed status request,
///     and says how to get large output.
///     Its sibling is today's `GuestExecOutputTooLargeError` message.
/// Why:
///     The command did run,
/// so the caller is told to redirect output to a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [`The command started in ${domain} as guest process ${pid} finished, but its output is too large for libvirt to hand over, so the output and the exit status are lost.`, 'One result may hold about 3 MiB of standard output and standard error together.', 'The command did run. To get large output, redirect it to a file in the guest and fetch the file with mvm pull.', `Status request: ${cause.message}`].join('\n')
/// ```
pub(crate) fn output_too_large_message(
    domain: &str,
    pid: i64,
    cause: &str,
) -> String {
    return format!(
        "The command started in {domain} as guest process {pid} finished, but its output is too large for libvirt to hand over, so the output and the exit status are lost.\nOne result may hold about 3 MiB of standard output and standard error together.\nThe command did run. To get large output, redirect it to a file in the guest and fetch the file with mvm pull.\nStatus request: {cause}"
    );
}

/// Describe each discarded result for an attribution failure.
/// What:
///     `describe_discarded` writes one block per result with its exit status and the two ends of each stream as JSON text.
///     Its sibling is today's `describeDiscarded`.
/// Why:
///     A shell error in a discarded result is what tells the caller what happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// discarded.map((result, index) => [`Discarded result ${index + 1}: exit status ${result.exitCode}`, `  standard output: ${JSON.stringify(excerpt(result.stdout))}`, `  standard error: ${JSON.stringify(excerpt(result.stderr))}`].join('\n')).join('\n')
/// ```
fn describe_discarded(discarded: &[DiscardedResult]) -> String {
    // What: one block per discarded result, in the order the agent reported them.
    // Why:  the failure message shows them oldest first.
    let mut blocks: Vec<String> = Vec::new();
    for (index, result) in discarded.iter().enumerate() {
        blocks.push(format!(
            "Discarded result {}: exit status {}\n  standard output: {}\n  standard error: {}",
            index + 1,
            result.exit_code,
            serde_json::to_string(&excerpt_of_command_output(result.stdout.as_str()))
                .unwrap_or_default(),
            serde_json::to_string(&excerpt_of_command_output(result.stderr.as_str()))
                .unwrap_or_default()
        ));
    }
    return blocks.join("\n");
}

/// Build the sentence for a command whose result carries no launch marker.
/// What:
///     `attribution_message` names the guest and the guest process,
///     says which case it was and quotes every discarded result and the agent's answer.
///     Its sibling is today's `GuestExecAttributionError` message.
/// Why:
///     A result without the marker belongs to another command and must not be returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new GuestExecAttributionError({ cause, discarded, domain, pid }).message
/// ```
pub(crate) fn attribution_message(
    domain: &str,
    pid: i64,
    discarded: &[DiscardedResult],
    cause: &str,
) -> String {
    // What: the opening sentence for no discarded result or for the listed ones.
    // Why:  the two cases mean different things to the caller.
    let opening: &str = if discarded.is_empty() {
        "The guest agent no longer knows that process ID and reported no finished result for it; the result was read by something else or the agent restarted."
    } else {
        "The guest agent reported the finished results listed here under that process ID, none with this command's marker line, and then no longer knew the process ID."
    };
    // What: the message lines in today's order.
    // Why:  the caller reads what happened, what that means and what to do.
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "No result in {domain} can be tied to the command started as guest process {pid}."
    ));
    lines.push(String::from(opening));
    lines.push(String::from(
        "A result without the marker belongs to an earlier command whose status was never read, or to this command when its shell stopped before running anything (for example a PowerShell text that does not parse).",
    ));
    lines.push(String::from(
        "Look for a shell error in the discarded output; otherwise run the command again if running it twice is safe.",
    ));
    if !discarded.is_empty() {
        lines.push(describe_discarded(discarded));
    }
    lines.push(format!("Agent answer: {cause}"));
    return lines.join("\n");
}
