//! One helper program that holds file pages in memory,
//! and the conversation the server has with it.
//!
//! A helper locks up to its own process's lock limit (`RLIMIT_MEMLOCK`),
//! which is this process's limit that the helper inherits.
//! The server starts it with its standard input and output as pipes,
//! its standard error discarded and every other file closed before it execs.

/// The standard library's input and output,
/// and its buffered reader.
/// What:
///     `io` carries `Read`,
/// `Write`,
/// `Result` and `Error`;
///     `BufReader` reads a helper's answers in blocks;
///     `BufWriter` would buffer writes,
/// which is not used here.
/// Why:
///     The conversation over the helper's pipes can fail,
///     and an answer arrives in small pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io::{
    self,
    BufReader,
    Write,
};
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
///     Its sibling `PathBuf` owns its text.
/// Why:
///     The helper program stands beside the server's own file,
///     and the caller lends that path to the function that starts the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// Starting another program with control over its files.
/// What:
///     `CommandExt` adds `pre_exec`,
///     which runs a closure in the child before it execs the helper.
/// Why:
///     The helper must inherit no other file of the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `spawn` options close other descriptors.
/// ```
use std::os::unix::process::CommandExt;
/// A started program and its streams.
/// What:
///     `Child` is the handle of a started helper;
///     `ChildStdin` and `ChildStdout` are the pipes of its conversation;
///     `Command` describes a program before starting it;
///     `Stdio` names where its streams go.
/// Why:
///     The server writes requests and reads answers over the helper's pipes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    ChildStdin,
    ChildStdout,
    Command,
    Stdio,
};

/// The conversation with a helper.
/// What:
///     `FileRangeToHold` is one requested range;
///     `FileRangeAnswer` is its answer;
///     `write_request` and `read_answers` are the two directions;
///     `self` names the module itself so the call sites read as a conversation.
/// Why:
///     The helper reads and writes the same format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as conversation from '@monochromatic-dev/browser-selector-shared/file-pages-asked-of-a-helper';
/// ```
use browser_selector_shared_by_client_and_server::file_pages_asked_of_a_helper::{
    self as conversation,
    FileRangeAnswer,
    FileRangeToHold,
};

/// What:
///     One started helper program and its pipes.
///     `child` keeps the started program and reaps it on drop;
///     `stdin` and `stdout` carry the conversation;
///     `remaining` is how many bytes this helper can still lock.
/// Why:
///     Each helper has its own lock limit and stays alive to hold what it locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Helper = { child: ChildProcess; stdin: ChildStdin; stdout: BufReader<ChildStdout>; remaining: number };
/// ```
pub(crate) struct Helper {
    /// The started helper program.
    pub(crate) child: Child,
    /// The pipe the helper reads requests from.
    stdin: ChildStdin,
    /// The pipe the helper writes answers to.
    stdout: BufReader<ChildStdout>,
    /// How many bytes this helper may still lock.
    pub(crate) remaining: u64,
}

