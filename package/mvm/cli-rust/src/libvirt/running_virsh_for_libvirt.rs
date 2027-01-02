//! What:
//!     Asks whether libvirt's session daemon answers,
//!     and runs one virsh call with today's words,
//!     environment and deadline,
//!     classifying how the call ended.
//! Why:
//!     Today's program asks the daemon once per command through `ensureSessionDaemon`,
//!     then runs each `virshAnswer` with `--connect qemu:///session`,
//!     `LC_ALL=C`,
//!     `LIBVIRT_AUTOSTART=0` and a 120-second deadline
//!     (`package/mvm/cli/src/virsh.ts:102-272` and `session-daemon-question.ts`).
//!     A missing session daemon is today's program's own daemon start,
//!     so it hands the call over before anything changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/libvirt-tools.ts, virsh.ts and session-daemon-question.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     Each virsh call reads its deadlines and starts virsh with who asked's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's successful virsh call trims its standard output with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = stdout.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the failure sentences and command-line renderer of libvirt calls.
/// What:
///     `command_failed_message` words a nonzero virsh exit,
///     `unresponsive_message` words a call stopped at its deadline,
///     and `render_command_line` names the called command in a failure.
///     Their sibling is this module's own answer classification.
/// Why:
///     Both the daemon question and every destroy call report today's exact sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LibvirtUnresponsiveError } from './libvirt-errors.ts';
/// ```
use crate::libvirt::libvirt_list_failure_texts::{
    command_failed_message,
    render_command_line,
    unresponsive_message,
};

/// Import the chosen virsh tool.
/// What:
///     `VirshTool` holds the executable,
/// leading words and origin.
///     Its sibling is today's `libvirtTools` answer.
/// Why:
///     Every call of one command uses the same tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LibvirtTools } from './libvirt-tools.ts';
/// ```
use crate::libvirt::libvirt_tool::VirshTool;

/// Import one program run's answer and runner.
/// What:
///     `ProgramAnswer` holds the finished status,
/// both streams and deadline flag,
///     and `run_program` starts one program with its words,
///     environment and optional deadline.
///     Their sibling is today's `spawn`.
/// Why:
///     Each virsh call and the daemon question are one program run with today's bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
/// Import the shared program runner for who asked and its answer type.
/// What:
///     `run_program_for` starts one program with who asked's environment and folder,
///     and `ProgramAnswer` holds its status and streams.
///     Their sibling is `run_program` for this process's own value.
/// Why:
///     virsh must start with the caller's environment rather than the server's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    ProgramAnswer,
    run_program_for,
};

/// Connection URI for this user's libvirt session daemon,
/// copied from `LIBVIRT_URI` in `package/mvm/cli/src/config.ts:179`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBVIRT_URI = 'qemu:///session';
/// ```
const LIBVIRT_URI: &str = "qemu:///session";

/// Text `virsh` prints first when it cannot reach libvirt at all,
/// copied from `CANNOT_CONNECT_TEXT` in `package/mvm/cli/src/libvirt-errors.ts:20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANNOT_CONNECT_TEXT = 'failed to connect to the hypervisor';
/// ```
const CANNOT_CONNECT_TEXT: &str = "failed to connect to the hypervisor";

/// Milliseconds one destroy `virsh` call gets,
/// copied from `VIRSH_DEADLINE_MS` in `package/mvm/cli/src/virsh.ts:52`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIRSH_DEADLINE_MS = 120_000;
/// ```
const VIRSH_DEADLINE_MS: u64 = 120_000;

/// Environment variable overriding `VIRSH_DEADLINE_MS`.
/// Holds milliseconds,
/// mirroring today's `VIRSH_TIMEOUT_ENV` in `package/mvm/cli/src/virsh.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIRSH_TIMEOUT_ENV = 'MVM_VIRSH_TIMEOUT_MS';
/// ```
const VIRSH_TIMEOUT_ENV: &str = "MVM_VIRSH_TIMEOUT_MS";

/// Read one virsh call's deadline from the environment or today's default.
/// What:
///     `fn virsh_deadline_ms() -> u64`.
///     It answers the positive whole number `MVM_VIRSH_TIMEOUT_MS` holds,
///     or `VIRSH_DEADLINE_MS`.
///     Its sibling is today's `virshDeadlineMs`.
///     The daemon question keeps its own raise-only bound `probe_deadline_ms`.
/// Why:
///     A test that cannot wait a real two minutes sets the bound to two seconds for both programs.
///     An invalid or missing value keeps today's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function virshDeadlineMs(): number { const configured = Math.trunc(Number(process.env.MVM_VIRSH_TIMEOUT_MS ?? '')); return Number.isFinite(configured) && configured > 0 ? configured : 120_000; }
/// ```
fn virsh_deadline_ms(who: &WhoAsked) -> u64 {
    return crate::reading_words_and_printing::positive_milliseconds_from_the_environment::positive_milliseconds_for(who, VIRSH_TIMEOUT_ENV, VIRSH_DEADLINE_MS);
}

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

