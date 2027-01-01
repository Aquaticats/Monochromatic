//! What:
//!     Runs one shell command in a Linux libvirt guest through the QEMU guest agent and
//!     words every answer today's program prints for it.
//! Why:
//!     The guest agent keeps a finished command's result by process ID alone,
//!     so each command prints a fresh marker line first and only a result carrying that marker is returned,
//!     and every failure names the guest,
//!     the request and what virsh reported.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/guest-exec.ts, guest-exec-marked-run.ts, guest-exec-status.ts,
//! // agent-command.ts and guest-exec-errors.ts
//! ```

/// Import the JSON value type that reads a guest agent answer.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses an answer of another shape with its own message.
/// Why:
///     Today's program checks each field by hand and names the unexpected value in its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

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

/// Import the clock span and the moment used by the unanswered-status bound.
/// What:
///     `Instant` measures elapsed time and `Duration` names a span.
///     Their sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     The unanswered-status bound is five minutes after the first unanswered request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the call reading the clock that names the fallback marker's bytes.
/// What:
///     `SystemTime::now` reads the wall clock and `UNIX_EPOCH` its zero,
///     used when no device supplies random bytes.
///     Its sibling `Instant` cannot be compared with a zero moment.
/// Why:
///     A host without `/dev/urandom` still needs a marker no earlier launch printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = Date.now();
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the filesystem call that reads random bytes from the system device.
/// What:
///     `std::fs::File::open` opens a path for reading.
///     Its sibling `std::io::Read::read_exact` fills the marker's bytes.
/// Why:
///     Today's marker is 16 random bytes printed in hexadecimal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomBytes } from 'node:crypto';
/// ```
use std::fs::File;

/// Import the byte reader that fills the marker buffer.
/// What:
///     `Read::read_exact` fills every byte of a slice.
///     Its sibling `Read::read` may fill only part of it.
/// Why:
///     The marker needs all sixteen random bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = randomBytes(16);
/// ```
use std::io::Read as _;

/// Import the process identifier that the fallback marker mixes in.
/// What:
///     `std::process::id` answers this process's number.
///     Its sibling `std::process::abort` ends the process.
/// Why:
///     Two processes at the same instant still get different fallback markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = process.pid;
/// ```
use std::process;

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
use crate::beam_text_masking::excerpt_of_command_output;

/// Import the libvirt connection words shared with the listing.
/// What:
///     `LIBVIRT_URI` is the session daemon's address,
///     `VIRSH_DEADLINE_MS` the listing's own deadline,
///     `virsh_env` forces libvirt's language and forbids on-demand start,
///     `invoked_words` builds the command line a failure names.
///     Their sibling is today's `LIBVIRT_URI`,
/// `VIRSH_DEADLINE_MS` and `libvirtEnv`.
/// Why:
///     Every virsh call of this crate asks the same session daemon with the same environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBVIRT_URI } from './config.ts';
/// ```
use crate::libvirt_list_command::{
    LIBVIRT_URI,
    VIRSH_DEADLINE_MS,
    invoked_words,
    virsh_env,
};

/// Import the two virsh failure messages the listing shares.
/// What:
///     `unresponsive_message` builds today's stopped-at-deadline sentence,
///     and `session_daemon_advice` the start advice a missing daemon adds.
///     Their sibling is the agent's own "no answer" sentence built here.
/// Why:
///     A virsh stopped at its deadline and a daemon that cannot be reached print today's same lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LibvirtUnresponsiveError, sessionDaemonAdvice } from './libvirt-errors.ts';
/// ```
use crate::libvirt_list_failure_texts::{
    session_daemon_advice,
    unresponsive_message,
};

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
use crate::libvirt_tool::VirshTool;

/// Import the shared runner of one program with a deadline.
/// What:
///     `run_program` starts a program with its words and environment,
///     stops it at the deadline and answers its streams and status.
///     Its sibling is today's `spawn`,
///which trims the output and raises typed errors.
/// Why:
///     Each guest agent request is one virsh run with a deadline of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
use crate::running_a_program_with_a_deadline::run_program;

/// Import the shell-line builder shared with Beam's and Podman's exec.
/// What:
///     `shell_line_from_words` turns the caller's words into one line a Linux guest's POSIX shell reads.
///     Its sibling is today's `shellLineFromWords` with its Windows join.
/// Why:
///     One word stays the whole shell line and several are quoted into words of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellLineFromWords } from './exec-shell.ts';
/// ```
use crate::shell_line_from_exec_words::shell_line_from_words;