/// What:
///     Ends a helper that is dropped,
///     killing and reaping it if it still runs.
/// Why:
///     A helper whose pipe broke must leave no process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { this.child.kill(); this.child.wait(); }
/// ```
impl Drop for Helper {
    /// What:
    ///     Kills the helper and waits for it;
    ///     both calls fail only when it already ended.
    /// Why:
    ///     The server keeps no abandoned child.
    fn drop(&mut self) {
        // `let _ = self.child.kill();` ends the helper; `let _ = self.child.wait();` reaps it.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
///     Starts one helper program at `helper_program`,
///     with `helper_capacity` as its lock room,
///     with its standard input and output as pipes and its standard error discarded,
///     and with every other file closed before it execs.
/// Why:
///     The helper inherits no other file:
///     not the listening socket,
///     not the Wayland connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnHelper(helperProgram: string, helperCapacity: number): Helper;
/// ```
pub(crate) fn spawn_helper(
    helper_program: &Path,
    helper_capacity: u64,
) -> io::Result<Helper> {
    // What:     `Command::new(helper_program)` describes the helper program.
    //           `.stdin(Stdio::piped())` and `.stdout(Stdio::piped())` make its two pipes;
    //           `.stderr(Stdio::null())` discards its error output; `.env_clear()` gives it no environment.
    // Why:      The server talks to the helper over the two pipes only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(helperProgram, [], { stdio: ['pipe', 'pipe', 'ignore'], env: {} });
    // ```
    let mut command = Command::new(helper_program);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env_clear();
    // What:     `unsafe { command.pre_exec(|| { ... }) }` sets a closure that runs in the child after `fork`
    //           and before `exec`; it is unsafe because only a few operations are safe at that moment.
    //           Inside it, `libc::syscall(libc::SYS_close_range, 3_u32, u32::MAX, 0_u32)` closes every
    //           descriptor above standard error in one call; when that call fails, a loop closes descriptors
    //           3 to 1024 one by one.
    // Why:      The child inherits the server's descriptors across `fork`, and without this it would keep the
    //           listening socket and the Wayland connection open. `CLOSE_RANGE_CLOEXEC` marks them to be closed
    //           by the exec, which leaves the pipe open through which `std::process::Command` learns that
    //           exec failed; closing that pipe would hide a missing helper program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // There is no Node equivalent that runs before exec; `spawn` with `detached` closes nothing by itself.
    // ```
    unsafe {
        command.pre_exec(|| {
            let marked = libc::syscall(
                libc::SYS_close_range,
                3_u32,
                u32::MAX,
                libc::CLOSE_RANGE_CLOEXEC,
            );
            if marked != 0 {
                for descriptor in 3..=1024 {
                    let _ = libc::fcntl(descriptor, libc::F_SETFD, libc::FD_CLOEXEC);
                }
            }
            return Ok(());
        });
    }
    // What:     `command.spawn()?` starts the helper; `child.stdin.take()` and `child.stdout.take()` take
    //           its two pipe ends out of the handle; `.ok_or_else(|| ...)` turns a missing pipe into a
    //           failure; `?` returns a failure at once.
    // Why:      The server keeps both pipe ends for the conversation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(command); const stdin = child.stdin; const stdout = child.stdout;
    // ```
    let mut child = command.spawn()?;
    let stdin = child.stdin.take().ok_or_else(|| {
        return io::Error::other("the helper program has no pipe for requests");
    })?;
    let stdout = child.stdout.take().ok_or_else(|| {
        return io::Error::other("the helper program has no pipe for answers");
    })?;
    // `Ok(Helper { ... })` is the tail expression; `remaining` starts at the helper's lock limit.
    return Ok(Helper {
        child,
        stdin,
        stdout: BufReader::new(stdout),
        remaining: helper_capacity,
    });
}

/// What:
///     Writes one request to a helper and reads its answers.
///     `helper` is lent to change,
///     and `ranges` are lent to read.
/// Why:
///     The conversation has one request and its answers in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askHelper(helper: Helper, ranges: FileRangeToHold[]): FileRangeAnswer[];
/// ```
pub(crate) fn ask_helper(
    helper: &mut Helper,
    ranges: &[FileRangeToHold],
) -> io::Result<Vec<FileRangeAnswer>> {
    // What:     `conversation::write_request(&mut helper.stdin, ranges)?` writes the request; `&mut` lends the
    //           pipe to write; `?` returns a failure at once. `helper.stdin.flush()?` sends it.
    // Why:      The helper sleeps in a read and answers only after a whole request arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeRequest(helper.stdin, ranges); helper.stdin.flush();
    // ```
    conversation::write_request(&mut helper.stdin, ranges)?;
    helper.stdin.flush()?;
    // What:     `conversation::read_answers(&mut helper.stdout)` reads one answer for each range; `&mut` lends
    //           the pipe to read.
    // Why:      The answers say what was held and why less was held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readAnswers(helper.stdout);
    // ```
    return conversation::read_answers(&mut helper.stdout);
}

/// What:
///     Reads this process's soft `RLIMIT_MEMLOCK` with `getrlimit`,
///     answering `u64::MAX` when it is unlimited.
/// Why:
///     Each helper inherits this limit,
///     and the server starts as many helpers as the pages need at this size each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockLimitBytes(): number;
/// ```
pub(crate) fn lock_limit_bytes() -> u64 {
    // `libc::rlimit { rlim_cur: 0, rlim_max: 0 }` is the record `getrlimit` fills.
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // What:     `unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) }` asks for the lock limit; it is
    //           unsafe because it is a C call and `&mut limit` lends the record to fill.
    // Why:      The helper's capacity is this process's limit, which the helper inherits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = getrlimit(RLIMIT_MEMLOCK, limit);
    // ```
    let answered = unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) };
    // A failed call counts as no allowance; the infinite value counts as unlimited.
    if answered != 0 {
        return 0;
    }
    if limit.rlim_cur == libc::RLIM_INFINITY {
        return u64::MAX;
    }
    // `limit.rlim_cur as u64` views the soft limit as a 64-bit unsigned number.
    return limit.rlim_cur as u64;
}