/// One failed virsh call kept for a destroy's failure sentence.
/// What:
///     `FailedStep` holds the rendered command line and the finished nonzero answer.
///     Its sibling is today's `FailedStep` in `destroy-errors.ts:37`.
/// Why:
///     Every step failure names the call and quotes its standard error under a label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FailedStep = { commandLine: string; failure: CommandFailedError };
/// ```
pub(crate) struct FailedStep {
    /// The command line today's renderer prints for the failed call.
    pub(crate) command_line: String,
    /// The nonzero exit or signal and the streams the call wrote.
    pub(crate) failure: ProgramAnswer,
}

/// What asking whether a session daemon answers came to.
/// What:
///     `Answered` means the question exited zero,
///     `Absent` means libvirt could not connect or the question ran past its deadline,
///     `Failed` carries today's sentence for another failure,
///     and `CannotStart` means virsh could not start.
///     Its sibling is the libvirt listing's own probe outcome.
/// Why:
///     Only an answering daemon lets this program run a destroy without today's daemon start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeOutcome = { kind: 'answered' } | { kind: 'absent' } | { kind: 'failed'; message: string } | { kind: 'cannotStart' };
/// ```
pub(crate) enum ProbeOutcome {
    /// A session daemon answered the question.
    Answered,
    /// No session daemon answered,
    /// so today's program starts one.
    Absent,
    /// The question failed for another reason with today's sentence.
    Failed {
        /// The message without the `mvm: ` prefix.
        message: String,
    },
    /// The virsh command could not start.
    CannotStart,
}

/// What one destroy virsh call came to.
/// What:
///     `Success` carries the trimmed standard output and command line,
///     `Failed` carries the nonzero answer and command line,
///     `Unresponsive` carries today's deadline sentence,
///     `SessionUnavailable` means the daemon left,
///     and `CannotStart` means virsh could not start.
///     Its sibling is today's `VirshAnswer` or thrown libvirt error.
/// Why:
///     A destroy tells a step failure from a deadline stop or a missing daemon,
///     which decide different next steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallOutcome = { kind: 'success'; output: string; commandLine: string } | { kind: 'failed'; failure: ProgramAnswer; commandLine: string } | { kind: 'unresponsive'; message: string } | { kind: 'sessionUnavailable' } | { kind: 'cannotStart' };
/// ```
pub(crate) enum CallOutcome {
    /// The call exited zero.
    Success {
        /// JavaScript-trimmed standard output.
        output: String,
    },
    /// The call exited nonzero or was ended by a signal.
    Failed {
        /// Today's rendered command line.
        command_line: String,
        /// The finished call's status and streams.
        failure: ProgramAnswer,
    },
    /// The call ran past its deadline and was stopped.
    Unresponsive {
        /// Today's unresponsive sentence without `mvm: `.
        message: String,
    },
    /// The call could not connect to the session daemon.
    SessionUnavailable {
        /// Untrimmed standard error virsh printed before it gave up.
        stderr: String,
    },
    /// The virsh command could not start.
    CannotStart,
}

/// The full words one virsh invocation gets after its executable.
/// What:
///     `invoked_words` joins the tool's leading arguments,
///     `--connect`,
///     the session URI and the call's own words.
///     Its sibling is today's `invoked` array in `runVirsh`.
/// Why:
///     Both the spawned words and a failure's command line need this exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const invoked = [...leading, '--connect', LIBVIRT_URI, ...args];
/// ```
pub(crate) fn invoked_words(
    tool: &VirshTool,
    args: &[&str],
) -> Vec<String> {
    // What: the list that collects leading words, the connect pair and the call's words.
    // Why:  the spawn and the rendered command line read this one order.
    let mut words: Vec<String> = Vec::with_capacity(tool.leading.len() + args.len() + 2);
    // What: `.extend(...)` appends each leading word cloned into owned text.
    // Why:  `Command::args` and the renderer need owned strings.
    words.extend(tool.leading.iter().cloned());
    words.push(String::from("--connect"));
    words.push(String::from(LIBVIRT_URI));
    for word in args {
        words.push((*word).to_owned());
    }
    return words;
}

