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

/// Import the standard input kind for a run with no input.
/// What:
///     `Stdio::null` gives the child an empty standard input,
///     and `Stdio::piped` opens a pipe.
///     Their sibling `Stdio::inherit` shares this process's input.
/// Why:
///     A host call with input writes that text to a pipe,
///     and one without input gets an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: stdio: ['ignore' | 'pipe', 'pipe', 'pipe'].
/// ```
use std::process::Stdio;

/// Import the deadline span type.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     Each ssh call waits at most its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: timeoutMs.
/// ```
use std::time::Duration;

/// Import the async writer for standard input.
/// What:
///     `AsyncWriteExt::write_all` writes every byte of the input before closing the pipe.
///     Its sibling `write` may write only part.
/// Why:
///     A PowerShell script on standard input must arrive whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.stdin.write(input);
/// child.stdin.end();
/// ```
use tokio::io::AsyncWriteExt as _;
/// Import the async process builder.
/// What:
///     tokio's `Command` starts a program whose output is awaited,
///     and its `Child` can be killed when its future is dropped.
///     Their sibling `std::process::Command` blocks until the program ends and knows no deadline.
/// Why:
///     Every ssh call has a deadline and is killed at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use tokio::process::Command;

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

/// What one program run answered.
/// What:
///     `CommandAnswer` holds exit status,
/// both streams and whether the deadline ended the program.
///     Its sibling is today's `CommandRunAnswer`.
/// Why:
///     The reach probe and ssh calls read these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandRunAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean };
/// ```
pub(super) struct CommandAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended the program.
    pub(super) status: Option<i32>,
    /// Everything the program wrote on standard output.
    pub(super) stdout: String,
    /// Everything the program wrote on standard error.
    pub(super) stderr: String,
    /// Whether this call's deadline ended the program.
    pub(super) timed_out: bool,
}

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
    pub(super) status: Option<i32>,
    /// Standard output of the remote command.
    pub(super) stdout: String,
    /// Standard error of the remote command.
    pub(super) stderr: String,
    /// Whether the deadline or a signal ended the call.
    pub(super) timed_out: bool,
    /// Client messages OpenSSH wrote to `-E`'s file.
    pub(super) messages: String,
    /// Address that answered during reach,
    /// when one did.
    pub(super) address_that_answered: Option<String>,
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

/// Run one configured program without `-E`,
/// keeping its streams and deadline.
/// What:
///     `pub(super) fn run_program_keeping_output` starts the executable with its leading and own words,
///     writes optional input to its standard input,
///     waits up to the deadline and answers its status and streams.
///     Its sibling is today's `runCommandKeepingItsOutput`.
/// Why:
///     The reach probe asks `ssh -G` this way and every ssh call uses the same reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runProgramKeepingOutput(executable, leading, args, input, deadlineMs) { ... }
/// ```
pub(super) fn run_program_keeping_output(
    executable: &str,
    leading: &[String],
    args: &[String],
    input: Option<&str>,
    deadline_ms: u64,
) -> Result<CommandAnswer, std::io::Error> {
    // What: the process builder for this one program.
    // Why:  leading words and the caller's words are added in order.
    let mut command: Command = Command::new(executable);
    command.args(leading);
    command.args(args);
    command.kill_on_drop(true);
    if input.is_some() {
        command.stdin(Stdio::piped());
    } else {
        command.stdin(Stdio::null());
    }
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // What: the loop that waits for the program and the deadline on one thread.
    // Why:  the caller is synchronous and needs no second thread.
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    // What: the answer of this run.
    // Why:  the runtime block returns it to the caller.
    let answer = runtime.block_on(async {
        // What: the started child.
        // Why:  its standard input is taken before waiting for its output.
        let mut child = command.spawn()?;
        // What: the pipe for standard input, or none when the call has no input.
        // Why:  the writer needs the handle separated from the child.
        let stdin_handle = child.stdin.take();
        // What: the input bytes owned by the wait task.
        // Why:  writing may finish after the borrow of the caller's text ends.
        let input_bytes: Vec<u8> = input.unwrap_or("").as_bytes().to_vec();
        // What: the wait for the child and the clock.
        // Why:  a program still running at the deadline is killed when its child is dropped.
        let waited = tokio::time::timeout(Duration::from_millis(deadline_ms), async move {
            if let Some(mut handle) = stdin_handle {
                let _ = handle.write_all(input_bytes.as_slice()).await;
                let _ = handle.shutdown().await;
            }
            return child.wait_with_output().await;
        })
        .await;
        return match waited {
            Ok(Ok(output)) => Ok(CommandAnswer {
                status: output.status.code(),
                stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
                stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
                timed_out: false,
            }),
            Ok(Err(start_error)) => Err(start_error),
            Err(_deadline) => Ok(CommandAnswer {
                status: Option::None,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: true,
            }),
        };
    });
    return answer;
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
    let answer = run_program_keeping_output(
        settings.executable.as_str(),
        settings.leading.as_slice(),
        tail.as_slice(),
        input,
        deadline_ms,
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
