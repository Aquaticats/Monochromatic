//! What:
//!     Runs one long-lived command on a host over the kept SSH connection,
//!     handing each completed standard-output line to a sink as it arrives.
//! Why:
//!     A Windows machine's exec prints progress lines while the command runs,
//!     and the client's own messages stay apart from the command's streams.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-stream-client.ts and ssh-command-run-lines.ts
//! ```

/// Import the borrowed path type.
use std::path::Path;

/// Import the clock span type for the direct reach bound.
use std::time::Instant;

/// Import the cached host answer type.
use super::client::HostSshAnswer;

/// Import the failure words and connection drop.
use super::connection_failures::{
    broke_message,
    drop_kept_connection,
    host_connection_broke,
    host_was_never_sent,
    no_answer_message,
};
/// Import the host call failure type.
use super::host_call::HostError;

/// Import the kept-connection and direct option builders.
use super::settings::{
    direct_options,
    kept_only_options,
    socket_path,
};

/// Import the host caller,
/// socket test and opener.
use super::{
    HostSsh,
    host_connection_stands,
    open_host_connection,
};

/// Import the single streaming ssh call.
use super::stream_once::{
    HostSshStreamAnswer,
    run_stream_once,
};

/// The wait after ssh exited before its output pipes are given up.
pub(super) const PIPE_QUIET_WAIT_MS: u64 = 300;

/// How long one poll of the child and its streams waits.
pub(super) const POLL_WAIT_MS: u64 = 10;

/// What one streaming host command answered.
/// What:
///     `status` is the remote command's exit status,
///     `messages` and `stderr` are the ssh client's and remote error streams,
///     `aborted` says the caller stopped the call.
///     Its sibling is today's `runOnHostLines` answer.
/// Why:
///     The Windows exec runner reads status,
/// messages,
/// stderr and aborted from this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostLinesAnswer = { status?: number; messages: string; stderr: string; aborted: boolean; retried: boolean };
/// ```
pub(crate) struct HostLinesAnswer {
    /// Remote command exit status,
    /// or nothing when a signal or the abort ended it.
    pub(crate) status: Option<i32>,
    /// ssh client messages.
    pub(crate) messages: String,
    /// Remote standard error.
    pub(crate) stderr: String,
    /// Whether the abort ended the call.
    pub(crate) aborted: bool,
}

/// What opening the connection answered for the streaming caller.
enum OpenedAnswer {
    /// The call may travel the connection.
    GoOn,
    /// The opener ended the call with this answer.
    Answered {
        /// The answer opening the connection produced.
        lines: HostLinesAnswer,
    },
}

