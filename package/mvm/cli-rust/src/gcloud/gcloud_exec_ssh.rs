//! What:
//!     Asks whether a Google Cloud kept connection answers,
//!     and carries one command over it with OpenSSH's own kept-only words,
//!     keeping ssh's messages apart from the command's streams.
//! Why:
//!     A standing kept connection answers a second command in a fraction of a second,
//!     where opening a new one takes seconds,
//!     so the Rust program only travels the socket today's program names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{kept-ssh-connection-way,kept-ssh-connection-master,kept-ssh-connection-client}.ts
//! ```

/// Declare the socket naming and folder of a kept Google Cloud connection.
#[path = "kept_socket.rs"]
mod kept_socket;
/// Re-export the route reader for the Google Cloud route tests.
#[cfg(test)]
pub(crate) use kept_socket::network_route;
/// Re-export the socket folder and path readers for the exec answer.
pub(crate) use kept_socket::{
    kept_connection_folder,
    kept_connection_socket,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The ssh command,
/// probe bound and socket name come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem calls that make and remove ssh's message file.
/// What:
///     `fs::OpenOptions` makes the unlinked message file and `fs::remove_file` removes its only name.
///     Their sibling `fs::read` reads a path,
/// which no longer exists once the file is unlinked.
/// Why:
///     ssh's message file stays open with no name on disk,
/// so an interrupted call leaves no file behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, rm } from 'node:fs/promises';
/// ```
use std::fs;
/// Import the reading and seeking of that unlinked message file.
/// What:
///     `Read::read_to_end` reads every byte and `Seek::seek` moves to an offset in the open file.
///     Their sibling `fs::read` opens the path,
/// which is gone after the unlink.
/// Why:
///     The file is moved past its end so the child's standard input reads nothing while ssh appends its messages,
/// then back to zero to read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::io::{
    Read as _,
    Seek as _,
    SeekFrom,
};
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The message file stands in the socket folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared program runner,
/// its answer type and the missing-program sentence.
/// What:
///     `run_program_with_stdin_file` starts one program with a deadline and an open standard-input file,
///`ProgramAnswer` holds what it answered and `missing_program_sentence` words a missing executable.
///     Their sibling is today's `runClient` and `ExecutableNotFoundError`.
/// Why:
///     Each probe and command is one bounded ssh call whose messages stay in an unlinked file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runSshKeepingItsMessagesApart } from './kept-ssh-connection-client.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    ProgramAnswer,
    missing_program_sentence,
    parse_json_command,
    run_program_with_stdin_file_for,
};
/// Import the unique message-file name shared with host calls.
/// What:
///     `unique_token` names one message file no other call in this process uses.
///     Its sibling is today's `randomUUID`.
/// Why:
///     Each ssh call needs its own `-E` message file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::unique_token;
/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     The probe's bound is read after JavaScript trimmed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(process.env.MVM_GCLOUD_CONNECTION_PROBE_MS ?? '');
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Advice printed when the configured `ssh` command cannot start,
/// copied from `GCLOUD_OPENSSH_REMEDY` in `package/mvm/cli/src/backend/gcloud/ssh-key.ts:56`.
const GCLOUD_OPENSSH_REMEDY: &str = "The gcloud backend needs an OpenSSH client (`ssh-keygen` for its host keypair), on PATH; install the host package that provides it.";
/// Environment variable naming the ssh command as a JSON array of non-empty strings,
/// copied from `GCLOUD_SSH_COMMAND_ENV` in `package/mvm/cli/src/backend/gcloud/config.ts:39`.
const GCLOUD_SSH_COMMAND_ENV: &str = "MVM_GCLOUD_SSH_COMMAND";
/// Environment variable naming the milliseconds the `true` probe may take,
/// copied from `GCLOUD_CONNECTION_PROBE_ENV` in `package/mvm/cli/src/backend/gcloud/config.ts:57`.
const GCLOUD_CONNECTION_PROBE_ENV: &str = "MVM_GCLOUD_CONNECTION_PROBE_MS";
/// Milliseconds the `true` that shows a kept connection alive may take,
/// copied from `PROBE_TIMEOUT_MS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-master.ts:43`.
const DEFAULT_PROBE_TIMEOUT_MS: u64 = 5_000;
/// Destination word of a call that travels a kept connection,
/// copied from `KEPT_DESTINATION` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-way.ts:27`.
const KEPT_DESTINATION: &str = "mvm-kept";
/// Words OpenSSH writes when a call never reached the server,
/// copied from `NEVER_SENT_MARKERS` in `package/mvm/cli/src/backend/gcloud/kept-ssh-connection-master.ts:51`.
const NEVER_SENT_MARKERS: [&str; 3] = [
    "session request failed",
    "Control socket connect(",
    "\" does not exist",
];
/// Path OpenSSH opens as its `-E` message file through the child's own standard input.
/// What:
///     `/dev/fd/0` names the child's open standard input,
/// which this program gives the unlinked message file.
///     Its sibling is the message file's name in the runtime folder,
/// which would outlive a program killed with SIGKILL.
/// Why:
///     OpenSSH keeps only descriptors 0,
/// 1 and 2 and closes the rest,
/// so a message file it can open must be one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MESSAGE_FILE = '/dev/fd/0';
/// ```
const MESSAGE_FILE_FROM_STANDARD_INPUT: &str = "/dev/fd/0";
/// Offset in bytes this program seeks the message file to before starting ssh.
/// What:
///     `1 << 40` is one tebibyte,
/// past the end of any log ssh writes into this file.
///     Its sibling is the file's current end,
/// which moves forward as ssh appends its messages and would let ssh read them back as its standard input.
/// Why:
///     A read at this offset answers end of file,
/// so the remote command receives no standard input while ssh's `-E` appends at the real end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const END_OF_STANDARD_INPUT = 1 << 40;
/// ```
const END_OF_STANDARD_INPUT_BYTES: u64 = 1 << 40;

