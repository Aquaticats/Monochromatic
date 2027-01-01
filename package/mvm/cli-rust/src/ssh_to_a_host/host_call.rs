//! What:
//!     Runs one command on a host over the kept SSH connection,
//!     opens the connection when absent,
//!     drops and retries it when the call was never sent,
//!     and builds PowerShell calls on Windows.
//! Why:
//!     A host that is asleep costs one bound and is named,
//!     and a kept connection that broke after a command was sent never gives a wrong result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-command-run.ts, host-command-errors.ts and host-powershell.ts
//! ```

/// Import the borrowed path type.
/// What:
///     `Path` borrows a filesystem path.
///     Its sibling `PathBuf` owns one.
/// Why:
///     The socket folder is handed to ssh and its message files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// Import the settings,
/// socket helpers and options builders.
/// What:
///     `kept_only_options` and `direct_options` build the OpenSSH words,
///     and `socket_folder` and `socket_path` find the kept connection.
///     Their sibling is today's host settings module.
/// Why:
///     One command uses these same words and paths as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostKeptOnlyOptions, hostDirectOptions } from './ssh-command.ts';
/// ```
use super::connection_failures::{
    broke_message,
    drop_kept_connection,
    host_connection_broke,
    host_was_never_sent,
    no_answer_message,
};
/// Import the kept-connection and direct senders.
/// Why:
///     The host call chooses one of these senders after opening or reusing a connection.
use super::direct_call::{
    send_directly,
    send_over_kept,
};
/// Import the settings,
/// socket helpers and kept options.
/// Why:
///     One command uses these same words and paths as today program.
use super::settings::{
    SocketFolder,
    kept_only_options,
    socket_folder,
    socket_path,
};

/// Import the reach probe and the connection opener.
/// What:
///     `host_reach` asks the host address,
///     `open_host_connection` opens the kept connection and `host_connection_stands` tests its socket.
///     Their sibling is today's host address and opener modules.
/// Why:
///     A call travels the kept connection and makes its own only when no kept connection can stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openHostConnection, hostConnectionStands } from './open-host-connection.ts';
/// ```
use super::{
    HostSsh,
    host_connection_stands,
    open_host_connection,
};

/// Import the ssh call and its answer type.
/// What:
///     `run_ssh` runs one ssh call with `-E` messages,
/// and `HostSshAnswer` holds its answer.
///     Their sibling is today's `runSsh` and `HostSshAnswer`.
/// Why:
///     The kept-connection flow reads status,
/// streams,
/// timeout and client messages from this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostSsh } from './ssh-client.ts';
/// ```
use super::client::HostSshAnswer;

/// What one host command answered.
/// What:
///     `HostCommandAnswer` holds the remote status and both streams.
///     Its sibling is today's `HostCommandAnswer`.
/// Why:
///     Host files and listing read status and streams from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostCommandAnswer = { status: number; stdout: string; stderr: string };
/// ```
pub(crate) struct HostCommandAnswer {
    /// Exit status ssh reported for the remote command.
    pub(crate) status: i32,
    /// Standard output of the remote command.
    pub(crate) stdout: String,
    /// Standard error of the remote command.
    pub(crate) stderr: String,
}

/// One host command's failure before its streams arrive.
/// What:
///     `HostError` carries today's failure sentence without the `mvm: ` prefix.
///     Its sibling is today's `HostNoAnswerError` and `HostConnectionBrokeError`.
/// Why:
///     The listing wraps this sentence in its `no host answered` sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostError = { message: string };
/// ```
pub(crate) struct HostError {
    /// Failure sentence without the `mvm: ` prefix.
    pub(crate) message: String,
}