/// How long one daemon question may take.
/// What:
///     `fn probe_deadline_ms` answers 60 seconds,
///     or a longer whole number of milliseconds named by today's environment variable.
///     Its sibling is `VIRSH_DEADLINE_MS`,
/// the bound of every other call.
/// Why:
///     A host whose daemon answers slowly may raise the question's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const configured = Math.trunc(Number(process.env.MVM_SESSION_DAEMON_START_TIMEOUT_MS ?? ''));
/// return Number.isFinite(configured) && configured > 60_000 ? configured : 60_000;
/// ```
fn probe_deadline_ms(who: &WhoAsked) -> u64 {
    // What: the variable's text value, empty when unset.
    // Why:  an empty value parses to zero and keeps the default.
    let raw: &str = who
        .environment_text(SESSION_DAEMON_ANSWER_DEADLINE_ENV)
        .unwrap_or_default();
    // What: the value with JavaScript's whitespace trimmed.
    // Why:  Number ignores that same whitespace around a number.
    let trimmed: &str = trim_javascript(raw);
    // What: the parsed number, or NaN when the text is not one.
    // Why:  a non-number keeps the 60-second bound.
    let Ok(number) = trimmed.parse::<f64>() else {
        return PROBE_DEADLINE_MS;
    };
    if !number.is_finite() || number <= (PROBE_DEADLINE_MS as f64) {
        return PROBE_DEADLINE_MS;
    }
    // What: the number cut toward zero as `Math.trunc` does.
    // Why:  today's function truncates before answering.
    let truncated: f64 = number.trunc();
    if truncated >= (u64::MAX as f64) {
        return u64::MAX;
    }
    return truncated as u64;
}

/// Start virsh once with the environment every call gets.
/// What:
///     `start_virsh` runs the chosen executable with all its words and one deadline.
///     `LC_ALL=C` keeps libvirt's state words and errors in one language,
///     and `LIBVIRT_AUTOSTART=0` keeps libvirt from starting its daemon inside this call.
/// Why:
///     The daemon question and every other call start virsh in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startVirsh = (tool, words, deadlineMs) => spawn({ command: [tool.executable, ...words], env: libvirtEnv(), timeout: deadlineMs });
/// ```
fn start_virsh(
    who: &WhoAsked,
    tool: &VirshTool,
    words: &[String],
    deadline_ms: u64,
) -> std::io::Result<ProgramAnswer> {
    let borrowed: Vec<&str> = words.iter().map(String::as_str).collect();
    let env_entries: [(&str, &str); 2] = [("LC_ALL", "C"), ("LIBVIRT_AUTOSTART", "0")];
    return run_program_for(
        who,
        tool.executable.as_str(),
        &[],
        borrowed.as_slice(),
        env_entries.as_slice(),
        Option::None,
        Some(deadline_ms),
    );
}