/// What one ssh call answered.
/// What:
///     `SshAnswer` holds the command's status,
/// its two streams,
/// ssh's own messages in the message file and the deadline flag.
///     Its sibling is today's `GcloudAnswer` with its messages kept apart.
/// Why:
///     The client's messages decide whether a call never reached the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SshAnswer = { status?: number; stdout: string; stderr: string; messages: string; timedOut: boolean };
/// ```
pub(crate) struct SshAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended the call.
    pub(crate) status: Option<i32>,
    /// Standard output of the remote command.
    pub(crate) stdout: String,
    /// Standard error of the remote command with ssh's messages merged as today.
    pub(crate) stderr: String,
    /// What ssh wrote to its `-E` message file,
    /// empty when it wrote none.
    pub(crate) messages: String,
    /// Whether the deadline ended the call.
    pub(crate) timed_out: bool,
}

/// Read the ssh command today's program runs.
/// What:
///     `pub(crate) fn ssh_command` answers `ssh` when the variable is empty or unset,
///     or the parsed JSON array's executable and leading words.
///     Its sibling is today's `gcloudOpenSshCommand`.
/// Why:
///     A malformed variable hands the call over before any program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudOpenSshCommand({ variable }): readonly [string, ...string[]] { ... }
/// ```
pub(crate) fn ssh_command(who: &WhoAsked) -> Option<(String, Vec<String>)> {
    let value: &str = who
        .environment_text(GCLOUD_SSH_COMMAND_ENV)
        .unwrap_or_default();
    if value.is_empty() {
        return Some((String::from("ssh"), Vec::new()));
    }
    return parse_json_command(value);
}

/// Read the probe's deadline as today's program does.
/// What:
///     `fn probe_timeout_ms` answers `MVM_GCLOUD_CONNECTION_PROBE_MS` when it is a finite number above zero,
///     and the five-second default otherwise.
///     Its sibling is today's `probeTimeoutMs`.
/// Why:
///     A live connection taken for dead only costs a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeTimeoutMs(): number { const named = Number(process.env.MVM_GCLOUD_CONNECTION_PROBE_MS ?? ''); return (Number.isFinite(named) && named > 0) ? named : PROBE_TIMEOUT_MS; }
/// ```
fn probe_timeout_ms(who: &WhoAsked) -> u64 {
    let raw: &str = who
        .environment_text(GCLOUD_CONNECTION_PROBE_ENV)
        .unwrap_or_default();
    let trimmed: &str = trim_javascript(raw);
    if trimmed.is_empty() {
        return DEFAULT_PROBE_TIMEOUT_MS;
    }
    let Ok(number) = trimmed.parse::<f64>() else {
        return DEFAULT_PROBE_TIMEOUT_MS;
    };
    if !number.is_finite() || number <= 0.0 {
        return DEFAULT_PROBE_TIMEOUT_MS;
    }
    return number as u64;
}