/// Longest one guest agent request may wait in libvirt,
/// copied from `agentCallTimeoutSeconds` in `package/mvm/cli/src/guest-exec.ts:95`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const agentCallTimeoutSeconds = 60;
/// ```
const AGENT_CALL_TIMEOUT_SECONDS: u64 = 60;

/// Seconds virsh gets on top of the agent timeout before the call counts as stuck,
/// copied from `VIRSH_MARGIN_SECONDS` in `package/mvm/cli/src/agent-command.ts:384`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIRSH_MARGIN_SECONDS = 30;
/// ```
const VIRSH_MARGIN_SECONDS: u64 = 30;

/// Milliseconds between two status requests while the command runs,
/// copied from `pollIntervalMs` in `package/mvm/cli/src/guest-exec.ts:96`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pollIntervalMs = 250;
/// ```
const POLL_INTERVAL_MS: u64 = 250;

/// Milliseconds of unanswered status requests in a row after which the run gives up,
/// copied from `unresponsiveLimitMs` in `package/mvm/cli/src/guest-exec.ts:97`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unresponsiveLimitMs = 300_000;
/// ```
const UNRESPONSIVE_LIMIT_MS: u128 = 300_000;

/// Text libvirt puts in front of an error the guest agent itself returned,
/// copied from `AGENT_ANSWERED_WITH_ERROR` in `package/mvm/cli/src/agent-command.ts:350`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AGENT_ANSWERED_WITH_ERROR = 'unable to execute QEMU agent command';
/// ```
const AGENT_ANSWERED_WITH_ERROR: &str = "unable to execute QEMU agent command";

/// Text libvirt prints when the agent's answer exceeds what its remote protocol carries,
/// copied from `ANSWER_TOO_LARGE` in `package/mvm/cli/src/agent-command.ts:357`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_TOO_LARGE = 'Unable to encode message payload';
/// ```
const ANSWER_TOO_LARGE: &str = "Unable to encode message payload";

/// Text virsh prints first when it cannot reach libvirt at all,
/// copied from `CANNOT_CONNECT_TEXT` in `package/mvm/cli/src/libvirt-errors.ts:20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANNOT_CONNECT_TEXT = 'failed to connect to the hypervisor';
/// ```
const CANNOT_CONNECT_TEXT: &str = "failed to connect to the hypervisor";

/// State text used when libvirt cannot report the domain's state,
/// copied from `STATE_UNKNOWN_TO_LIBVIRT` in `package/mvm/cli/src/guest-exec-status.ts:293`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_UNKNOWN_TO_LIBVIRT = 'unknown to libvirt';
/// ```
const STATE_UNKNOWN_TO_LIBVIRT: &str = "unknown to libvirt";

/// Exit status base for a command a signal ended,
/// copied from `SIGNAL_EXIT_BASE` in `package/mvm/cli/src/guest-exec-status.ts:78`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_EXIT_BASE = 128;
/// ```
const SIGNAL_EXIT_BASE: i64 = 128;

/// Size of libvirt's one answer in characters,
/// copied from the message in `package/mvm/cli/src/agent-command.ts:195`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_CHARACTERS = 4194304;
/// ```
const ANSWER_CHARACTERS: u32 = 4_194_304;

/// Fixed start of every launch marker,
/// copied from `MARKER_PREFIX` in `package/mvm/cli/src/exec-shell.ts:268`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_PREFIX = 'mvm-exec-marker-';
/// ```
const MARKER_PREFIX: &str = "mvm-exec-marker-";

/// What running one command in the guest came to.
/// What:
///     `Executed` holds the command's own streams and exit status,
///     `Failed` the message today's program prints under `mvm: ` with status one,
///     and `HandOver` asks main to run today's program instead.
///     Its sibling is today's `ExecResult` or the error its run throws.
/// Why:
///     The dispatching module needs one finished result or one failure message from the guest agent run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestCommandOutcome = { kind: 'executed'; stdout: string; stderr: string; exitCode: number } | { kind: 'failed'; message: string } | { kind: 'handOver' };
/// ```
pub(crate) enum GuestCommandOutcome {
    /// The command finished with these streams and status.
    Executed {
        /// Decoded standard output after the marker line.
        stdout: String,
        /// Decoded standard error.
        stderr: String,
        /// The command's exit status.
        exit_code: i32,
    },
    /// The run failed with these words for today's `mvm: ` line.
    Failed {
        /// Failure message without the `mvm: ` prefix.
        message: String,
    },
    /// This program does not answer this call itself.
    HandOver,
}