/// Answer a call from what opening the connection answered.
/// What:
///     `fn opened_answer` returns the call's answer when the opener ended the call,
///     `None` when the call may travel the connection,
///     and today's sentence when the opener timed out or broke.
///     Its sibling is today's `openedAnswer`.
/// Why:
///     A failed opener is handled once for the first opening and once for the retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function openedAnswer({ opened }) { ... }
/// ```
fn opened_answer(
    host: &mut HostSsh,
    opened: Option<HostSshAnswer>,
    alias: &str,
    folder: &Path,
    socket: &str,
    deadline_ms: u64,
    answered: &mut Option<String>,
) -> Result<Option<HostCommandAnswer>, HostError> {
    let Some(opened_answer) = opened else {
        return Ok(Option::None);
    };
    if let Some(address) = opened_answer.address_that_answered.as_ref() {
        *answered = Some(address.clone());
    }
    if opened_answer.timed_out {
        return Err(HostError {
            message: no_answer_message(alias, answered.as_deref(), deadline_ms),
        });
    }
    let broke: bool =
        opened_answer.status.is_none() || host_connection_broke(opened_answer.messages.as_str());
    if broke {
        host.warn(
            "[mvm] [runOnHost]",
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
        let status: i32 = opened_answer.status.unwrap_or(1);
        return Ok(Some(HostCommandAnswer {
            status,
            stdout: opened_answer.stdout,
            stderr: opened_answer.stderr,
        }));
    }
    return Ok(Option::None);
}

/// Open the kept connection when its socket stands not there.
/// What:
///     `fn open_when_absent` answers `None` when a socket already stands and the opener's answer otherwise.
///     Its sibling is today's `openWhenAbsent`.
/// Why:
///     An existing socket needs no second opener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function openWhenAbsent() { if (await hostConnectionStands(socket)) return NO_OPEN_NEEDED; return await openHostConnection({ alias, deadlineMs, folder, socket }); }
/// ```
fn open_when_absent(
    host: &mut HostSsh,
    alias: &str,
    folder: &Path,
    socket: &str,
    socket_file: &Path,
    deadline_ms: u64,
) -> Option<HostSshAnswer> {
    if host_connection_stands(socket_file) {
        return Option::None;
    }
    return Some(open_host_connection(
        host,
        alias,
        folder,
        socket,
        deadline_ms,
    ));
}

/// Run one command on a host,
/// over the kept connection when there is one.
/// What:
///     `pub(crate) fn run_on_host` checks the socket folder,
///     opens the kept connection when no socket stands,
///     travels it,
///     and opens it once more when the call was never sent.
///     Its sibling is today's `runOnHost`.
/// Why:
///     Every host read and write of the listing goes through this one flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runOnHost({ alias, words, deadlineMs, input }) { ... }
/// ```
pub(crate) fn run_on_host(
    host: &mut HostSsh,
    alias: &str,
    words: &[String],
    input: Option<&str>,
    deadline_ms: u64,
) -> Result<HostCommandAnswer, HostError> {
    let folder = match socket_folder() {
        SocketFolder::Ready {
            folder,
        } => folder,
        SocketFolder::Refusal {
            message,
        } => {
            return Err(HostError {
                message,
            });
        }
        SocketFolder::HandOver => {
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
    let mut answered: Option<String> = Option::None;
    let no_kept: bool = host.no_kept.contains(socket.as_str());
    if no_kept {
        return send_directly(host, alias, words, input, deadline_ms, &folder);
    }
    let opened: Option<HostSshAnswer> = open_when_absent(
        host,
        alias,
        folder.as_path(),
        socket.as_str(),
        socket_file.as_path(),
        deadline_ms,
    );
    if let Some(first_answer) = opened_answer(
        host,
        opened,
        alias,
        folder.as_path(),
        socket.as_str(),
        deadline_ms,
        &mut answered,
    )? {
        return Ok(first_answer);
    }
    if !host_connection_stands(socket_file.as_path()) {
        host.no_kept.insert(socket.clone());
        return send_directly(host, alias, words, input, deadline_ms, &folder);
    }
    let answer: HostSshAnswer = send_over_kept(
        host,
        alias,
        words,
        input,
        deadline_ms,
        &folder,
        options.as_slice(),
    );
    if answer.timed_out {
        return Err(HostError {
            message: no_answer_message(alias, answered.as_deref(), deadline_ms),
        });
    }
    if host_was_never_sent(answer.messages.as_str()) {
        host.warn(
            "[mvm] [runOnHost]",
            format!(
                "the kept SSH connection to host {alias} no longer answered, so mvm dropped it and made it again once"
            )
            .as_str(),
        );
        drop_kept_connection(host, alias, folder.as_path(), socket.as_str());
        let reopened: Option<HostSshAnswer> = open_when_absent(
            host,
            alias,
            folder.as_path(),
            socket.as_str(),
            socket_file.as_path(),
            deadline_ms,
        );
        if let Some(reopened_answer) = opened_answer(
            host,
            reopened,
            alias,
            folder.as_path(),
            socket.as_str(),
            deadline_ms,
            &mut answered,
        )? {
            return Ok(reopened_answer);
        }
        if !host_connection_stands(socket_file.as_path()) {
            host.no_kept.insert(socket.clone());
            return send_directly(host, alias, words, input, deadline_ms, &folder);
        }
        let fresh: HostSshAnswer = send_over_kept(
            host,
            alias,
            words,
            input,
            deadline_ms,
            &folder,
            options.as_slice(),
        );
        if fresh.timed_out {
            return Err(HostError {
                message: no_answer_message(alias, answered.as_deref(), deadline_ms),
            });
        }
        if fresh.status.is_none() || host_connection_broke(fresh.messages.as_str()) {
            return Err(HostError {
                message: broke_message(alias),
            });
        }
        let status: i32 = fresh.status.unwrap_or(1);
        return Ok(HostCommandAnswer {
            status,
            stdout: fresh.stdout,
            stderr: fresh.stderr,
        });
    }
    if answer.status.is_none() || host_connection_broke(answer.messages.as_str()) {
        host.warn(
            "[mvm] [runOnHost]",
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
    let status: i32 = answer.status.unwrap_or(1);
    return Ok(HostCommandAnswer {
        status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    });
}
