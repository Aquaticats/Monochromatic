//! What:
//!     Words and actions for a host call that got no answer or a broke connection.
//! Why:
//!     A host is called asleep only when none of its addresses answered,
//!     and a broke connection after sending never counts as the command result.
//!
//! In TS you would write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-client.ts and host-command-errors.ts
//! ```

/// Import the filesystem call that removes a dropped connection socket.
/// What:
///     `std::fs::remove_file` deletes one socket path.
///     Its sibling `remove_dir_all` deletes a folder tree.
/// Why:
///     A dropped kept connection socket is removed after `ssh -O exit`.
///
/// In TS you would write (pseudocode):
/// ```ts
/// import { rm } from "node:fs/promises";
/// ```
use std::fs;

/// Import the borrowed path type.
/// What:
///     `Path` borrows a filesystem path.
///     Its sibling `PathBuf` owns one.
/// Why:
///     The dropped connection socket lives in the socket folder.
///
/// In TS you would write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// Import the host caller and the ssh runner its drop uses.
/// What:
///     `HostSsh` holds settings and warnings,
/// and `run_ssh` runs one ssh call.
///     Their sibling is today host session module.
/// Why:
///     Dropping a connection runs ssh with `-O exit` at the probe deadline.
///
/// In TS you would write (pseudocode):
/// ```ts
/// import { runSsh } from "./ssh-command-run.ts";
/// ```
use super::{
    client::run_ssh,
    host_ssh_caller::HostSsh,
};

/// Markers OpenSSH prints when the call never reached the host,
/// copied from `NEVER_SENT_MARKERS` in `package/mvm/cli/src/backend/hosts/ssh-client.ts:176`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEVER_SENT_MARKERS = ['session request failed', 'Control socket connect(', '" does not exist'];
/// ```
const NEVER_SENT_MARKERS: [&str; 3] = [
    "session request failed",
    "Control socket connect(",
    "\" does not exist",
];

/// Markers OpenSSH prints when a connection it had broke,
/// copied from `BROKEN_MARKERS` in `package/mvm/cli/src/backend/hosts/ssh-client.ts:203`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROKEN_MARKERS = ['client_loop: send disconnect', 'Connection closed by', 'Connection reset by', 'Broken pipe', 'Timeout, server'];
/// ```
const BROKEN_MARKERS: [&str; 5] = [
    "client_loop: send disconnect",
    "Connection closed by",
    "Connection reset by",
    "Broken pipe",
    "Timeout, server",
];

/// Whether the client's messages say the call never reached the server.
/// What:
///     `pub(super) fn host_was_never_sent` checks the three markers.
///     Its sibling is today's `hostWasNeverSent`.
/// Why:
///     A call that never reached the host can be tried once on a fresh connection because nothing ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostWasNeverSent = (messages) => NEVER_SENT_MARKERS.some((marker) => messages.includes(marker));
/// ```
pub(super) fn host_was_never_sent(messages: &str) -> bool {
    for marker in NEVER_SENT_MARKERS {
        if messages.contains(marker) {
            return true;
        }
    }
    return false;
}

/// Whether the client's messages say a connection it had broke.
/// What:
///     `pub(super) fn host_connection_broke` checks the five markers.
///     Its sibling is today's `hostConnectionBroke`.
/// Why:
///     A broke connection after a command was sent names its result unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hostConnectionBroke = (messages) => BROKEN_MARKERS.some((marker) => messages.includes(marker));
/// ```
pub(super) fn host_connection_broke(messages: &str) -> bool {
    for marker in BROKEN_MARKERS {
        if messages.contains(marker) {
            return true;
        }
    }
    return false;
}

/// Build today's no-answer sentence.
/// What:
///     `pub(super) fn no_answer_message` names the host and bound,
///     and names the address that answered when one did.
///     Its sibling is today's `HostNoAnswerError`.
/// Why:
///     A host is called asleep only when none of its addresses answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noAnswerMessage(alias, answeredAt, timeoutMs) { return answeredAt === undefined ? `host ${alias} did not answer within ${timeoutMs} ms; it may be asleep, off the network, or have its lid closed` : `host ${alias} answered at ${answeredAt} but did not answer the command within ${timeoutMs} ms`; }
/// ```
pub(crate) fn no_answer_message(
    alias: &str,
    answered_at: Option<&str>,
    timeout_ms: u64,
) -> String {
    if let Some(address) = answered_at {
        return format!(
            "host {alias} answered at {address} but did not answer the command within {timeout_ms} ms"
        );
    }
    return format!(
        "host {alias} did not answer within {timeout_ms} ms; it may be asleep, off the network, or have its lid closed"
    );
}

/// Build today's broke-connection sentence.
/// What:
///     `pub(super) fn broke_message(alias: &str) -> String` names the host and says the command's result is unknown.
///     Its sibling is today's `HostConnectionBrokeError`.
/// Why:
///     A broke connection after sending never counts as the command's result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function brokeMessage(alias) { return `the kept SSH connection to host ${alias} broke before the command answered; the command may still be running there, and its result is unknown`; }
/// ```
pub(super) fn broke_message(alias: &str) -> String {
    return format!(
        "the kept SSH connection to host {alias} broke before the command answered; the command may still be running there, and its result is unknown"
    );
}

/// Tell the master behind one kept connection to end and remove its socket.
/// What:
///     `pub(super) fn drop_kept_connection` runs ssh with `-O exit` at the probe deadline and removes the socket file.
///     Its sibling is today's `dropKeptConnection`.
/// Why:
///     A connection that no longer answers is dropped before another is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function dropKeptConnection({ alias, folder, socket }) { await runSsh({ args: ['-o', `ControlPath=${socket}`, '-O', 'exit', alias], deadlineMs: hostProbeTimeoutMs(), folder }); await rm(socket, { force: true }); }
/// ```
pub(super) fn drop_kept_connection(
    host: &mut HostSsh,
    alias: &str,
    folder: &Path,
    socket: &str,
) {
    let args: Vec<String> = vec![
        String::from("-o"),
        format!("ControlPath={socket}"),
        String::from("-O"),
        String::from("exit"),
        alias.to_owned(),
    ];
    let _ = run_ssh(
        &host.who,
        &host.settings,
        args.as_slice(),
        host.settings.probe_timeout_ms,
        folder,
        Option::None,
    );
    let _ = fs::remove_file(socket);
}
