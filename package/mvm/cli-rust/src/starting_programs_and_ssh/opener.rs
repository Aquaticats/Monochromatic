//! What:
//!     Opens a host's kept SSH connection in a process group of its own,
//!     in a user scope where one can be made,
//!     and asks whether its socket stands.
//! Why:
//!     The connection outlives the call that opened it,
//!     so another call of either program travels the same socket.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/open-host-connection.ts and kept-ssh-connection-scope.ts
//! ```

/// Import the filesystem calls for the opener's nameless standard error file and the socket test.
/// What:
///     `OpenOptions` makes the file with mode 0600,
///     `fs::remove_file` unlinks its name and `fs::metadata` tests the socket.
///     Their sibling `fs::File::create` would accept an existing file and a looser mode.
/// Why:
///     The caller reads the opener's messages from the file after the child ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, rm, stat } from 'node:fs/promises';
/// ```
use std::fs::{
    self,
    OpenOptions,
};
/// Import the Unix mode extension for that file.
use std::os::unix::fs::OpenOptionsExt as _;
/// Import the Unix process-group extension for the detached opener.
use std::os::unix::process::CommandExt as _;

/// Import the standard input and output kinds and the process builder.
/// What:
///     `Command` starts the opener,
///     `Stdio` names how its streams are wired.
///     Their sibling `tokio::process::Command` is used for bounded waits elsewhere.
/// Why:
///     The opener needs its own process group and a standard error file descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The nameless standard error file stands in the socket folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the IO reading and seeking calls for the standard error file.
/// What:
///     `Read::read_to_end` reads from the current position and `Seek::seek` moves it back to the start.
///     Their sibling `read_to_string` stops at bytes that are not UTF-8.
/// Why:
///     OpenSSH messages are decoded the way Node decodes a buffer,
/// with replacement characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderr = bytes.toString('utf8');
/// ```
use std::io::{
    Read as _,
    Seek as _,
    SeekFrom,
};

/// Import the clock span type.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     The opener waits no longer than the call's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: timeoutMs.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the unique file name and the ssh program runner.
/// What:
///     `unique_token` names the nameless file and `HostSshAnswer` holds the opener's answer.
///     Their sibling is today's `randomUUID` and `HostSshAnswer`.
/// Why:
///     The opener returns the same answer fields as any ssh call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { HostSshAnswer } from './ssh-client.ts';
/// ```
use super::client::{
    HostSshAnswer,
    unique_token,
};
/// Import the shared program runner for the scope question.
/// What:
///     `run_program` runs one configured program with a deadline and optional standard input.
///     Its sibling is the ssh call that uses a message file.
/// Why:
///     Asking whether a scope can be made is one bounded program run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    configure_command_for,
    run_program_for,
};

/// Import the OpenSSH kept options builder.
/// What:
///     `kept_options` builds `ControlMaster=auto` and `ControlPersist`.
///     Its sibling is the kept-only options for calls over the socket.
/// Why:
///     The opener is what makes the socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostKeptOptions } from './ssh-command.ts';
/// ```
use super::settings::kept_options;
/// Import the host caller and its reach outcome.
/// What:
///     `HostSsh` holds settings and caches,
/// and `HostReach` holds the reach answer the opener measures.
///     Their sibling is today's module-level host code.
/// Why:
///     The opener uses the reach outcome and the kept options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostReach } from './host-address-that-answers.ts';
/// ```
use super::host_ssh_caller::{
    HostReach,
    HostSsh,
};
/// Import the reach probe.
use super::reach::host_reach;

/// Options of the scope question and every opener scope,
/// copied from `SCOPE_OPTIONS` in `package/mvm/cli/src/backend/kept-ssh-connection-scope.ts:39`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_OPTIONS = ['--user', '--scope', '--collect', '--quiet', '--expand-environment=no'];
/// ```
const SCOPE_OPTIONS: [&str; 5] = [
    "--user",
    "--scope",
    "--collect",
    "--quiet",
    "--expand-environment=no",
];

