//! What:
//!     Runs one shell command in a Linux libvirt guest through the QEMU guest agent,
//!     launching one marked command and asking for the result that carries the marker.
//! Why:
//!     The guest agent keeps a finished command's result by process ID alone,
//!     so the marker ties a result to this launch and the status requests wait with an end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/guest-exec.ts, guest-exec-marked-run.ts and guest-exec-status.ts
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

/// Import the shell-line builder shared with Beam's and Podman's exec.
/// What:
///     `typed_exec_shell_line_from_words` turns the caller's words into one line a Linux guest's POSIX shell reads.
///     Its sibling is today's `shellLineFromWords` with its Windows join.
/// Why:
///     One word stays the whole shell line and several are quoted into words of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellLineFromWords } from './exec-shell.ts';
/// ```
use crate::reading_words_and_printing::shell_line_from_exec_words::typed_exec_shell_line_from_words;

/// Import the guest agent request and the helpers its answers need.
/// What:
///     `agent_request` sends one agent command,
///     `agent_return` reads its `return` value,
///     `fresh_marker` builds this launch's marker,
///     `ascii_json_string` quotes the request as ASCII JSON,
///     `domain_state` reads the domain's state,
///     `stream_of` and `exit_code_of` read a status answer,
///     `output_after_marker` removes the marker line,
///     `value_text` quotes an unexpected value and `AGENT_CALL_TIMEOUT_SECONDS` is libvirt's wait.
///     Their sibling is today's `agentCommand` and the status helpers.
/// Why:
///     The run loop reads each request's fields through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { agentCommand } from './agent-command.ts';
/// ```
use crate::libvirt::libvirt_exec_answer::guest_agent_call::{
    AGENT_CALL_TIMEOUT_SECONDS,
    AgentAnswer,
    STATE_UNKNOWN_TO_LIBVIRT,
    agent_request,
    agent_return,
    ascii_json_string,
    domain_state,
    exit_code_of,
    fresh_marker,
    output_after_marker,
    stream_of,
    value_text,
};
/// Import the failure sentences and the discarded-result record.
/// What:
///     Each function words one failure of the guest agent run,
///     and `DiscardedResult` holds a finished result that carried no marker.
///     Their sibling is today's `GuestExec*Error` messages.
/// Why:
///     The run loop answers a failure with today's exact lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestExecLaunchError } from './guest-exec-errors.ts';
/// ```
use crate::libvirt::libvirt_exec_answer::guest_command_texts::{
    DiscardedResult,
    attribution_message,
    launch_refused_message,
    launch_unconfirmed_message,
    output_too_large_message,
    protocol_error_message,
    reply_error_message,
    session_unavailable_message,
    status_unavailable_message,
    too_large_error_message,
    unreachable_error_message,
};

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
    who: &monochromatic_who_asked_for_a_command::WhoAsked,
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
    let command: String = typed_exec_shell_line_from_words(words);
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
        who,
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
            who,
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
                let state: String = domain_state(who, tool, domain.as_str());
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
