//! What:
//!     Asks libvirt whether its session daemon answers,
//!     and runs one libvirt listing with today's words,
//!     environment and deadlines.
//! Why:
//!     Today's libvirt listing asks one daemon question first,
//!     then asks `virsh list --all` once with one language forced,
//!     and starts the daemon itself when nothing answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/session-daemon-question.ts and virsh.ts
//! ```

/// Import the environment reader for the question deadline.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     Today's daemon question deadline can be raised from the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the shared program runner and its answer type.
/// What:
///     `run_program` starts one program with its words,
///environment and deadline,
///     and `ProgramAnswer` holds the finished status,
///streams and deadline flag.
///     Their sibling is today's `spawn`.
/// Why:
///     Both the daemon question and the listing are one virsh run with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
use crate::running_a_program_with_a_deadline::{
    ProgramAnswer,
    run_program,
};

/// Import the chosen virsh tool.
/// What:
///     `VirshTool` holds the executable,
///     leading arguments and origin,
///     and `tool_command` resolves them from the environment or the host.
///     Their sibling is today's `libvirtTools`.
/// Why:
///     Both calls run this same command and a malformed variable hands the call over before it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { libvirtTools } from './libvirt-tools.ts';
/// ```
use crate::libvirt_tool::{
    VirshTool,
    tool_command,
};

/// Import the failure messages for a failed or stopped virsh call.
/// What:
///     `command_failed_message` builds today's failed-command sentence,
///     and `unresponsive_message` builds today's stopped-at-deadline sentence.
///     Their sibling is the successful listing answer handling.
/// Why:
///     Both failures print today's words under `mvm: `.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LibvirtUnresponsiveError } from './libvirt-errors.ts';
/// ```
use crate::libvirt_list_failure_texts::{
    command_failed_message,
    unresponsive_message,
};

/// Connection URI for this user's libvirt session daemon,
/// copied from `LIBVIRT_URI` in `package/mvm/cli/src/config.ts:179`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBVIRT_URI = 'qemu:///session';
/// ```
pub(crate) const LIBVIRT_URI: &str = "qemu:///session";

/// Text `virsh` prints first when it cannot reach libvirt at all,
/// copied from `CANNOT_CONNECT_TEXT` in `package/mvm/cli/src/libvirt-errors.ts:20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANNOT_CONNECT_TEXT = 'failed to connect to the hypervisor';
/// ```
const CANNOT_CONNECT_TEXT: &str = "failed to connect to the hypervisor";

/// Milliseconds one virsh call gets unless its caller knows better,
/// copied from `VIRSH_DEADLINE_MS` in `package/mvm/cli/src/virsh.ts:52`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIRSH_DEADLINE_MS = 120_000;
/// ```
pub(crate) const VIRSH_DEADLINE_MS: u64 = 120_000;

/// Milliseconds one daemon question may take,
/// copied from `PROBE_DEADLINE_MS` in `package/mvm/cli/src/session-daemon-question.ts:96`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_DEADLINE_MS = 60_000;
/// ```
const PROBE_DEADLINE_MS: u64 = 60_000;

/// Environment variable that raises the daemon question's deadline,
/// copied from `SESSION_DAEMON_ANSWER_DEADLINE_ENV` in `package/mvm/cli/src/session-daemon-question.ts:78`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SESSION_DAEMON_ANSWER_DEADLINE_ENV = 'MVM_SESSION_DAEMON_START_TIMEOUT_MS';
/// ```
const SESSION_DAEMON_ANSWER_DEADLINE_ENV: &str = "MVM_SESSION_DAEMON_START_TIMEOUT_MS";