/// Longest the scope question may take,
/// copied from `SCOPE_QUESTION_TIMEOUT_MS` in `package/mvm/cli/src/backend/kept-ssh-connection-scope.ts:29`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_QUESTION_TIMEOUT_MS = 5_000;
/// ```
const SCOPE_QUESTION_TIMEOUT_MS: u64 = 5_000;

/// Permission bits of the nameless file standard error goes to,
/// copied from `OWNER_READ_WRITE` in `package/mvm/cli/src/backend/hosts/open-host-connection.ts:40`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWNER_READ_WRITE = 0o600;
/// ```
const OWNER_READ_WRITE: u32 = 0o600;

/// Milliseconds between two looks at the opener child.
/// What:
///     `OPENER_POLL_MILLIS` is the sleep between `try_wait` calls.
///     Its sibling is the deadline itself.
/// Why:
///     The child is local and short-lived;
/// a short sleep keeps the wait simple without busy looping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: child.once('exit').
/// ```
const OPENER_POLL_MILLIS: u64 = 10;

/// Words that run a command in a scope of its own,
/// or none where no scope can be made.
/// What:
///     `fn own_scope_words` asks `systemd-run` once whether it can make a scope,
///     then answers `systemd-run` with today's options and a unit name,
///     or an empty list.
///     Its sibling is today's `ownScopeWords`.
/// Why:
///     A connection holder stays out of the control group that ends the call that opened it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ownScopeWords({ environment, unitPrefix }) { ... }
/// ```
fn own_scope_words(
    host: &mut HostSsh,
    unit_prefix: &str,
) -> Vec<String> {
    let can_make: bool = match host.scope_can_be_made {
        Some(answer) => answer,
        None => {
            let mut words: Vec<String> = Vec::new();
            for option in SCOPE_OPTIONS {
                words.push(String::from(option));
            }
            words.push(String::from("--"));
            words.push(String::from("true"));
            let word_texts: Vec<&str> = words.iter().map(|word| return word.as_str()).collect();
            let question = run_program_for(
                &host.who,
                "systemd-run",
                &[],
                word_texts.as_slice(),
                &[],
                Option::None,
                Some(SCOPE_QUESTION_TIMEOUT_MS),
            );
            let made: bool = match question {
                Ok(finished) => !finished.timed_out && finished.status == Some(0),
                Err(_start_error) => false,
            };
            host.scope_can_be_made = Some(made);
            made
        }
    };
    if !can_make {
        return Vec::new();
    }
    let mut words: Vec<String> = Vec::new();
    words.push(String::from("systemd-run"));
    for option in SCOPE_OPTIONS {
        words.push(String::from(option));
    }
    words.push(format!("--unit={unit_prefix}-{}", unique_token()));
    words.push(String::from("--"));
    return words;
}

/// Whether anything stands at a kept connection's socket path.
/// What:
///     `pub(crate) fn host_connection_stands(socket: &Path) -> bool` answers whether `stat` succeeds.
///     Its sibling is today's `hostConnectionStands`.
/// Why:
///     A socket that stands lets the call travel the kept connection without opening it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function hostConnectionStands(socket) { try { await stat(socket); return true; } catch { return false; } }
/// ```
pub(crate) fn host_connection_stands(socket: &Path) -> bool {
    return fs::metadata(socket).is_ok();
}