/// What one guest agent request answered.
/// What:
///     `Answer` holds virsh's trimmed standard output,
///     the failure kinds hold virsh's standard error,
///     and `TimedOut` holds the deadline sentence.
///     Its sibling is today's `GuestAgentReplyError`,
///`GuestAgentUnreachableError`,
///`GuestAgentAnswerTooLargeError` and `LibvirtUnresponsiveError`.
/// Why:
///     The three failures are told apart by the text virsh printed,
///     and each becomes a different sentence for the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AgentAnswer = { kind: 'answer'; stdout: string } | { kind: 'replyError'; stderr: string } | { kind: 'tooLarge'; stderr: string } | { kind: 'unreachable'; stderr: string } | { kind: 'sessionUnavailable'; stderr: string } | { kind: 'timedOut'; message: string };
/// ```
enum AgentAnswer {
    /// The agent answered.
    Answer {
        /// Trimmed standard output virsh printed.
        stdout: String,
    },
    /// The agent itself answered with an error.
    ReplyError {
        /// Untrimmed standard error virsh printed.
        stderr: String,
    },
    /// The answer is larger than libvirt hands over.
    TooLarge {
        /// Untrimmed standard error virsh printed.
        stderr: String,
    },
    /// No answer arrived.
    Unreachable {
        /// Untrimmed standard error virsh printed.
        stderr: String,
    },
    /// virsh could not connect to libvirt's session daemon.
    SessionUnavailable {
        /// Untrimmed standard error virsh printed.
        stderr: String,
    },
    /// virsh was still running at its deadline.
    TimedOut {
        /// Today's sentence for a stopped virsh.
        message: String,
    },
}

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
struct DiscardedResult {
    /// Exit status the agent reported.
    exit_code: i32,
    /// Decoded standard error.
    stderr: String,
    /// Decoded standard output.
    stdout: String,
}

/// Build a marker no earlier launch can have printed.
/// What:
///     `fresh_marker` fills 16 bytes from `/dev/urandom`,
///     or from the clock and this process's number when that device cannot be read,
///     and prints them as lowercase hexadecimal after the fixed prefix.
///     Its sibling is today's `createExecMarker`.
/// Why:
///     Each launch's result is told apart by this marker alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marker = `mvm-exec-marker-${randomBytes(16).toString('hex')}`;
/// ```
fn fresh_marker() -> String {
    // What: the sixteen marker bytes, zeros until filled.
    // Why:  `read_exact` writes every byte of this buffer.
    let mut bytes: [u8; 16] = [0; 16];
    // What: whether the system device supplied the bytes.
    // Why:  a missing or unreadable device falls back to the clock.
    let mut filled: bool = false;
    if let Ok(mut source) = File::open("/dev/urandom") {
        filled = source.read_exact(&mut bytes).is_ok();
    }
    if !filled {
        // What: the clock's nanoseconds mixed with this process's number.
        // Why:  two processes at the same instant still differ.
        let mut state: u64 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|span| {
                return span.as_nanos() as u64;
            })
            .unwrap_or(0)
            ^ ((u64::from(process::id())) << 32);
        for chunk in bytes.chunks_mut(8) {
            // What: a new state word from the previous one.
            // Why:  each eight-byte chunk needs different bytes.
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            chunk.copy_from_slice(&state.to_le_bytes()[..chunk.len()]);
        }
    }
    // What: the marker text, prefix then each byte as two lowercase hex digits.
    // Why:  both shells take such text inside single quotes without escaping.
    let mut marker: String = String::from(MARKER_PREFIX);
    for byte in bytes {
        marker.push_str(format!("{byte:02x}").as_str());
    }
    return marker;
}

/// Quote one text as a JSON string with every non-ASCII character escaped.
/// What:
///     `ascii_json_string` serializes `text` as JSON,
///     then writes each character above `~` as a `\uXXXX` escape,
///     using a surrogate pair beyond U+FFFF.
///     Its sibling is today's `asciiJson`.
/// Why:
///     The agent request travels as one command-line argument of virsh,
///     and ASCII keeps it independent of the locale virsh runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = asciiJson(value).replace(/[^\x00-\x7e]/g, (c) => escape(c));
/// ```
fn ascii_json_string(text: &str) -> String {
    // What: the text as one JSON string, non-ASCII characters still literal.
    // Why:  the next loop escapes them the way today's program does.
    let quoted: String = serde_json::to_string(text).unwrap_or_default();
    // What: the escaped JSON string built so far.
    // Why:  each non-ASCII character is written as its UTF-16 escapes.
    let mut ascii: String = String::with_capacity(quoted.len());
    for character in quoted.chars() {
        if character <= '\u{7e}' {
            ascii.push(character);
            continue;
        }
        // What: the UTF-16 unit or surrogate pair of this character.
        // Why:  today's escape writes one `\uXXXX` per unit.
        let mut units: [u16; 2] = [0; 2];
        for unit in character.encode_utf16(&mut units) {
            ascii.push_str(format!("\\u{unit:04x}").as_str());
        }
    }
    return ascii;
}