/// Run one line-streaming command on a host.
/// What:
///     `pub(crate) fn run_on_host_lines` checks the socket folder,
///     opens the kept connection when absent,
///     runs the command over it,
///     retries once on a fresh connection when it was never sent,
///     and answers the status and streams or today's failure sentence.
///     Its sibling is today's `runOnHostLines`.
/// Why:
///     The Windows exec runner reads the command's progress lines while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runOnHostLines({ alias, words, input, onStdoutLine, signal }): Promise<HostLinesAnswer> { ... }
/// ```
pub(crate) fn run_on_host_lines(
    host: &mut HostSsh,
    alias: &str,
    words: &[String],
    input: Option<&str>,
    on_line: &mut dyn FnMut(&str),
    should_abort: &mut dyn FnMut() -> bool,
) -> Result<HostLinesAnswer, HostError> {
    let folder = match super::settings::socket_folder() {
        super::settings::SocketFolder::Ready {
            folder,
        } => folder,
        super::settings::SocketFolder::Refusal {
            message,
        } => {
            return Err(HostError {
                message,
            });
        }
        super::settings::SocketFolder::HandOver => {
            return Err(HostError {
                message: String::from(
                    "no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path",
                ),
            });
        }
    };
    let socket_file = socket_path(alias, folder.as_path());
    let socket: String = socket_file.to_string_lossy().into_owned();
    let options: Vec<String> = kept_only_options(socket.as_str());
    let mut answered_address: Option<String> = Option::None;
    if host.no_kept.contains(socket.as_str()) {
        return send_directly_lines(host, alias, words, input, &folder, on_line, should_abort);
    }
    let opened = open_when_absent_lines(
        host,
        alias,
        folder.as_path(),
        socket.as_str(),
        socket_file.as_path(),
    );
    match opened_answer_lines(
        host,
        opened,
        alias,
        folder.as_path(),
        socket.as_str(),
        &mut answered_address,
    )? {
        OpenedAnswer::Answered {
            lines: answer,
        } => return Ok(answer),
        OpenedAnswer::GoOn => {}
    }
    if !host_connection_stands(socket_file.as_path()) {
        host.no_kept.insert(socket.clone());
        return send_directly_lines(host, alias, words, input, &folder, on_line, should_abort);
    }
    let mut once_args: Vec<String> = options.clone();
    once_args.push(String::from("-T"));
    once_args.push(alias.to_owned());
    once_args.extend_from_slice(words);
    let answer: HostSshStreamAnswer = run_stream_once(
        &host.settings,
        once_args.as_slice(),
        folder.as_path(),
        input,
        on_line,
        should_abort,
    );
    if answer.aborted {
        return Ok(HostLinesAnswer {
            status: answer.status,
            messages: answer.messages,
            stderr: answer.stderr,
            aborted: true,
        });
    }
    if !answer.received_stdout && host_was_never_sent(answer.messages.as_str()) {
        host.warn(
            "[mvm] [runOnHostLines]",
            format!(
                "the kept SSH connection to host {alias} no longer answered, so mvm dropped it and made it again once"
            )
            .as_str(),
        );
        drop_kept_connection(host, alias, folder.as_path(), socket.as_str());
        let reopened = open_when_absent_lines(
            host,
            alias,
            folder.as_path(),
            socket.as_str(),
            socket_file.as_path(),
        );
        match opened_answer_lines(
            host,
            reopened,
            alias,
            folder.as_path(),
            socket.as_str(),
            &mut answered_address,
        )? {
            OpenedAnswer::Answered {
                lines: opened_result,
            } => return Ok(opened_result),
            OpenedAnswer::GoOn => {}
        }
        if !host_connection_stands(socket_file.as_path()) {
            host.no_kept.insert(socket.clone());
            return send_directly_lines(host, alias, words, input, &folder, on_line, should_abort);
        }
        let fresh: HostSshStreamAnswer = run_stream_once(
            &host.settings,
            once_args.as_slice(),
            folder.as_path(),
            input,
            on_line,
            should_abort,
        );
        if fresh.aborted {
            return Ok(HostLinesAnswer {
                status: fresh.status,
                messages: fresh.messages,
                stderr: fresh.stderr,
                aborted: true,
            });
        }
        if fresh.status.is_none() || host_connection_broke(fresh.messages.as_str()) {
            drop_kept_connection(host, alias, folder.as_path(), socket.as_str());
            return Err(HostError {
                message: broke_message(alias),
            });
        }
        return Ok(HostLinesAnswer {
            status: fresh.status,
            messages: fresh.messages,
            stderr: fresh.stderr,
            aborted: false,
        });
    }
    if answer.status.is_none() || host_connection_broke(answer.messages.as_str()) {
        host.warn(
            "[mvm] [runOnHostLines]",
            format!(
                "the kept SSH connection to host {alias} broke, so mvm dropped it for the next call to make again"
            )
            .as_str(),
        );
        drop_kept_connection(host, alias, folder.as_path(), socket.as_str());
        return Err(HostError {
            message: broke_message(alias),
        });
    }
    return Ok(HostLinesAnswer {
        status: answer.status,
        messages: answer.messages,
        stderr: answer.stderr,
        aborted: false,
    });
}