/// Build the OpenSSH option words of a call that only travels the kept connection.
/// What:
///     `pub(crate) fn kept_options` answers today's `-F /dev/null`,
/// `ControlPath`,
/// `ControlMaster=no`,
/// `ProxyCommand=false`,
/// `LogLevel=DEBUG1` and `BatchMode=yes` words.
///     Its sibling is today's `keptOptions` in the gcloud backend.
/// Why:
///     A call over an existing connection never connects by itself and reports the client's own messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptOptions = (socket) => ['-F', '/dev/null', '-o', `ControlPath=${socket}`, '-o', 'ControlMaster=no', '-o', 'ProxyCommand=false', '-o', 'LogLevel=DEBUG1', '-o', 'BatchMode=yes'];
/// ```
pub(crate) fn kept_options(socket: &str) -> Vec<String> {
    return vec![
        String::from("-F"),
        String::from("/dev/null"),
        String::from("-o"),
        format!("ControlPath={socket}"),
        String::from("-o"),
        String::from("ControlMaster=no"),
        String::from("-o"),
        String::from("ProxyCommand=false"),
        String::from("-o"),
        String::from("LogLevel=DEBUG1"),
        String::from("-o"),
        String::from("BatchMode=yes"),
    ];
}

/// Whether one line is not one of ssh's debug lines.
/// What:
///     `fn is_not_debug_line` answers whether a line does not begin with `debug1:`.
///     Its sibling is the same test written inline.
/// Why:
///     The standard-error join keeps the caller's lines and drops OpenSSH's debug ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (line) => !line.startsWith('debug1:')
/// ```
fn is_not_debug_line(line: &str) -> bool {
    return !line.starts_with("debug1:");
}

/// Remove ssh's debug lines and trailing whitespace from its messages.
/// What:
///     `fn without_debug_lines` drops lines beginning with `debug1:` and trims the end.
///     Its sibling is today's `withoutDebugLines`.
/// Why:
///     The merged standard error keeps only the lines the caller never asked for out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutDebugLines = (messages) => messages.split('\n').filter((line) => !line.startsWith('debug1:')).join('\n').trimEnd();
/// ```
fn without_debug_lines(messages: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for line in messages.split('\n') {
        if is_not_debug_line(line) {
            kept.push(line);
        }
    }
    return kept.join("\n").trim_end().to_owned();
}

/// Join the remote standard error and ssh's own messages as today does.
/// What:
///     `fn merged_stderr` keeps both non-empty parts joined by a newline,
/// after removing ssh's debug lines.
///     Its sibling is today's `runSshKeepingItsMessagesApart` standard-error join.
/// Why:
///     A broken connection and a failed command keep today's exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [answer.stderr, withoutDebugLines(messages)].filter((text) => text !== '').join('\n');
/// ```
fn merged_stderr(
    remote_stderr: &str,
    messages: &str,
) -> String {
    let cleaned: String = without_debug_lines(messages);
    let mut parts: Vec<&str> = Vec::new();
    if !remote_stderr.is_empty() {
        parts.push(remote_stderr);
    }
    if !cleaned.is_empty() {
        parts.push(cleaned.as_str());
    }
    return parts.join("\n");
}

/// Whether the client's own messages say the call never reached the server.
/// What:
///     `pub(crate) fn was_never_sent` checks the three markers OpenSSH writes for a refused session or absent socket.
///     Its sibling is today's `wasNeverSent`.
/// Why:
///     A call that never reached the server ran nothing and may be handed over whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wasNeverSent = (messages) => NEVER_SENT_MARKERS.some((marker) => messages.includes(marker));
/// ```
pub(crate) fn was_never_sent(messages: &str) -> bool {
    for marker in NEVER_SENT_MARKERS {
        if messages.contains(marker) {
            return true;
        }
    }
    return false;
}