/// Decode one base64 option of a status answer as UTF-8 text.
/// What:
///     `decode_base64_text` reads every base64 digit and ignores any other character,
///     then decodes the bytes as UTF-8 with replacement characters for invalid sequences.
///     Its sibling is today's `decodeBase64` and Node's `Buffer.from(encoded, 'base64').toString('utf8')`.
/// Why:
///     The guest agent sends both captured streams base64-encoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = Buffer.from(encoded, 'base64').toString('utf8');
/// ```
fn decode_base64_text(encoded: &str) -> String {
    // What: the decoded bytes collected so far.
    // Why:  UTF-8 decoding happens once all bytes are ready.
    let mut bytes: Vec<u8> = Vec::with_capacity(encoded.len() * 3 / 4);
    // What: the base64 digits not yet turned into bytes, six bits each.
    // Why:  one byte takes eight bits, so digits are consumed as they fill one.
    let mut buffer: u32 = 0;
    // What: how many bits of `buffer` are still unused.
    // Why:  a byte is pushed only once eight bits are there.
    let mut bits: u32 = 0;
    for byte in encoded.bytes() {
        // What: this character's six-bit value, or nothing for `=` and any non-digit.
        // Why:  Node's base64 decoder skips every character outside the alphabet.
        let Some(value) = base64_value(byte) else {
            continue;
        };
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(((buffer >> bits) & 0xFF) as u8);
        }
    }
    return String::from_utf8_lossy(bytes.as_slice()).into_owned();
}