/// Open the kept connection when its socket does not stand.
fn open_when_absent_lines(
    host: &mut HostSsh,
    alias: &str,
    folder: &Path,
    socket: &str,
    socket_file: &Path,
) -> Option<HostSshAnswer> {
    if host_connection_stands(socket_file) {
        return Option::None;
    }
    return Some(open_host_connection(
        host,
        alias,
        folder,
        socket,
        host.settings.command_timeout_ms,
    ));
}

/// Interpret what opening the connection answered for the streaming caller.
fn opened_answer_lines(
    host: &mut HostSsh,
    opened: Option<HostSshAnswer>,
    alias: &str,
    folder: &Path,
    socket: &str,
    answered_address: &mut Option<String>,
) -> Result<OpenedAnswer, HostError> {
    let Some(opened_answer) = opened else {
        return Ok(OpenedAnswer::GoOn);
    };
    if let Some(address) = opened_answer.address_that_answered.as_ref() {
        *answered_address = Some(address.clone());
    }
    if opened_answer.status.is_none() || host_connection_broke(opened_answer.messages.as_str()) {
        host.warn(
            "[mvm] [runOnHostLines]",
            format!(
                "the kept SSH connection to host {alias} broke, so mvm dropped it for the next call to make again"
            )
            .as_str(),
        );
        drop_kept_connection(host, alias, folder, socket);
        return Err(HostError {
            message: broke_message(alias),
        });
    }
    if opened_answer.status != Some(0) {
        return Ok(OpenedAnswer::Answered {
            lines: HostLinesAnswer {
                status: if opened_answer.timed_out {
                    Option::None
                } else {
                    opened_answer.status
                },
                aborted: opened_answer.timed_out,
                messages: opened_answer.messages,
                stderr: opened_answer.stderr,
            },
        });
    }
    return Ok(OpenedAnswer::GoOn);
}

/// Send the streaming command directly,
/// without a kept connection.
#[allow(clippy::too_many_arguments)]
fn send_directly_lines(
    host: &mut HostSsh,
    alias: &str,
    words: &[String],
    input: Option<&str>,
    folder: &Path,
    on_line: &mut dyn FnMut(&str),
    should_abort: &mut dyn FnMut() -> bool,
) -> Result<HostLinesAnswer, HostError> {
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let reach_started_at: Instant = Instant::now();
    let reach = super::host_reach(host, alias, deadline_ms);
    let reach_options: Vec<String> = match &reach {
        super::HostReach::NoneAnswered => {
            return Err(HostError {
                message: no_answer_message(alias, Option::None, deadline_ms),
            });
        }
        super::HostReach::AsBefore => Vec::new(),
        super::HostReach::Answered {
            address: _address,
            options,
        } => options.clone(),
    };
    let answered_address: Option<String> = match &reach {
        super::HostReach::Answered {
            address,
            options: _options,
        } => Some(address.clone()),
        _other => Option::None,
    };
    let remaining_ms: u64 = deadline_ms.saturating_sub(
        reach_started_at
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX),
    );
    if remaining_ms == 0 {
        return Err(HostError {
            message: no_answer_message(alias, answered_address.as_deref(), deadline_ms),
        });
    }
    let mut args: Vec<String> = direct_options();
    args.extend_from_slice(reach_options.as_slice());
    args.push(String::from("-T"));
    args.push(alias.to_owned());
    args.extend_from_slice(words);
    let direct: HostSshStreamAnswer = run_stream_once(
        &host.settings,
        args.as_slice(),
        folder,
        input,
        on_line,
        should_abort,
    );
    if !direct.aborted
        && (direct.status.is_none() || host_connection_broke(direct.messages.as_str()))
    {
        return Err(HostError {
            message: broke_message(alias),
        });
    }
    return Ok(HostLinesAnswer {
        status: direct.status,
        messages: direct.messages,
        stderr: direct.stderr,
        aborted: direct.aborted,
    });
}