/// Ask libvirt whether its session daemon answers.
/// What:
///     `pub(crate) fn probe_daemon` runs `virsh list --all` with autostart off and classifies its answer as today's `daemonAnswers` does.
///     Its sibling is `run_virsh`,
/// which runs the calls that follow.
/// Why:
///     A call today's program answers only when a daemon is already there;
///     otherwise today's program starts one,
/// which this module hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function daemonAnswers({ deadlineMs, virsh }) { ... }
/// ```
pub(crate) fn probe_daemon(
    who: &WhoAsked,
    tool: &VirshTool,
) -> ProbeOutcome {
    // What: the daemon question's own words.
    // Why:  today's question asks for the whole listing table with autostart off.
    let args: [&str; 2] = ["list", "--all"];
    let words: Vec<String> = invoked_words(tool, args.as_slice());
    let answer = start_virsh(who, tool, words.as_slice(), probe_deadline_ms(who));
    let finished = match answer {
        Ok(found) => found,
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
    return ProbeOutcome::Failed {
        message: command_failed_message(tool, words.as_slice(), &finished),
    };
}

/// What asking whether the session daemon answers came to,
/// for a command that hands its call over when none answers.
/// What:
///     `Answered` means a daemon answered,
///     `HandOver` means today's program would start a daemon or name a missing virsh,
///     and `Failed` carries today's sentence for another failure.
///     Its sibling is `ProbeOutcome`,
///which tells the same cases apart for a caller that keeps them.
/// Why:
///     A command such as destroy answers only one of the three outcomes itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DaemonAnswer = 'answered' | 'handOver' | { message: string };
/// ```
pub(crate) enum DaemonAnswer {
    /// A session daemon answered the question.
    Answered,
    /// This program does not answer this call itself.
    HandOver,
    /// The question failed with today's sentence.
    Failed {
        /// The message without the `mvm: ` prefix.
        message: String,
    },
}

/// Ask the session daemon question for a command that hands the call over when none answers.
/// What:
///     `pub(crate) fn ask_daemon` runs `probe_daemon` and folds its four outcomes into three.
///     Its sibling is `probe_daemon`.
/// Why:
///     A caller that prints only its own failure sentence reads one match of three arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const askDaemon = (tool) => probeDaemon(tool);
/// ```
pub(crate) fn ask_daemon(
    who: &WhoAsked,
    tool: &VirshTool,
) -> DaemonAnswer {
    return match probe_daemon(who, tool) {
        ProbeOutcome::Answered => DaemonAnswer::Answered,
        ProbeOutcome::Absent | ProbeOutcome::CannotStart => DaemonAnswer::HandOver,
        ProbeOutcome::Failed {
            message,
        } => DaemonAnswer::Failed {
            message,
        },
    };
}

/// Run one virsh call for a destroy with today's words,
/// environment and deadline.
/// What:
///     `pub(crate) fn run_virsh` invokes `tool` with `--connect qemu:///session` and `args`,
///     and answers its trimmed output,
///     its nonzero failure,
///     a deadline or connection classification.
///     Its sibling is today's `virshAnswer`.
/// Why:
///     Every destroy step reads what libvirt answered instead of losing a failure's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function virshAnswer({ args, deadlineMs = VIRSH_DEADLINE_MS }) { ... }
/// ```
pub(crate) fn run_virsh(
    who: &WhoAsked,
    tool: &VirshTool,
    args: &[&str],
) -> CallOutcome {
    return run_virsh_with_deadline(who, tool, args, virsh_deadline_ms(who));
}

/// Run one virsh call with a deadline of its own.
/// What:
///     `pub(crate) fn run_virsh_with_deadline` invokes `tool` with `--connect qemu:///session` and `args`,
///     stopping it at `deadline_ms` and classifying its answer as `run_virsh` does.
///     Its sibling is `run_virsh`,
///which gives every call the listing's 120 seconds.
/// Why:
///     A guest agent request may wait at most the agent's timeout plus the margin,
///     which is 90 seconds for today's 60-second request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function virshAnswer({ args, deadlineMs = VIRSH_DEADLINE_MS }) { ... }
/// ```
pub(crate) fn run_virsh_with_deadline(
    who: &WhoAsked,
    tool: &VirshTool,
    args: &[&str],
    deadline_ms: u64,
) -> CallOutcome {
    // What: every word after the executable, the connect pair included.
    // Why:  the started call and the command line in a failure name the same words.
    let tool_args: Vec<String> = invoked_words(tool, args);
    let answer = start_virsh(who, tool, tool_args.as_slice(), deadline_ms);
    let finished = match answer {
        Ok(found) => found,
        Err(_cannot_start) => return CallOutcome::CannotStart,
    };
    if finished.timed_out {
        return CallOutcome::Unresponsive {
            message: unresponsive_message(tool, tool_args.as_slice(), deadline_ms),
        };
    }
    if finished.status == Some(0) {
        return CallOutcome::Success {
            output: trim_javascript(finished.stdout.as_str()).to_owned(),
        };
    }
    if finished.stderr.contains(CANNOT_CONNECT_TEXT) {
        return CallOutcome::SessionUnavailable {
            stderr: finished.stderr,
        };
    }
    // What: the command line today's renderer prints for this call.
    // Why:  every step failure quotes it under the command's answer label.
    let command_line: String = render_command_line(tool.executable.as_str(), tool_args.as_slice());
    return CallOutcome::Failed {
        command_line,
        failure: finished,
    };
}

/// Read a call's trimmed output,
/// or a word for its failure.
/// What:
///     `pub(crate) fn output_or` answers the trimmed standard output of a successful call
///     and `fallback` for any other ending.
///     Its sibling is `run_virsh`,
///     which answers the call it reads.
/// Why:
///     A caller such as destroy treats every answer but success as one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outputOr = (outcome, fallback) => outcome.kind === 'success' ? outcome.output : fallback;
/// ```
pub(crate) fn output_or(
    outcome: CallOutcome,
    fallback: &str,
) -> String {
    return match outcome {
        CallOutcome::Success {
            output,
            ..
        } => output,
        _other => fallback.to_owned(),
    };
}

/// Build today's `CommandFailedError` message for a failed virsh call.
/// What:
///     `pub(crate) fn failed_call_message` joins the tool's invoked words and renders the failure's sentence.
///     Its sibling is today's `CommandFailedError` constructor.
/// Why:
///     A listing failure inside destroy is quoted through its error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = new CommandFailedError({ commandLine, exitCode, stderr, stdout }).message;
/// ```
pub(crate) fn failed_call_message(
    tool: &VirshTool,
    args: &[&str],
    failure: &ProgramAnswer,
) -> String {
    // What: the full words the failed call ran.
    // Why:  the message names them after its leading status sentence.
    let invoked: Vec<String> = invoked_words(tool, args);
    return command_failed_message(tool, invoked.as_slice(), failure);
}