/// Read one character's base64 value.
/// What:
///     `base64_value` maps `A` to `Z`,
/// `a` to `z`,
/// `0` to `9`,
/// `+` and `/` to 0 through 63.
///     Its sibling is `base64_alphabet_letter`,
/// which writes a value back.
/// Why:
///     The decoder needs the value of each base64 character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/'.indexOf(character);
/// ```
fn base64_value(byte: u8) -> Option<u32> {
    // What: `Some` wraps the six-bit value, `None` marks a character outside the alphabet.
    // Why:  the decoder skips characters without a value.
    return match byte {
        b'A'..=b'Z' => Some(u32::from(byte - b'A')),
        b'a'..=b'z' => Some(u32::from(byte - b'a') + 26),
        b'0'..=b'9' => Some(u32::from(byte - b'0') + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
}

/// Write one JSON value as compact text.
/// What:
///     `value_text` serializes a parsed JSON value with no spaces.
///     Its sibling is the message text a raw answer string carries.
/// Why:
///     Today's protocol failure embeds the answer the way `JSON.stringify` writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const received = JSON.stringify(answer);
/// ```
fn value_text(value: &Value) -> String {
    return serde_json::to_string(value).unwrap_or_default();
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
fn reply_error_message(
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
fn unreachable_error_message(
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
fn too_large_error_message(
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
fn protocol_error_message(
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
fn launch_refused_message(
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
fn launch_unconfirmed_message(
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
fn session_unavailable_message(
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
fn status_unavailable_message(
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
fn output_too_large_message(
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
fn attribution_message(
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

/// Send one guest agent command to the domain through virsh.
/// What:
///     `agent_request` runs `virsh --connect qemu-agent-command --timeout <seconds> <domain> <payload>`
///     with libvirt's environment and a deadline of the timeout plus the margin,
///     and classifies the answer by what virsh printed.
///     Its sibling is today's `agentCommand` around one `virsh` call.
/// Why:
///     Every agent request has the same shape,
/// environment and failure kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function agentRequest(tool, domain, payload, timeoutSeconds): Promise<AgentAnswer> { ... }
/// ```
fn agent_request(
    tool: &VirshTool,
    domain: &str,
    payload: &str,
    timeout_seconds: u64,
) -> AgentAnswer {
    // What: the timeout in seconds as virsh's argument reads it.
    // Why:  virsh takes the number as text.
    let timeout_text: String = timeout_seconds.to_string();
    // What: the words after virsh's executable and leading arguments.
    // Why:  today's `invoked` puts the connection first, then the agent command.
    let args: [&str; 7] = [
        "--connect",
        LIBVIRT_URI,
        "qemu-agent-command",
        "--timeout",
        timeout_text.as_str(),
        domain,
        payload,
    ];
    // What: the milliseconds virsh may run before this run kills it.
    // Why:  a stuck virsh must not hold the caller without an end.
    let deadline_ms: u64 = (timeout_seconds + VIRSH_MARGIN_SECONDS) * 1_000;
    let env_entries = virsh_env();
    // What: virsh's finished answer, or the error that kept it from starting.
    // Why:  both outcomes are classified into today's failure kinds.
    let answer = match run_program(
        tool.executable.as_str(),
        tool.leading.as_slice(),
        args.as_slice(),
        env_entries.as_slice(),
        Some(deadline_ms),
    ) {
        Ok(finished) => finished,
        Err(cannot_start) => {
            return AgentAnswer::Unreachable {
                stderr: cannot_start.to_string(),
            };
        }
    };
    if answer.timed_out {
        // What: the full command line today's stopped-at-deadline sentence names.
        // Why:  the sentence quotes the call's words, cutting a long argument.
        let invoked: Vec<String> = invoked_words(tool, args.as_slice());
        return AgentAnswer::TimedOut {
            message: unresponsive_message(tool, invoked.as_slice(), deadline_ms),
        };
    }
    if answer.status != Some(0) {
        if answer.stderr.contains(AGENT_ANSWERED_WITH_ERROR) {
            return AgentAnswer::ReplyError {
                stderr: answer.stderr,
            };
        }
        if answer.stderr.contains(ANSWER_TOO_LARGE) {
            return AgentAnswer::TooLarge {
                stderr: answer.stderr,
            };
        }
        if answer.stderr.contains(CANNOT_CONNECT_TEXT) {
            return AgentAnswer::SessionUnavailable {
                stderr: answer.stderr,
            };
        }
        return AgentAnswer::Unreachable {
            stderr: answer.stderr,
        };
    }
    return AgentAnswer::Answer {
        stdout: trim_javascript(answer.stdout.as_str()).to_owned(),
    };
}

/// Read the domain's state from libvirt.
/// What:
///     `domain_state` runs `virsh domstate <domain>` with the listing's deadline and answers the trimmed state,
///     or the unknown-to-libvirt text when libvirt cannot report one.
///     Its sibling is today's `domainState` in `guest-exec-status.ts`.
/// Why:
///     A status request that got no answer ends the wait at once when the domain is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function domainState(domain) { try { return await virsh({ args: ['domstate', domain] }); } catch { return STATE_UNKNOWN_TO_LIBVIRT; } }
/// ```
fn domain_state(
    tool: &VirshTool,
    domain: &str,
) -> String {
    // What: the words after virsh's executable and leading arguments.
    // Why:  domstate names the one domain whose state is asked.
    let args: [&str; 4] = ["--connect", LIBVIRT_URI, "domstate", domain];
    let env_entries = virsh_env();
    // What: virsh's finished answer, or nothing when it could not start.
    // Why:  libvirt's inability to report a state reads as the unknown text.
    let Ok(answer) = run_program(
        tool.executable.as_str(),
        tool.leading.as_slice(),
        args.as_slice(),
        env_entries.as_slice(),
        Some(VIRSH_DEADLINE_MS),
    ) else {
        return String::from(STATE_UNKNOWN_TO_LIBVIRT);
    };
    if answer.timed_out || answer.status != Some(0) {
        return String::from(STATE_UNKNOWN_TO_LIBVIRT);
    }
    return trim_javascript(answer.stdout.as_str()).to_owned();
}

/// Read the `return` value of one agent answer.
/// What:
///     `agent_return` parses virsh's trimmed standard output as JSON,
///     requires an object holding a `return` key and answers that value,
///     or today's protocol failure when the text is not such an answer.
///     Its sibling is the parsing half of today's `agentCommand`.
/// Why:
///     Every agent result sits under `return`,
/// and anything else is a protocol failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = JSON.parse(answer); if (typeof parsed !== 'object' || parsed === null || !('return' in parsed)) throw new GuestAgentProtocolError({ commandName, received: answer }); return parsed.return;
/// ```
fn agent_return(
    command_name: &str,
    stdout: &str,
) -> Result<Value, String> {
    // What: the parsed answer, or the raw text as received.
    // Why:  unreadable JSON is quoted as it came.
    let Ok(parsed) = serde_json::from_str::<Value>(stdout) else {
        return Err(protocol_error_message(command_name, stdout));
    };
    // What: the answer's object, or nothing for another JSON shape.
    // Why:  the protocol wraps every result in an object.
    let Some(object) = parsed.as_object() else {
        return Err(protocol_error_message(command_name, stdout));
    };
    // What: the value under `return`, or nothing when the key is absent.
    // Why:  a missing key is a protocol failure quoting the whole answer.
    let Some(value) = object.get("return") else {
        return Err(protocol_error_message(command_name, stdout));
    };
    return Ok(value.clone());
}

/// Decode one optional stream of a finished status answer.
/// What:
///     `stream_of` answers the base64-decoded text under `key`,
///     or empty text when the agent left the property out or it is not text.
///     Its sibling is today's `stream` in `guest-exec-status.ts`.
/// Why:
///     The agent leaves a stream out when the command wrote nothing there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encoded = answer[key]; return typeof encoded === 'string' ? decodeBase64(encoded) : '';
/// ```
fn stream_of(
    object: &serde_json::Map<String, Value>,
    key: &str,
) -> String {
    let Some(encoded) = object.get(key).and_then(Value::as_str) else {
        return String::new();
    };
    return decode_base64_text(encoded);
}

/// Read the exit status of a finished status answer.
/// What:
///     `exit_code_of` answers the number under `exitcode`,
///     else 128 plus the number under `signal`,
///     else zero.
///     Its sibling is today's `exitCodeOf` in `guest-exec-status.ts`.
/// Why:
///     A signal an unconfined command ended reports the shell convention of 128 plus the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (typeof answer.exitcode === 'number') return answer.exitcode; if (typeof answer.signal === 'number') return 128 + answer.signal; return 0;
/// ```
fn exit_code_of(object: &serde_json::Map<String, Value>) -> i32 {
    // What: the reported exit status, when the agent sent one.
    // Why:  a signalled process reports no exit status.
    if let Some(code) = object.get("exitcode").and_then(Value::as_i64) {
        return code as i32;
    }
    // What: the signal number, when one ended the process.
    // Why:  today's status is 128 plus that number.
    if let Some(signal) = object.get("signal").and_then(Value::as_i64) {
        return (SIGNAL_EXIT_BASE + signal) as i32;
    }
    return 0;
}

/// Remove the launch marker line from the start of a command's standard output.
/// What:
///     `output_after_marker` answers the text after `marker` and the line ending the shell wrote after it,
///     or nothing when the output does not begin with `marker`.
///     Its sibling is today's `outputAfterMarker`.
/// Why:
///     Only output beginning with this launch's marker belongs to this command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!stdout.startsWith(marker)) return NOT_MARKED; const rest = stdout.slice(marker.length); if (rest.startsWith('\r\n')) return rest.slice(2); if (rest.startsWith('\n')) return rest.slice(1); return rest;
/// ```
fn output_after_marker(
    marker: &str,
    stdout: &str,
) -> Option<String> {
    // What: the output after the marker text, still beginning with its line ending.
    // Why:  nothing means this result belongs to another command.
    let rest: &str = stdout.strip_prefix(marker)?;
    if let Some(stripped) = rest.strip_prefix("\r\n") {
        return Some(stripped.to_owned());
    }
    if let Some(stripped) = rest.strip_prefix('\n') {
        return Some(stripped.to_owned());
    }
    return Some(rest.to_owned());
}

/// Run one command in a Linux guest and wait for the result that carries its marker.
/// What:
///     `run_guest_command` builds the marked shell command,
///     launches it as `guest-exec`,
///     asks `guest-exec-status` until a result carrying the marker arrives,
///     and answers today's result or failure sentence.
///     Its sibling is today's `runGuestCommand` for a Linux guest.
/// Why:
///     The caller needs the command's own output and status or one sentence saying what failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGuestCommand({ tool, name, shell, words }): Promise<GuestCommandOutcome> { ... }
/// ```
pub(crate) fn run_guest_command(
    tool: &VirshTool,
    name: &str,
    shell: &str,
    words: &[String],
) -> GuestCommandOutcome {
    // What: the full libvirt domain name.
    // Why:  libvirt namespaces every machine mvm owns under the prefix.
    let domain: String = format!("mvm-{name}");
    // What: the fresh marker this launch prints first.
    // Why:  the agent finds results by process ID alone, so the marker ties one to this launch.
    let marker: String = fresh_marker();
    // What: the line the guest's shell reads, built from the caller's words.
    // Why:  one word stays a whole shell line and several are quoted into words.
    let command: String = shell_line_from_words(words);
    // What: the marked command the guest's shell runs.
    // Why:  the marker runs before the command, even one with a syntax error.
    let marked: String = format!("printf '%s\\n' '{marker}'\n{command}");
    // What: the JSON request for the launch.
    // Why:  `capture-output` makes the agent keep both streams for the status answer.
    let launch_payload: String = format!(
        "{{\"execute\":\"guest-exec\",\"arguments\":{{\"arg\":[\"-c\",{}],\"capture-output\":true,\"path\":{}}}}}",
        ascii_json_string(marked.as_str()),
        ascii_json_string(shell)
    );
    // What: what the launch request answered.
    // Why:  each failure kind words its own sentence, and a lost daemon hands over.
    let launch_answer: String = match agent_request(
        tool,
        domain.as_str(),
        launch_payload.as_str(),
        AGENT_CALL_TIMEOUT_SECONDS,
    ) {
        AgentAnswer::SessionUnavailable {
            ..
        } => return GuestCommandOutcome::HandOver,
        AgentAnswer::ReplyError {
            stderr,
        } => {
            // What: today's sentence for a refusal, wrapping the agent's own sentence.
            // Why:  the command provably did not start.
            let cause: String = reply_error_message(domain.as_str(), "guest-exec", stderr.as_str());
            return GuestCommandOutcome::Failed {
                message: launch_refused_message(domain.as_str(), cause.as_str()),
            };
        }
        AgentAnswer::Unreachable {
            stderr,
        } => {
            // What: today's sentence for an unconfirmed start, wrapping the request's sentence.
            // Why:  the command may be running, so the caller is told that.
            let cause: String = unreachable_error_message(
                domain.as_str(),
                "guest-exec",
                stderr.as_str(),
                AGENT_CALL_TIMEOUT_SECONDS,
            );
            return GuestCommandOutcome::Failed {
                message: launch_unconfirmed_message(domain.as_str(), cause.as_str()),
            };
        }
        AgentAnswer::TooLarge {
            stderr,
        } => {
            return GuestCommandOutcome::Failed {
                message: too_large_error_message(domain.as_str(), "guest-exec", stderr.as_str()),
            };
        }
        AgentAnswer::TimedOut {
            message,
        } => {
            return GuestCommandOutcome::Failed {
                message,
            };
        }
        AgentAnswer::Answer {
            stdout,
        } => stdout,
    };
    // What: the launch answer's `return` value, or today's protocol failure.
    // Why:  today's program reads the process ID from it.
    let launch_return: Value = match agent_return("guest-exec", launch_answer.as_str()) {
        Ok(value) => value,
        Err(message) => {
            return GuestCommandOutcome::Failed {
                message,
            };
        }
    };
    // What: the guest process ID, or today's protocol failure naming the unexpected value.
    // Why:  every later status request names this process ID.
    let Some(pid) = launch_return.get("pid").and_then(Value::as_i64) else {
        return GuestCommandOutcome::Failed {
            message: protocol_error_message("guest-exec", value_text(&launch_return).as_str()),
        };
    };
    // What: finished results the agent reported without this launch's marker.
    // Why:  today's attribution failure lists them for the caller.
    let mut discarded: Vec<DiscardedResult> = Vec::new();
    // What: whether the next status request waits one poll interval first.
    // Why:  a running or unanswered request is asked about again after the pause.
    let mut pause_before_next_read: bool = false;
    // What: when the current run of unanswered requests started, or nothing while requests are answered.
    // Why:  five minutes of unanswered requests in a row ends the wait.
    let mut outage_started: Option<Instant> = None;
    // What: the JSON request for one status read, built once for this process ID.
    // Why:  every status request names the same guest process.
    let status_payload: String =
        format!("{{\"execute\":\"guest-exec-status\",\"arguments\":{{\"pid\":{pid}}}}}");
    loop {
        if pause_before_next_read {
            std::thread::sleep(Duration::from_millis(POLL_INTERVAL_MS));
        }
        // What: what this status request answered.
        // Why:  each kind either ends the wait or asks again.
        let status_answer: AgentAnswer = agent_request(
            tool,
            domain.as_str(),
            status_payload.as_str(),
            AGENT_CALL_TIMEOUT_SECONDS,
        );
        // What: the agent's answer text, when the request was answered.
        // Why:  running, exited and malformed answers are read from it.
        let answer: String = match status_answer {
            AgentAnswer::Answer {
                stdout,
            } => stdout,
            AgentAnswer::ReplyError {
                stderr,
            } => {
                // What: today's sentence for a process ID the agent no longer knows.
                // Why:  the result must carry the marker to belong to this command.
                let cause: String =
                    reply_error_message(domain.as_str(), "guest-exec-status", stderr.as_str());
                return GuestCommandOutcome::Failed {
                    message: attribution_message(
                        domain.as_str(),
                        pid,
                        discarded.as_slice(),
                        cause.as_str(),
                    ),
                };
            }
            AgentAnswer::TooLarge {
                stderr,
            } => {
                // What: today's sentence for a lost result, wrapping the status request's sentence.
                // Why:  the command did run, so the caller is told to redirect output.
                let cause: String =
                    too_large_error_message(domain.as_str(), "guest-exec-status", stderr.as_str());
                return GuestCommandOutcome::Failed {
                    message: output_too_large_message(domain.as_str(), pid, cause.as_str()),
                };
            }
            AgentAnswer::SessionUnavailable {
                stderr,
            } => {
                return GuestCommandOutcome::Failed {
                    message: session_unavailable_message(tool, stderr.as_str()),
                };
            }
            AgentAnswer::TimedOut {
                message,
            } => {
                return GuestCommandOutcome::Failed {
                    message,
                };
            }
            AgentAnswer::Unreachable {
                stderr,
            } => {
                // What: today's sentence for this unanswered status request.
                // Why:  a gone domain and five minutes of silence both quote it.
                let cause: String = unreachable_error_message(
                    domain.as_str(),
                    "guest-exec-status",
                    stderr.as_str(),
                    AGENT_CALL_TIMEOUT_SECONDS,
                );
                // What: the state libvirt reports for the domain now.
                // Why:  a shut off, crashed or unknown domain can never answer later.
                let state: String = domain_state(tool, domain.as_str());
                if state == "crashed" || state == "shut off" || state == STATE_UNKNOWN_TO_LIBVIRT {
                    let reason: String = format!("the domain is now {state}");
                    return GuestCommandOutcome::Failed {
                        message: status_unavailable_message(
                            domain.as_str(),
                            pid,
                            reason.as_str(),
                            cause.as_str(),
                        ),
                    };
                }
                // What: the moment this run of unanswered requests started.
                // Why:  five minutes from it ends the wait.
                let now: Instant = Instant::now();
                let since: Instant = outage_started.unwrap_or(now);
                if now.duration_since(since).as_millis() >= UNRESPONSIVE_LIMIT_MS {
                    let reason: &str =
                        "the guest agent has not answered a status request for 300 seconds";
                    return GuestCommandOutcome::Failed {
                        message: status_unavailable_message(
                            domain.as_str(),
                            pid,
                            reason,
                            cause.as_str(),
                        ),
                    };
                }
                outage_started = Some(since);
                pause_before_next_read = true;
                continue;
            }
        };
        // What: the status answer's `return` value, or today's protocol failure.
        // Why:  the protocol always wraps its result in an object under `return`.
        let status_return: Value = match agent_return("guest-exec-status", answer.as_str()) {
            Ok(value) => value,
            Err(message) => {
                return GuestCommandOutcome::Failed {
                    message,
                };
            }
        };
        // What: the answer object, or today's protocol failure naming the value.
        // Why:  its `exited` field is what says whether a result is ready.
        let Some(object) = status_return.as_object() else {
            return GuestCommandOutcome::Failed {
                message: protocol_error_message(
                    "guest-exec-status",
                    value_text(&status_return).as_str(),
                ),
            };
        };
        // What: whether the process finished, or today's protocol failure naming the value.
        // Why:  the protocol always sends this boolean.
        let Some(exited) = object.get("exited").and_then(Value::as_bool) else {
            return GuestCommandOutcome::Failed {
                message: protocol_error_message(
                    "guest-exec-status",
                    value_text(&status_return).as_str(),
                ),
            };
        };
        // What: a status request that arrived clears the unanswered run.
        // Why:  only requests failing in a row count toward the five minutes.
        outage_started = None;
        if !exited {
            pause_before_next_read = true;
            continue;
        }
        // What: the finished command's entry, read from the status answer.
        // Why:  the marker tells whether this result belongs to this launch.
        let finished = DiscardedResult {
            exit_code: exit_code_of(object),
            stderr: stream_of(object, "err-data"),
            stdout: stream_of(object, "out-data"),
        };
        // What: the output after this launch's marker line, or nothing for another command's result.
        // Why:  only a marked result is returned as this command's answer.
        let marked_stdout: Option<String> =
            output_after_marker(marker.as_str(), finished.stdout.as_str());
        if let Some(own_stdout) = marked_stdout {
            return GuestCommandOutcome::Executed {
                stdout: own_stdout,
                stderr: finished.stderr,
                exit_code: finished.exit_code,
            };
        }
        // What: the result, kept to show in today's attribution failure.
        // Why:  the agent has dropped it, so it cannot be read again.
        discarded.push(finished);
        // What: no pause before asking again.
        // Why:  the discarded entry is gone and this command's own entry is found without a pause.
        pause_before_next_read = false;
    }
}
