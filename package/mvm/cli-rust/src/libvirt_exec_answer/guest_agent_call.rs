//! What:
//!     Sends one request to a libvirt guest's QEMU guest agent and reads its answer,
//!     and builds the launch marker and request JSON.
//! Why:
//!     Every agent request has the same shape,
//!     environment and failure kinds,
//!     and the status answer's fields and streams need decoding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/agent-command.ts, exec-shell.ts and guest-exec-status.ts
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

/// Import the shared libvirt call runner.
/// What:
///     `run_virsh` runs one libvirt call with today's connection words and 120-second deadline,
///     `run_virsh_with_deadline` the same with a chosen deadline,
///     and `CallOutcome` says how the call ended.
///     Its sibling is today's `virsh` and `virshAnswer`.
/// Why:
///     The listing,
///     ending machines and running commands through the guest agent share one place that knows virsh's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { virshAnswer } from './virsh.ts';
/// ```
use crate::running_virsh_for_libvirt::{
    CallOutcome,
    run_virsh,
    run_virsh_with_deadline,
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

/// Import the protocol failure sentence.
/// What:
///     `protocol_error_message` words an agent answer of the wrong shape.
///     Its sibling is this module's own failure kinds.
/// Why:
///     A malformed answer must not be read as a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestAgentProtocolError } from './agent-command.ts';
/// ```
use crate::libvirt_exec_answer::guest_command_texts::protocol_error_message;

/// Longest one guest agent request may wait in libvirt,
/// copied from `agentCallTimeoutSeconds` in `package/mvm/cli/src/guest-exec.ts:95`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const agentCallTimeoutSeconds = 60;
/// ```
pub(crate) const AGENT_CALL_TIMEOUT_SECONDS: u64 = 60;

/// Seconds virsh gets on top of the agent timeout before the call counts as stuck,
/// copied from `VIRSH_MARGIN_SECONDS` in `package/mvm/cli/src/agent-command.ts:384`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIRSH_MARGIN_SECONDS = 30;
/// ```
const VIRSH_MARGIN_SECONDS: u64 = 30;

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

/// State text used when libvirt cannot report the domain's state,
/// copied from `STATE_UNKNOWN_TO_LIBVIRT` in `package/mvm/cli/src/guest-exec-status.ts:293`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_UNKNOWN_TO_LIBVIRT = 'unknown to libvirt';
/// ```
pub(crate) const STATE_UNKNOWN_TO_LIBVIRT: &str = "unknown to libvirt";

/// Fixed start of every launch marker,
/// copied from `MARKER_PREFIX` in `package/mvm/cli/src/exec-shell.ts:268`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_PREFIX = 'mvm-exec-marker-';
/// ```
const MARKER_PREFIX: &str = "mvm-exec-marker-";

/// Exit status base for a command a signal ended,
/// copied from `SIGNAL_EXIT_BASE` in `package/mvm/cli/src/guest-exec-status.ts:78`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_EXIT_BASE = 128;
/// ```
const SIGNAL_EXIT_BASE: i64 = 128;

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
pub(crate) enum AgentAnswer {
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
pub(crate) fn fresh_marker() -> String {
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
        let mut state: u64 = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(span) => span.as_nanos() as u64,
            Err(_before_epoch) => 0,
        } ^ ((u64::from(process::id())) << 32);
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
pub(crate) fn ascii_json_string(text: &str) -> String {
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
pub(crate) fn value_text(value: &Value) -> String {
    return serde_json::to_string(value).unwrap_or_default();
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
pub(crate) fn agent_request(
    tool: &VirshTool,
    domain: &str,
    payload: &str,
    timeout_seconds: u64,
) -> AgentAnswer {
    // What: the timeout in seconds as virsh's argument reads it.
    // Why:  virsh takes the number as text.
    let timeout_text: String = timeout_seconds.to_string();
    // What: the words after virsh's connect pair.
    // Why:  today's `args` names the agent command, its timeout, the domain and the request.
    let args: [&str; 5] = [
        "qemu-agent-command",
        "--timeout",
        timeout_text.as_str(),
        domain,
        payload,
    ];
    // What: the milliseconds virsh may run before this run kills it.
    // Why:  a stuck virsh must not hold the caller without an end.
    let deadline_ms: u64 = (timeout_seconds + VIRSH_MARGIN_SECONDS) * 1_000;
    // What: how the one virsh call ended, with its output trimmed on success.
    // Why:  today's agent request classifies each ending into its own failure kind.
    return match run_virsh_with_deadline(tool, args.as_slice(), deadline_ms) {
        CallOutcome::Success {
            output,
        } => AgentAnswer::Answer {
            stdout: output,
        },
        CallOutcome::Failed {
            failure,
            ..
        } => {
            if failure.stderr.contains(AGENT_ANSWERED_WITH_ERROR) {
                return AgentAnswer::ReplyError {
                    stderr: failure.stderr,
                };
            }
            if failure.stderr.contains(ANSWER_TOO_LARGE) {
                return AgentAnswer::TooLarge {
                    stderr: failure.stderr,
                };
            }
            AgentAnswer::Unreachable {
                stderr: failure.stderr,
            }
        }
        CallOutcome::Unresponsive {
            message,
        } => AgentAnswer::TimedOut {
            message,
        },
        CallOutcome::SessionUnavailable {
            stderr,
        } => AgentAnswer::SessionUnavailable {
            stderr,
        },
        // What: no answer and no words, when virsh cannot start after the daemon question ran it.
        // Why:  today's program would name the missing executable, which the probe already handed over.
        CallOutcome::CannotStart => AgentAnswer::Unreachable {
            stderr: String::new(),
        },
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
pub(crate) fn domain_state(
    tool: &VirshTool,
    domain: &str,
) -> String {
    // What: the words after virsh's connect pair.
    // Why:  domstate names the one domain whose state is asked.
    let args: [&str; 2] = ["domstate", domain];
    // What: how the one virsh call ended, with its output trimmed on success.
    // Why:  libvirt's inability to report a state reads as the unknown text.
    return match run_virsh(tool, args.as_slice()) {
        CallOutcome::Success {
            output,
        } => output,
        _other => String::from(STATE_UNKNOWN_TO_LIBVIRT),
    };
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
pub(crate) fn agent_return(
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
pub(crate) fn stream_of(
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
pub(crate) fn exit_code_of(object: &serde_json::Map<String, Value>) -> i32 {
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
pub(crate) fn output_after_marker(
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
