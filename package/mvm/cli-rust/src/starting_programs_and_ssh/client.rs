//! What:
//!     Runs one configured SSH program with both streams kept,
//!     optional standard input,
//!     a deadline and `-E` messages in a file of its own.
//! Why:
//!     Today's host calls keep ssh's own messages apart from the remote command's output and tell a deadline stop from an answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-client.ts and running-a-command-keeping-its-output.ts
//! ```

/// Import the environment reader for a unique message-file name.
/// What:
///     `std::process::id` names this process and `SystemTime` reads the wall clock.
///     Their sibling `Instant` measures spans rather than naming a moment.
/// Why:
///     Each message file needs a name no other call in this process uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use std::process;
/// Import the atomic counter that keeps repeated names unique in one process.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// Import the clock used in the unique name.
use std::time::{
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Import the filesystem calls that remove the message file and read it.
/// What:
///     `std::fs::read_to_string` reads the messages and `std::fs::remove_file` deletes the file.
///     Their sibling `read` returns bytes.
/// Why:
///     The file lives only for one ssh call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, rm } from 'node:fs/promises';
/// ```
use std::fs;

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

/// Import the shared program runner and its answer type.
/// What:
///     `run_program` starts one program with its words and deadline,
/// writing optional standard input,
///     and `ProgramAnswer` holds its status and streams.
///     Their sibling is today's `runCommandKeepingItsOutput`.
/// Why:
///     The reach probe and every ssh call use the one runner with input and process-tree stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommandKeepingItsOutput } from '../running-a-command-keeping-its-output.ts';
/// ```
/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each ssh call starts with the environment and folder of who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared program runner for who asked.
/// What:
///     `run_program_for` starts one program with who asked's environment and folder.
///     Its sibling `run_program` keeps the process value for providers not moved yet.
/// Why:
///     Every ssh call runs in the caller's folder with the caller's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommandKeepingItsOutput } from '../running-a-command-keeping-its-output.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    ProgramAnswer,
    run_program_for,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Every ssh call starts with its caller's environment and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the SSH settings.
/// What:
///     `SshSettings` holds the configured executable and leading words.
///     Its sibling is today's `hostSshCommand` result.
/// Why:
///     Every ssh call starts that same configured program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SshSettings } from './settings.ts';
/// ```
use super::settings::SshSettings;

/// What one `ssh` call answered.
/// What:
///     `HostSshAnswer` adds ssh's own messages and an address that answered before ssh started.
///     Its sibling is today's `HostSshAnswer`.
/// Why:
///     A broken connection is told from a broken remote command by the client's own messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostSshAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean; messages: string; addressThatAnswered?: string };
/// ```
pub(crate) struct HostSshAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended the program.
    pub(crate) status: Option<i32>,
    /// Standard output of the remote command.
    pub(crate) stdout: String,
    /// Standard error of the remote command.
    pub(crate) stderr: String,
    /// Whether the deadline or a signal ended the call.
    pub(crate) timed_out: bool,
    /// Client messages OpenSSH wrote to `-E`'s file.
    pub(crate) messages: String,
    /// Address that answered during reach,
    /// when one did.
    pub(crate) address_that_answered: Option<String>,
}

/// Counter part of the unique message-file names.
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(0);

/// Build one name no other call in this process uses.
/// What:
///     `pub(crate) fn unique_token() -> String` combines the process number,
/// a counter and the wall clock's nanoseconds in hexadecimal.
///     Its sibling is today's `randomUUID`.
/// Why:
///     OpenSSH's message file and the host's temporary file need unique names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uniqueToken = () => randomUUID();
/// ```
pub(crate) fn unique_token() -> String {
    let count: u64 = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|span| return span.as_nanos())
        .unwrap_or(0);
    return format!("{:x}-{:x}-{:x}", process::id(), count, nanos);
}

/// Run `ssh` once with its configured words and a message file of its own.
/// What:
///     `pub(super) fn run_ssh` prepends the configured leading words and `-E <log>`,
///     runs the command with its deadline and standard input,
///     reads and removes the message file and answers both streams,
///     the client's messages and the timeout flag.
///     Its sibling is today's `runHostSsh`.
/// Why:
///     A call that never reached the host is told from one whose connection broke.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runHostSsh({ args, deadlineMs, folder, input, program, leading }) { ... }
/// ```
pub(super) fn run_ssh(
    who: &WhoAsked,
    settings: &SshSettings,
    args: &[String],
    deadline_ms: u64,
    folder: &Path,
    input: Option<&str>,
) -> HostSshAnswer {
    // What: the file `ssh -E` writes its client messages to.
    // Why:  the remote command's standard error is kept apart from ssh's own.
    let log: PathBuf = folder.join(format!("log-{}", unique_token()));
    let log_text: String = log.to_string_lossy().into_owned();
    // What: the words after ssh's leading ones.
    // Why:  `-E` goes before the call's own options and destination.
    let mut tail: Vec<String> = Vec::with_capacity(args.len() + 2);
    tail.push(String::from("-E"));
    tail.push(log_text);
    tail.extend_from_slice(args);
    // What: when this call started.
    // Why:  today's program also treats a call that ended within a hundred milliseconds of its deadline as timed out.
    let started_at: Instant = Instant::now();
    let tail_texts: Vec<&str> = tail.iter().map(|word| return word.as_str()).collect();
    let answer: Result<ProgramAnswer, std::io::Error> = run_program_for(
        who,
        settings.executable.as_str(),
        settings.leading.as_slice(),
        tail_texts.as_slice(),
        &[],
        input,
        Some(deadline_ms),
    );
    // What: the client messages left in the file, empty when ssh wrote none.
    // Why:  both success and failure read them before the file goes.
    let messages: String = fs::read_to_string(log.as_path()).unwrap_or_default();
    let _ = fs::remove_file(log.as_path());
    return match answer {
        Ok(finished) => {
            let elapsed_ms: u128 = started_at.elapsed().as_millis();
            let near_deadline: bool = elapsed_ms >= u128::from(deadline_ms.saturating_sub(100));
            return HostSshAnswer {
                status: finished.status,
                stdout: finished.stdout,
                stderr: finished.stderr,
                timed_out: finished.timed_out || near_deadline,
                messages,
                address_that_answered: Option::None,
            };
        }
        Err(_start_error) => HostSshAnswer {
            status: Option::None,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            messages,
            address_that_answered: Option::None,
        },
    };
}