/// The full words one virsh invocation gets after its executable.
/// What:
///     `fn invoked_words` joins the tool's leading arguments,
///     with the call's own words,
///     which already carry `--connect`,
///     the session URI and the subcommand.
///     Its sibling is `tool_json` that also includes the executable for advice.
/// Why:
///     Both the spawned words and the command line in an error need this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const invoked = [...leading, ...argsWithConnect];
/// ```
pub(crate) fn invoked_words(
    tool: &VirshTool,
    args: &[&str],
) -> Vec<String> {
    let mut words: Vec<String> = Vec::with_capacity(tool.leading.len() + args.len());
    words.extend(tool.leading.iter().cloned());
    for word in args {
        words.push((*word).to_owned());
    }
    return words;
}

/// How long one daemon question may take.
/// What:
///     `fn probe_deadline_ms` answers 60 seconds,
///     or a longer whole number of milliseconds named by today's environment variable.
///     Its sibling is `answerDeadlineMs` for the wait after a daemon start,
///which this listing does not take over.
/// Why:
///     A host whose daemon answers slowly may raise the question's deadline,
/// while a shorter value leaves the per-question bound alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const configured = Math.trunc(Number(process.env.MVM_SESSION_DAEMON_START_TIMEOUT_MS ?? ''));
/// return Number.isFinite(configured) && configured > 60_000 ? configured : 60_000;
/// ```
fn probe_deadline_ms() -> u64 {
    let value: String = env::var(SESSION_DAEMON_ANSWER_DEADLINE_ENV).unwrap_or_default();
    let Ok(number) = value.trim().parse::<f64>() else {
        return PROBE_DEADLINE_MS;
    };
    if !number.is_finite() || number <= (PROBE_DEADLINE_MS as f64) {
        return PROBE_DEADLINE_MS;
    }
    let truncated: f64 = number.trunc();
    if truncated >= (u64::MAX as f64) {
        return u64::MAX;
    }
    return truncated as u64;
}

/// Environment every virsh call gets.
/// What:
///     `fn virsh_env` forces one language and forbids libvirt from starting its daemon on demand.
///     Its sibling is today's `libvirtEnv`.
/// Why:
///     Today's program reads libvirt's state words and errors in C,
/// and starts the daemon itself rather than inside virsh's cgroup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const libvirtEnv = () => ({ LC_ALL: 'C', LIBVIRT_AUTOSTART: '0' });
/// ```
pub(crate) fn virsh_env() -> [(&'static str, &'static str); 2] {
    return [("LC_ALL", "C"), ("LIBVIRT_AUTOSTART", "0")];
}

/// What asking whether a session daemon answers came to.
/// What:
///     `Answered` means virsh exited zero,
///     `Absent` means it could not connect or ran past its question deadline,
///     `Failed` carries today's message for another failure,
///     and `CannotStart` means the command could not start.
///     Its sibling is today's `daemonAnswers` boolean and thrown errors.
/// Why:
///     Only an answering daemon lets this program list without starting the daemon itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeOutcome = { kind: 'answered' } | { kind: 'absent' } | { kind: 'failed'; message: string } | { kind: 'cannotStart' };
/// ```
pub(crate) enum ProbeOutcome {
    /// A session daemon answered the question.
    Answered,
    /// No session daemon answered.
    Absent,
    /// The question failed for another reason.
    Failed {
        /// Today's message for that failure.
        message: String,
    },
    /// The virsh command could not start.
    CannotStart,
}

/// Ask libvirt whether its session daemon answers.
/// What:
///     `fn probe_daemon` runs `virsh list --all` with autostart off and classifies its answer the way today's `daemonAnswers` does.
///     Its sibling is today's `daemonAnswers`.
/// Why:
///     The question tells whether the listing may run or whether today's program must start the daemon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function daemonAnswers({ deadlineMs, virsh }) { try { await spawn({ ... }); return true; } catch (error) { if (connect text or timeout) return false; throw error; } }
/// ```
pub(crate) fn probe_daemon(tool: &VirshTool) -> ProbeOutcome {
    let tool_args: [&str; 4] = ["--connect", LIBVIRT_URI, "list", "--all"];
    let env_entries = virsh_env();
    let deadline_ms: u64 = probe_deadline_ms();
    let answer = run_program(
        tool.executable.as_str(),
        tool.leading.as_slice(),
        tool_args.as_slice(),
        env_entries.as_slice(),
        Some(deadline_ms),
    );
    let finished = match answer {
        Ok(finished) => finished,
        Err(_cannot_start) => return ProbeOutcome::CannotStart,
    };
    if finished.timed_out {
        return ProbeOutcome::Absent;
    }
    if finished.status == Some(0) {
        return ProbeOutcome::Answered;
    }
    if finished.stderr.contains(CANNOT_CONNECT_TEXT) {
        return ProbeOutcome::Absent;
    }
    let invoked: Vec<String> = invoked_words(tool, tool_args.as_slice());
    return ProbeOutcome::Failed {
        message: command_failed_message(tool, invoked.as_slice(), &finished),
    };
}

