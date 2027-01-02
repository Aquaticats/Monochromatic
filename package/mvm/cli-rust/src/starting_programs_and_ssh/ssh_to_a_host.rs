//! What:
//!     Runs commands on a host computer over SSH with today's words,
//!     kept connection,
//!     deadlines,
//!     retries and failure sentences.
//! Why:
//!     `list` at Hyper-V is the first Rust answer that reaches another computer,
//!     and later host backends need the same kept connection so either program can use a socket the other opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/{ssh-command,ssh-client,ssh-command-run,open-host-connection,socket,host-powershell}.ts
//! ```

/// Declare one SSH program run and its message file.
#[path = "client.rs"]
mod client;
/// Declare the failure words and connection drop.
#[path = "connection_failures.rs"]
mod connection_failures;
/// Declare the direct and kept-connection call senders.
#[path = "direct_call.rs"]
mod direct_call;
/// Declare one command on a host with kept-connection retries.
#[path = "host_call.rs"]
mod host_call;
/// Declare the host caller's settings,
/// warnings and caches.
#[path = "host_ssh_caller.rs"]
mod host_ssh_caller;
/// Declare the socket opener and its scope words.
#[path = "opener.rs"]
mod opener;
/// Declare the PowerShell call builder.
#[path = "power_shell.rs"]
mod power_shell;
/// Declare the host address reach probe.
#[path = "reach.rs"]
mod reach;
/// Declare the settings and socket-name reader.
#[path = "settings.rs"]
mod settings;
/// Declare the long-lived line-streaming host command.
#[path = "stream_call.rs"]
mod stream_call;
/// Declare one line-streaming ssh call.
#[path = "stream_once.rs"]
mod stream_once;

/// Import PowerShell call building and the host call functions.
/// What:
///     `HostCommandAnswer` holds one host command's streams and status,
///     `run_on_host` carries the kept-connection flow and `run_on_host_power_shell` encodes PowerShell.
///     Their sibling is today's `runOnHost` and `runHostPowerShell`.
/// Why:
///     A host backend calls these for notes,
///     states and clean-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './backend/hosts/ssh-command-run.ts';
/// ```
pub(crate) use crate::starting_programs_and_ssh::ssh_host_command_types::{
    HostCommandAnswer,
    HostError,
};
/// Import the unique name helper shared with host temporary files.
/// What:
///     `unique_token` answers one name no other call in this process uses.
///     Its sibling is today's `randomUUID`.
/// Why:
///     A host temporary file and a message file need unique names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
pub(crate) use client::unique_token;
/// Import the host call runner.
pub(crate) use host_call::run_on_host;
/// Import the PowerShell call runner for host backends.
/// What:
///     `run_on_host_power_shell` builds and runs one PowerShell script on a Windows host.
///     Its sibling is today's `runHostPowerShell`.
/// Why:
///     Notes,
///     states and clean-up send their scripts through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostPowerShell } from './backend/hosts/host-powershell.ts';
/// ```
pub(crate) use power_shell::run_on_host_power_shell;
/// Import the settings every host call reads.
/// What:
///     `SshSettings` holds the ssh program and its bounds,
///     and `load` reads them from the environment.
///     Their sibling is today's separate reader functions.
/// Why:
///     The dispatcher loads them once and hands the call over before a host is asked when one is malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostSshCommand, hostCommandTimeoutMs } from './backend/hosts/ssh-command.ts';
/// ```
pub(crate) use settings::SshSettings;
/// Import the socket folder preflight and its answers.
/// What:
///     `SocketFolder` says whether the folder is ready,
///     refused with today's sentence or needs a hand-over,
///     and `socket_folder` reads and makes it.
///     Their sibling is today's `hostSocketFolder`.
/// Why:
///     Every host call needs a folder for the socket and its message file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostSocketFolder } from './backend/hosts/socket.ts';
/// ```
pub(crate) use settings::{
    SocketFolder,
    kept_only_options,
    short_hash,
    socket_folder_for,
    socket_path_for,
};

/// Import the line-streaming host command and its answer.
/// What:
///     `HostLinesAnswer` holds the status and streams of a command whose lines arrive live,
///     and `run_on_host_lines` runs it.
///     Their sibling is `run_on_host`,
/// which captures the streams to the end.
/// Why:
///     The Windows exec runner reads one machine command's progress lines while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHostLines } from './backend/hosts/ssh-command-run-lines.ts';
/// ```
pub(crate) use stream_call::{
    HostLinesAnswer,
    run_on_host_lines,
};

/// Import the message-file base64 and UTF-16LE helpers shared with host file code.
/// What:
///     `base64_encode`,
/// `base64_decode_lenient` and `utf16le_bytes` convert text for host protocols.
///     Their sibling is Node's `Buffer`.
/// Why:
///     PowerShell scripts and note files travel as base64 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from.
/// ```
pub(crate) use settings::{
    base64_decode_lenient,
    base64_encode,
    utf16le_bytes,
};

/// Import the guest SSH command reader from the UTM settings.
/// What:
///     `guest_ssh_command` reads `MVM_UTM_SSH_COMMAND`,
///     answering `ssh` when unset and the parsed JSON array otherwise.
///     Its sibling is today's `utmSshCommand`.
/// Why:
///     A guest command's ssh words must match today's program so stand-ins on either side reach the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utmSshCommand } from './backend/utm/utm-ssh-keys.ts';
/// ```
pub(crate) use settings::guest_ssh_command_for;

/// Import the host address probe and its outcome.
/// What:
///     `HostReach` says whether an address answered,
///     no address answered or the alias goes to ssh as before,
///     and `host_reach` asks it.
///     Their sibling is today's `hostReach`.
/// Why:
///     A name whose dead addresses come first would cost the whole bound before ssh tried a living one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostReach } from './backend/hosts/host-address-that-answers.ts';
/// ```
pub(crate) use connection_failures::no_answer_message;
/// Import the host caller,
/// its address plan and its reach outcome.
pub(crate) use host_ssh_caller::{
    HostPlan,
    HostReach,
    HostSsh,
};
/// Import the host address probe.
pub(crate) use reach::host_reach;

/// Import the long-lived connection opener.
/// What:
///     `open_host_connection` starts the ssh that keeps a connection open,
///     and `host_connection_stands` asks whether its socket exists.
///     Their sibling is today's module of the same names.
/// Why:
///     Both programs must use one socket for one alias.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openHostConnection, hostConnectionStands } from './backend/hosts/open-host-connection.ts';
/// ```
pub(crate) use opener::{
    host_connection_stands,
    open_host_connection,
};