/// Open the kept connection when its socket does not stand.
/// What:
///     `pub(crate) fn open_when_absent` answers `None` when a socket already stands and the opener's answer otherwise.
///     Its sibling is today's `openWhenAbsent`.
/// Why:
///     An existing socket needs no second opener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function openWhenAbsent() { if (await hostConnectionStands(socket)) return NO_OPEN_NEEDED; return await openHostConnection({ alias, deadlineMs, folder, socket }); }
/// ```
pub(crate) fn open_when_absent(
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

/// End every process of one process group.
/// What:
///     `fn end_group(pid: u32)` sends SIGKILL to the whole process group through rustix's safe call.
///     Its sibling is Node's `process.kill(-child.pid, 'SIGKILL')`.
/// Why:
///     A timed-out opener takes its child ssh processes with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endSession(child) { if (child.pid !== undefined) process.kill(-child.pid, 'SIGKILL'); }
/// ```
fn end_group(pid: u32) {
    let Ok(number) = i32::try_from(pid) else {
        return;
    };
    let Some(group) = rustix::process::Pid::from_raw(number) else {
        return;
    };
    let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
}

/// Run the ssh that opens a kept host connection,
/// bounded and in its own process group.
/// What:
///     `pub(crate) fn open_host_connection` reaches the host,
///     starts the opener in a scope where one can be made,
///     waits within the deadline and reads the messages it wrote on standard error.
///     Its sibling is today's `openHostConnection`.
/// Why:
///     The socket it makes carries the calls of both programs after the opener ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function openHostConnection({ alias, folder, socket, deadlineMs }) { ... }
/// ```
pub(crate) fn open_host_connection(
    host: &mut HostSsh,
    alias: &str,
    folder: &Path,
    socket: &str,
    deadline_ms: u64,
) -> HostSshAnswer {
    // What: when reaching the host's address started.
    // Why:  reaching uses part of the call's bound.
    let reach_started_at: Instant = Instant::now();
    let reach: HostReach = host_reach(host, alias, deadline_ms);
    let reach_options: Vec<String> = match &reach {
        HostReach::NoneAnswered => {
            return HostSshAnswer {
                status: Option::None,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: true,
                messages: String::new(),
                address_that_answered: Option::None,
            };
        }
        HostReach::AsBefore => Vec::new(),
        HostReach::Answered {
            address: _address,
            options,
        } => options.clone(),
    };
    let answered_address: Option<String> = match &reach {
        HostReach::Answered {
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
        return HostSshAnswer {
            status: Option::None,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: true,
            messages: String::new(),
            address_that_answered: answered_address,
        };
    }
    let path: PathBuf = folder.join(format!("log-{}", unique_token()));
    let opened = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(OWNER_READ_WRITE)
        .open(path.as_path());
    let Ok(mut file) = opened else {
        return HostSshAnswer {
            status: Option::None,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            messages: String::new(),
            address_that_answered: answered_address,
        };
    };
    let _ = fs::remove_file(path.as_path());
    let Ok(child_stderr) = file.try_clone() else {
        return HostSshAnswer {
            status: Option::None,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            messages: String::new(),
            address_that_answered: answered_address,
        };
    };
    let scope: Vec<String> = own_scope_words(host, "mvm-host-ssh");
    let mut words: Vec<String> = Vec::new();
    let starter: String;
    if scope.is_empty() {
        starter = host.settings.executable.clone();
    } else {
        starter = scope[0].clone();
        for word in scope.iter().skip(1) {
            words.push(word.clone());
        }
        words.push(host.settings.executable.clone());
    }
    for word in host.settings.leading.iter() {
        words.push(word.clone());
    }
    words.extend(kept_options(socket, host.settings.idle_seconds));
    words.extend(reach_options);
    words.push(String::from("-T"));
    words.push(alias.to_owned());
    words.push(String::from("--"));
    words.push(String::from("echo"));
    let mut command: Command = Command::new(starter.as_str());
    command.args(words.as_slice());
    configure_command_for(&host.who, &mut command);
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    command.stderr(Stdio::from(child_stderr));
    command.process_group(0);
    let spawned = command.spawn();
    let Ok(mut child) = spawned else {
        return HostSshAnswer {
            status: Option::None,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            messages: String::new(),
            address_that_answered: answered_address,
        };
    };
    let child_pid: u32 = child.id();
    let deadline_at: Instant = Instant::now() + Duration::from_millis(remaining_ms);
    let mut timed_out: bool = false;
    let mut exit_status: Option<i32> = Option::None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                exit_status = status.code();
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline_at {
                    timed_out = true;
                    end_group(child_pid);
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(Duration::from_millis(OPENER_POLL_MILLIS));
            }
            Err(_wait_error) => {
                break;
            }
        }
    }
    let _ = file.seek(SeekFrom::Start(0));
    let mut bytes: Vec<u8> = Vec::new();
    let _ = file.read_to_end(&mut bytes);
    let stderr: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    return HostSshAnswer {
        status: exit_status,
        stdout: String::new(),
        stderr: stderr.clone(),
        timed_out,
        messages: stderr,
        address_that_answered: answered_address,
    };
}