/// What running the libvirt listing came to.
/// What:
///     `Answered` carries the successful virsh answer,
///     `Failed` carries today's failure message,
///     and `HandOver` asks main to start today's program unchanged.
///     Its sibling is today's `list` result or thrown error.
/// Why:
///     Every case the listing does not answer itself hands over before anything is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListingAnswer = { kind: 'answered'; answer: ProgramAnswer } | { kind: 'failed'; message: string } | { kind: 'handOver' };
/// ```
pub(crate) enum ListingAnswer {
    /// virsh printed a successful listing.
    Answered {
        /// The finished virsh output and status.
        answer: ProgramAnswer,
    },
    /// The listing failed with a message today's program prints.
    Failed {
        /// The failure message without the `mvm: ` prefix.
        message: String,
    },
    /// This program does not answer this call itself.
    HandOver,
}

/// Run the daemon question and the libvirt listing,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing` chooses virsh,
///     hands over when the command variable is malformed or the command cannot start,
///     hands over when no daemon answers because today's program then starts it,
///     prints a failed command's message,
///     and answers virsh's successful output.
///     Its sibling is today's `virsh({ args: ['list', '--all'] })`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before printing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function list() { const output = await virsh({ args: ['list', '--all'] }); return output; }
/// ```
pub(crate) fn run_listing() -> ListingAnswer {
    // What: the virsh command chosen from the environment or the host.
    // Why:  a malformed variable is handed over before any program starts.
    let Some(tool) = tool_command() else {
        return ListingAnswer::HandOver;
    };
    // What: whether a session daemon answered the question.
    // Why:  when none answers today's program starts it in its own user unit,
    // which this module does not take over.
    match probe_daemon(&tool) {
        ProbeOutcome::Answered => {}
        ProbeOutcome::Absent | ProbeOutcome::CannotStart => return ListingAnswer::HandOver,
        ProbeOutcome::Failed {
            message,
        } => {
            return ListingAnswer::Failed {
                message,
            };
        }
    }
    let tool_args: [&str; 4] = ["--connect", LIBVIRT_URI, "list", "--all"];
    let env_entries = virsh_env();
    let answer = run_program(
        tool.executable.as_str(),
        tool.leading.as_slice(),
        tool_args.as_slice(),
        env_entries.as_slice(),
        Some(VIRSH_DEADLINE_MS),
    );
    let finished = match answer {
        Ok(finished) => finished,
        Err(_cannot_start) => return ListingAnswer::HandOver,
    };
    if finished.timed_out {
        let invoked: Vec<String> = invoked_words(&tool, tool_args.as_slice());
        return ListingAnswer::Failed {
            message: unresponsive_message(&tool, invoked.as_slice(), VIRSH_DEADLINE_MS),
        };
    }
    if finished.status != Some(0) {
        if finished.stderr.contains(CANNOT_CONNECT_TEXT) {
            // The daemon left between the question and the listing; today's program starts it again and repeats the call.
            return ListingAnswer::HandOver;
        }
        let invoked: Vec<String> = invoked_words(&tool, tool_args.as_slice());
        return ListingAnswer::Failed {
            message: command_failed_message(&tool, invoked.as_slice(), &finished),
        };
    }
    return ListingAnswer::Answered {
        answer: finished,
    };
}