/// Run `ssh` once with its `-E` message file and answer its streams and messages.
/// What:
///     `fn run_ssh` makes a message file and removes its name before ssh starts,
///     seeks it past any log so the child's standard input reads nothing,
///     prepends `-E /dev/fd/0` to the call's words,
///     starts today's configured ssh with `SHELL=/bin/sh` and that file as standard input,
///     reads the messages and joins them into standard error.
///     Its sibling is today's `runSshKeepingItsMessagesApart`.
/// Why:
///     A call that never reached the server must be told from a command's own error,
///     and an interrupted call must leave no message file in the runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runSshKeepingItsMessagesApart({ folder, args, deadlineMs }) { ... }
/// ```
fn run_ssh(
    who: &WhoAsked,
    program: &(String, Vec<String>),
    args: &[String],
    deadline_ms: u64,
    folder: &Path,
) -> Result<SshAnswer, String> {
    let (executable, leading) = program;
    let log: PathBuf = folder.join(format!("log-{}", unique_token()));
    let mut log_file: fs::File = match fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(log.as_path())
    {
        Ok(file) => file,
        Err(error) => return Err(error.to_string()),
    };
    if let Err(error) = fs::remove_file(log.as_path()) {
        return Err(error.to_string());
    }
    if let Err(error) = log_file.seek(SeekFrom::Start(END_OF_STANDARD_INPUT_BYTES)) {
        return Err(error.to_string());
    }
    let child_log: fs::File = match log_file.try_clone() {
        Ok(file) => file,
        Err(error) => return Err(error.to_string()),
    };
    let mut tail: Vec<String> = Vec::with_capacity(args.len() + 2);
    tail.push(String::from("-E"));
    tail.push(String::from(MESSAGE_FILE_FROM_STANDARD_INPUT));
    tail.extend_from_slice(args);
    let tail_refs: Vec<&str> = tail.iter().map(String::as_str).collect();
    let answer: Result<ProgramAnswer, std::io::Error> = run_program_with_stdin_file_for(
        who,
        executable.as_str(),
        leading.as_slice(),
        tail_refs.as_slice(),
        &[("SHELL", "/bin/sh")],
        child_log,
        Some(deadline_ms),
    );
    let mut bytes: Vec<u8> = Vec::new();
    let messages: String = match log_file
        .seek(SeekFrom::Start(0))
        .and_then(|_| return log_file.read_to_end(&mut bytes))
    {
        Ok(_) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        Err(_) => String::new(),
    };
    return match answer {
        Ok(finished) => Ok(SshAnswer {
            status: finished.status,
            stdout: finished.stdout,
            stderr: merged_stderr(finished.stderr.as_str(), messages.as_str()),
            messages,
            timed_out: finished.timed_out,
        }),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err(missing_program_sentence(
                    executable.as_str(),
                    GCLOUD_OPENSSH_REMEDY,
                ));
            }
            return Err(error.to_string());
        }
    };
}

/// Ask whether the kept connection at one socket answers.
/// What:
///     `pub(crate) fn kept_connection_answers` runs `true` over the kept-only words within the probe bound,
///     answering alive only when it finished with status zero.
///     Its sibling is today's `askKeptConnection` for its alive case.
/// Why:
///     A connection that does not answer hands the whole call to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askKeptConnection({ folder, socket }): Promise<'alive' | 'dead' | 'full'> { ... }
/// ```
pub(crate) fn kept_connection_answers(
    who: &WhoAsked,
    program: &(String, Vec<String>),
    socket: &str,
    folder: &Path,
) -> bool {
    let mut args: Vec<String> = kept_options(socket);
    args.push(String::from("-T"));
    args.push(String::from(KEPT_DESTINATION));
    args.push(String::from("--"));
    args.push(String::from("true"));
    let answer: Result<SshAnswer, String> =
        run_ssh(who, program, args.as_slice(), probe_timeout_ms(who), folder);
    return match answer {
        Ok(finished) => !finished.timed_out && finished.status == Some(0),
        Err(_) => false,
    };
}

/// Send one command over the kept connection at one socket.
/// What:
///     `pub(crate) fn send_over_kept` runs `ssh` with the kept-only words,
/// `-T`,
/// the kept destination and the command line.
///     Its sibling is today's `sendOverKept`.
/// Why:
///     The command reaches the machine without opening any connection of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendOverKept({ call, socket }) { return await send({ call, way: { destination: KEPT_DESTINATION, options: keptOptions(socket) } }); }
/// ```
pub(crate) fn send_over_kept(
    who: &WhoAsked,
    program: &(String, Vec<String>),
    socket: &str,
    command: &str,
    deadline_ms: u64,
    folder: &Path,
) -> Result<SshAnswer, String> {
    let mut args: Vec<String> = kept_options(socket);
    args.push(String::from("-T"));
    args.push(String::from(KEPT_DESTINATION));
    args.push(String::from("--"));
    args.push(command.to_owned());
    return run_ssh(who, program, args.as_slice(), deadline_ms, folder);
}

/// Give the real `ssh -G` the words our kept call builds.
#[cfg(test)]
#[path = "gcloud_exec_kept_tests.rs"]
mod tests;
