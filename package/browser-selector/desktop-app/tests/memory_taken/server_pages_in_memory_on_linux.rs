//! What the waiting server keeps in memory for its next window:
//! after a window closes and the system takes everything it may from the server's cgroup,
//! the next window of the same kind opens with no or few major page faults,
//! and a link in a script the first window did not have is followed the same way.
//! It also checks that a helper inherits no other file,
//! is in the server's cgroup,
//! and is left behind by neither an idle end nor a SIGKILL of the server.
//!
//! The tests need root,
//! active swap and a writable cgroup2 memory controller,
//! and fail naming which of these is missing.
//! They judge page fault counts from `/proc/<pid>/stat`,
//! never time.

/// A desktop for the real client and server.
/// What:
///     `Desk` is the compositor with a disposable home and runtime folder.
/// Why:
///     The server runs in the real headless compositor and its own cgroup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Desk } from './running_client.ts';
/// ```
use crate::running_client::Desk;
/// The server's own tests helper.
/// What:
///     `SERVER_PROGRAM` is the path Cargo built the server at;
///     `answer` reads one answer from the server;
///     `wait_without_a_session` waits for a condition with a limit.
/// Why:
///     The test starts the real server itself and reads its answers and log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM, answer, waitWithoutASession } from './running_server.ts';
/// ```
use crate::running_server::{
    SERVER_PROGRAM,
    answer,
    wait_without_a_session,
};
/// The server's answer to a request.
/// What:
///     `Answer` is one of the server's answers;
/// `Done` is the one for a cancelled window.
/// Why:
///     The test checks each window closes cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// A value that can be written through a shared reference.
/// What:
///     `RefCell` holds a value and lends it to change even through a shared reference.
///     Its sibling `Cell` moves values in and out instead of lending them.
/// Why:
///     `wait_without_a_session` takes a closure that cannot change what it captures,
///     and the wait fills the list of helpers it found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a mutable array in an outer scope.
/// ```
use std::cell::RefCell;
/// An open file.
/// What:
///     `File` owns an open file.
/// Why:
///     The server's log is opened as a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// Opening a file with chosen options.
/// What:
///     `OpenOptions` describes how to open a file.
/// Why:
///     Cgroup files are opened for writing without truncation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// The standard library's input and output failures.
/// What:
///     `io::Error` carries the operating system's reason.
/// Why:
///     Cgroup files and process files can fail to be written or read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Writing to a file.
/// What:
///     `Write::write_all` writes every byte of a slice.
/// Why:
///     Cgroup control files take one written value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::io::Write;
/// Making a copied program executable.
/// What:
///     `PermissionsExt` adds Unix mode bits to file permissions.
/// Why:
///     The test copies the server program to a folder with no helper program beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// A borrowed path and an owned path.
/// What:
///     `Path` is a path someone else owns;
/// `PathBuf` owns its text.
/// Why:
///     The cgroup folders and server program are named by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A started program.
/// What:
///     `Child` is the handle of a program this test started.
/// Why:
///     The server runs in a cgroup of its own and is ended by the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// Where a started program's output goes.
/// What:
///     `Stdio` names standard streams of a child.
/// Why:
///     The server writes its log into the test's runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StdioOptions } from 'node:child_process';
/// ```
use std::process::Stdio;
/// A sender and receiver for one value across threads.
/// What:
///     `mpsc::sync_channel` makes a bounded channel between threads;
///     `recv_timeout` waits for a value only up to a limit.
/// Why:
///     A kernel call that blocks can be given a deadline by running it on another thread and waiting for
///     its answer with a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     Waits and sleeps have limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on a clock that only goes forward.
/// What:
///     `Instant` is such a moment.
/// Why:
///     A wait counts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;
/// The time since the Unix epoch.
/// What:
///     `SystemTime` reads the clock.
/// Why:
///     A unique cgroup folder name keeps one test run apart from another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Date.now()`.
/// ```
use std::time::SystemTime;

/// The words the server logs when a pass kept pages for the next window.
/// I copied them from `src/server_pages_kept_in_memory_on_linux.rs`,
/// the constant `KEEPING_THE_PAGES` of the program this test runs.
/// Why:
///     The test waits for one such line after each window closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPING_THE_PAGES = 'keeping the pages a window needs in memory';
/// ```
const KEEPING_THE_PAGES: &str = "keeping the pages a window needs in memory";

/// The most major page faults a later window may take,
/// set from the measurement on a rented machine (kernel 6.18.64,
/// three trials for each case,
/// the second window's faults after `memory.reclaim` until nothing more went):
/// with the private memory and the file pages held the second window took
/// 0,
/// 0 and 0 major faults;
/// with only the private memory held 186,
/// 186 and 186;
/// with only the file pages held 166,
/// 169 and 180;
/// and with nothing held 358,
/// 366 and 371 (an earlier page measured 383,
/// 376 to 390).
/// The remainder left is small,
/// not none:
/// one rented-machine run on 2026-12-25 took 1 major fault for the second window,
/// and the pass after it reported 4,096 new file bytes held,
/// one page of a file the second window used and the first had not.
/// Red runs without half the locking took 208 and 239 major faults,
/// so any bound below about 16 still tells them apart;
/// this one allows up to two such new pages.
/// Why:
///     Major faults are disk reads;
/// a later window must avoid them but may take a few pages the first window did not touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_MAJOR_FAULTS = 8;
/// ```
const MAXIMUM_MAJOR_FAULTS: u64 = 8;

/// The helper program's path,
/// as Cargo built it for these tests.
/// `env!("CARGO_BIN_EXE_...")` is that path,
/// written into the test while it is built;
/// the `!` marks a macro,
/// code that writes code.
/// Why:
///     The test finds the helper processes by the program they run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_PROGRAM = import.meta.env.CARGO_BIN_EXE;
/// ```
const HELPER_PROGRAM: &str = env!("CARGO_BIN_EXE_monochromatic-browser-selector-file-pages-holder");

/// How long a test waits for a program or a record before failing.
const WAIT_LIMIT: Duration = Duration::from_secs(60);

/// What:
///     One trial's cgroup folder and its child group for the server.
/// Why:
///     `memory.reclaim` on the server's own group takes the server's memory alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrialCgroup = { parent: string; child: string };
/// ```
struct TrialCgroup {
    /// The folder holding the trial's group.
    parent: PathBuf,
    /// The group holding the server alone.
    child: PathBuf,
}

/// What:
///     Creates and removes the trial's cgroup.
/// Why:
///     The test needs the memory controller enabled for the server's group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TrialCgroup { constructor(); [Symbol.dispose](): void; }
/// ```
impl TrialCgroup {
    /// What:
    ///     Makes a parent group and a child group with the memory controller enabled.
    /// Why:
    ///     The server is written into the child group before it execs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(): TrialCgroup;
    /// ```
    fn create() -> io::Result<Self> {
        // What:     `std::fs::read_to_string("/sys/fs/cgroup/cgroup.controllers")?` reads the available controllers;
        //           `if !controllers.split_whitespace().any(|name| name == "memory") { ... }` reports missing memory.
        // Why:      Without the memory controller the group has no `memory.reclaim`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const controllers = readFileSync('/sys/fs/cgroup/cgroup.controllers', 'utf8');
        // if (!controllers.split(/\s+/).includes('memory')) throw new Error('the cgroup has no memory controller');
        // ```
        let controllers = std::fs::read_to_string("/sys/fs/cgroup/cgroup.controllers")?;
        if !controllers
            .split_whitespace()
            .any(|name| return name == "memory")
        {
            return Err(io::Error::other(
                "the cgroup2 root has no memory controller",
            ));
        }
        // What:     `write_cgroup_file("/sys/fs/cgroup/cgroup.subtree_control", "+memory")?` enables the memory
        //           controller for child groups; if it fails because already enabled, reading the file checks that.
        // Why:      Enabling is needed in the root and then in the parent group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeFileSync('/sys/fs/cgroup/cgroup.subtree_control', '+memory'); } catch { ... }
        // ```
        if let Err(error) = write_cgroup_file("/sys/fs/cgroup/cgroup.subtree_control", "+memory") {
            let enabled = std::fs::read_to_string("/sys/fs/cgroup/cgroup.subtree_control")?;
            if !enabled
                .split_whitespace()
                .any(|name| return name == "memory")
            {
                return Err(error);
            }
        }
        // What:     `SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|elapsed| elapsed.as_nanos()).
        //           unwrap_or(0)` makes a unique number for the folder name.
        // Why:      Two test runs must not share a group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stamp = Date.now();
        // ```
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|elapsed| return elapsed.as_nanos())
            .unwrap_or(0);
        // What:     `format!("/sys/fs/cgroup/picker-server-pages-{}-{stamp}", std::process::id())` names the parent;
        //           `std::fs::create_dir(&parent)?` makes it.
        // Why:      The child group must live below a group of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = `/sys/fs/cgroup/picker-server-pages-${process.pid}-${stamp}`; mkdirSync(parent);
        // ```
        let parent = PathBuf::from(format!(
            "/sys/fs/cgroup/picker-server-pages-{}-{stamp}",
            std::process::id()
        ));
        std::fs::create_dir(&parent)?;
        // `write_cgroup_file(&parent.join("cgroup.subtree_control").to_string_lossy(), "+memory")?` enables memory
        // for the child group; `let child = parent.join("trial"); std::fs::create_dir(&child)?;` makes the child.
        write_cgroup_file(
            parent
                .join("cgroup.subtree_control")
                .to_string_lossy()
                .as_ref(),
            "+memory",
        )?;
        let child = parent.join("trial");
        std::fs::create_dir(&child)?;
        // `Ok(Self { parent, child })` returns the group record.
        return Ok(Self {
            parent,
            child,
        });
    }

    /// What:
    ///     The path of a file in the server's child group.
    ///     `name` is the file's name.
    /// Why:
    ///     The test writes the server's process number and reclaims through these files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// file(name: string): string { return join(this.child, name); }
    /// ```
    fn file(
        &self,
        name: &str,
    ) -> String {
        // `self.child.join(name).to_string_lossy().into_owned()` returns the path as owned text.
        return self.child.join(name).to_string_lossy().into_owned();
    }
}

/// What:
///     Removes the trial's groups when the record goes out of use.
/// Why:
///     A failed test leaves no cgroup behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { removeChild(); removeParent(); }
/// ```
impl Drop for TrialCgroup {
    /// Removes the child and parent groups,
    /// retrying a moment while a just-ended process leaves them.
    fn drop(&mut self) {
        // `for _ in 0..10` retries; `let _ = std::fs::remove_dir(...)` discards the error while the group is busy.
        for _ in 0..10 {
            let _ = std::fs::remove_dir(&self.child);
            let _ = std::fs::remove_dir(&self.parent);
            if !self.child.exists() && !self.parent.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// What:
///     Writes `text` to a cgroup control file without truncating it.
///     `path` and `text` are lent.
/// Why:
///     Opening a cgroup file with `write(true)` and writing the value is what the kernel expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCgroupFile(path: string, text: string): void;
/// ```
fn write_cgroup_file(
    path: &str,
    text: &str,
) -> io::Result<()> {
    // What:     `OpenOptions::new().write(true).open(path)?` opens the file for writing; `let mut file = ...` owns
    //           the handle; `file.write_all(text.as_bytes())?` writes every byte.
    // Why:      `fs::write` would try to truncate, which cgroup files refuse or ignore.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(path, 'w'); writeSync(file, Buffer.from(text)); closeSync(file);
    // ```
    let mut file = OpenOptions::new().write(true).open(path)?;
    file.write_all(text.as_bytes())?;
    return Ok(());
}

/// What:
///     Whether `/proc/swaps` lists an active swap device or file.
/// Why:
///     `memory.reclaim` swaps private pages only when swap is active.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function swapIsActive(): boolean;
/// ```
fn swap_is_active() -> bool {
    // What:     `let Ok(text) = std::fs::read_to_string("/proc/swaps") else { return false; };` reads the swap list;
    //           `text.lines().skip(1).any(|line| !line.trim().is_empty())` is true for any entry after the header.
    // Why:      A machine without swap cannot show the private remainder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = readFileSync('/proc/swaps', 'utf8').split('\n'); return lines.slice(1).some((line) => line.trim() !== '');
    // ```
    let Ok(text) = std::fs::read_to_string("/proc/swaps") else {
        return false;
    };
    return text
        .lines()
        .skip(1)
        .any(|line| return !line.trim().is_empty());
}

/// What:
///     Drops the whole system's clean page cache before a trial.
/// Why:
///     The first window then charges the server's files to the server's own cgroup,
///     so reclaim can take them without the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropPageCache(): void { sync(); writeFileSync('/proc/sys/vm/drop_caches', '3\n'); }
/// ```
fn drop_page_cache() {
    // What:     `run_with_deadline(what, work)` runs `work` on another thread and fails naming `what` when it
    //           does not finish within `WAIT_LIMIT`.
    // Why:      Both `sync` and `drop_caches` are kernel calls that can block; every wait in the test ends by
    //           itself and says what it waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withDeadline('sync before dropping the page cache', () => sync());
    // ```
    run_with_deadline("sync before dropping the page cache", || {
        // `unsafe { libc::sync() }` writes dirty pages to storage; it is unsafe because it is a C call.
        unsafe {
            libc::sync();
        }
    });
    // What:     `run_with_deadline(...)` writes `3` to `/proc/sys/vm/drop_caches`, or fails naming the write.
    // Why:      `drop_caches` drops the clean page cache.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withDeadline('writing to /proc/sys/vm/drop_caches', () => writeFileSync('/proc/sys/vm/drop_caches', '3\n'));
    // ```
    let dropped = run_with_deadline("writing 3 to /proc/sys/vm/drop_caches", || {
        return std::fs::write("/proc/sys/vm/drop_caches", "3\n");
    });
    dropped.expect("drop the page cache before the trial");
}

/// What:
///     Runs `work` on a thread of its own and answers its value,
///     failing with `what` when it does not finish within `WAIT_LIMIT`.
///     `work` is taken over by the thread.
/// Why:
///     A blocking kernel call cannot be interrupted from the caller,
///     and the test must fail naming what it
///     waited for rather than hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithDeadline<T>(what: string, work: () => T): T;
/// ```
fn run_with_deadline<T: Send + 'static>(
    what: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    // What:     `mpsc::sync_channel(1)` makes a channel with room for one value.
    // Why:      The worker sends its answer once and ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { port1: sender, port2: receiver } = new MessageChannel();
    // ```
    let (sender, receiver) = mpsc::sync_channel(1);
    // `what.to_owned()` copies the description into owned text for the worker's thread.
    let description = what.to_owned();
    // What:     `std::thread::spawn(closure)` starts a thread running the closure.
    // Why:      Only another thread lets the caller stop waiting on a blocked kernel call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => sender.postMessage(work()));
    // ```
    std::thread::spawn(move || {
        let result = work();
        // What:     `let _ = sender.send(result)` hands the answer over and discards a failure when the wait gave
        //           up already.
        // Why:      Nothing else receives the value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sender.postMessage(work());
        // ```
        let _ = sender.send(result);
    });
    // What:     `receiver.recv_timeout(WAIT_LIMIT)` waits for the answer up to the limit; `match` on its `Result`
    //           takes `Ok(value)` or handles timeout and a worker that ended without a value.
    // Why:      The test must fail saying what it waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = receiver.receiveWithTimeout(WAIT_LIMIT); if (answer === timeout) throw new Error(`${what} did not finish`); return answer;
    // ```
    return match receiver.recv_timeout(WAIT_LIMIT) {
        Ok(value) => value,
        Err(mpsc::RecvTimeoutError::Timeout) => {
            panic!("{description} did not finish within {WAIT_LIMIT:?}");
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("{description} ended without an answer");
        }
    };
}

/// What:
///     Prints one phase's elapsed milliseconds on standard error.
///     `started` is when the test began and `phase` names what it is about to do.
/// Why:
///     A slow or failing run shows in its log where the test spent its time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notePhase(started: number, phase: string): void { console.error(`[${performance.now() - started} ms] ${phase}`); }
/// ```
fn note_phase(
    started: Instant,
    phase: &str,
) {
    eprintln!("[{} ms] {phase}", started.elapsed().as_millis());
}

/// What:
///     A program this test started and the fact that it has been waited for.
/// Why:
///     A failed test must not leave the server running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChildProgram = { child: ChildProcess; reaped: boolean };
/// ```
struct ChildProgram {
    /// The started server.
    child: Child,
    /// Whether the test already waited for it.
    reaped: bool,
}

/// What:
///     Waits for the started server to end.
/// Why:
///     The test ends the server by asking it to leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ChildProgram { waitUntilEnded(): void; }
/// ```
impl ChildProgram {
    /// Wraps a started program that has not been waited for.
    fn new(child: Child) -> Self {
        return Self {
            child,
            reaped: false,
        };
    }

    /// What:
    ///     Waits for the server to end with success,
    ///     failing after the limit.
    /// Why:
    ///     The test leaves no server behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUntilEnded(): void { const status = await waitForExit(this.child, WAIT_LIMIT); if (!status.success) throw ...; }
    /// ```
    fn wait_until_ended(&mut self) {
        // What:     Waits for the server to end and requires a successful status.
        // Why:      The idle end is a clean exit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = waitForEnd(this.child); assert.ok(status.success);
        // ```
        let status = self.wait_for_any_status();
        assert!(status.success(), "the server ended with {status}");
    }

    /// What:
    ///     Waits for the server to end with any status,
    ///     failing after the limit.
    /// Why:
    ///     A server killed with SIGKILL does not end with success.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForAnyStatus(): ExitStatus;
    /// ```
    fn wait_for_any_status(&mut self) -> std::process::ExitStatus {
        // `let began = Instant::now();` starts the wait's clock.
        let began = Instant::now();
        // `loop { ... }` repeats until the server ends or the limit runs out.
        loop {
            // What:     `if let Some(status) = self.child.try_wait().expect("ask about the server")` runs when the
            //           process ended and gives its status.
            // Why:      `try_wait` does not block.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const status = tryWait(this.child); if (status) { ... }
            // ```
            if let Some(status) = self.child.try_wait().expect("ask about the server") {
                self.reaped = true;
                return status;
            }
            // `assert!(began.elapsed() < WAIT_LIMIT, ...)` fails after the limit.
            assert!(
                began.elapsed() < WAIT_LIMIT,
                "the server did not end within {WAIT_LIMIT:?}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// What:
///     Ends a server this test started when the test fails before waiting for it.
/// Why:
///     A failed test must leave no server running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { if (!this.reaped) { this.child.kill(); this.child.wait(); } }
/// ```
impl Drop for ChildProgram {
    /// Kills and reaps the server unless it was already waited for.
    fn drop(&mut self) {
        if self.reaped {
            return;
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
///     Starts the server program in `desk` inside `cgroup`'s child group,
///     with its output in the desk's log file.
///     `&mut Desk`,
///     `&TrialCgroup` and `&Path` are lent.
/// Why:
///     The server alone is in the group that reclaim takes memory from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startServerInCgroup(desk: Desk, cgroup: TrialCgroup, program: string): ChildProgram {
///   const shell = spawn('/bin/sh', ['-c', 'printf %s "$$" > "$PICKER_TEST_CGROUP_PROCS"; exec "$@"', 'wrapper', program, '--idle-seconds', '300']);
///   return new ChildProgram(shell);
/// }
/// ```
fn start_server_in_cgroup(
    desk: &mut Desk,
    cgroup: &TrialCgroup,
    program: &Path,
    idle_seconds: u64,
) -> ChildProgram {
    // What:     `desk.log_path()` is where the server's log goes for this test's runtime folder;
    //           `log_path.parent().expect("the log has a folder")` is its folder.
    // Why:      The server writes its lines to standard error, which this file receives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = desk.logPath(); mkdirSync(dirname(logPath), { recursive: true });
    // ```
    let log_path = desk.log_path();
    std::fs::create_dir_all(log_path.parent().expect("the log has a folder"))
        .expect("make the log's folder");
    // What:     `File::create(&log_path)` makes the log; `.try_clone()` makes a second handle for standard output.
    // Why:      Both streams go to the same log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = openSync(logPath, 'w'); const output = dup(log.fd);
    // ```
    let log = File::create(&log_path).expect("make the server's log");
    let output = log.try_clone().expect("copy the server's log handle");
    // What:     `desk.command(Path::new("/bin/sh"))` starts a shell with the test's environment;
    //           `.env("PICKER_TEST_CGROUP_PROCS", ...)` gives it the group's process list path.
    // Why:      The shell writes its own process number into the group before exec replaces it with the server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = desk.command('/bin/sh');
    // command.env('PICKER_TEST_CGROUP_PROCS', join(cgroup.child, 'cgroup.procs'));
    // ```
    let mut command = desk.command(Path::new("/bin/sh"));
    command.env("PICKER_TEST_CGROUP_PROCS", cgroup.file("cgroup.procs"));
    // What:     `.arg("-c").arg(script).arg("picker-server-wrapper").arg(program)...` passes the script and its
    //           arguments; `.stdout(Stdio::from(output)).stderr(Stdio::from(log))` sends both streams to the log;
    //           `.spawn().expect(...)` starts it.
    // Why:      `exec "$@"` keeps the shell's process number as the server's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['-c', 'printf %s "$$" > "$PICKER_TEST_CGROUP_PROCS"; exec "$@"', 'picker-server-wrapper', program, '--idle-seconds', '300']);
    // command.stdout = output; command.stderr = log; const child = spawn(command);
    // ```
    command
        .arg("-c")
        .arg("printf '%s' \"$$\" > \"$PICKER_TEST_CGROUP_PROCS\"; exec \"$@\"")
        .arg("picker-server-wrapper")
        .arg(program)
        .arg("--idle-seconds")
        .arg(idle_seconds.to_string())
        .stdout(Stdio::from(output))
        .stderr(Stdio::from(log));
    let child = command.spawn().expect("start the server");
    // `ChildProgram::new(child)` wraps the handle; no trailing `;` returns it.
    return ChildProgram::new(child);
}

/// What:
///     Waits until the server's log has at least `wanted` lines saying pages were kept.
///     `&Desk` and the count are lent.
/// Why:
///     The test reclaims only after the keeper finished locking and clearing references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForKeepPasses(desk: Desk, wanted: number): void;
/// ```
fn wait_for_keep_passes(
    desk: &Desk,
    wanted: usize,
) {
    // What:     `let began = Instant::now();` starts the wait's clock; the loop reads the server's log until it
    //           holds `wanted` keep-pass lines, and fails within `WAIT_LIMIT` printing that log.
    // Why:      The keeper writes the line from its own thread a moment after the window closes, and a failure
    //           must say what the server was doing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitUntil(() => count(desk.serverLog(), KEEPING_THE_PAGES) >= wanted, `the server's ${wanted} keep pass`);
    // ```
    let began = Instant::now();
    loop {
        let log = desk.server_log();
        if log.matches(KEEPING_THE_PAGES).count() >= wanted {
            return;
        }
        assert!(
            began.elapsed() < WAIT_LIMIT,
            "the server did not write keep pass {wanted} within {WAIT_LIMIT:?}; its log is:\n{log}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///     Writes `memory.current` to `memory.reclaim` until two writes take less than 32 kB.
///     `&TrialCgroup` is lent.
/// Why:
///     This takes everything the system may take from the server's own group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reclaimUntilStable(cgroup: TrialCgroup): void;
/// ```
fn reclaim_until_stable(cgroup: &TrialCgroup) {
    // What:     `let mut stable = 0;` counts consecutive writes that moved little memory.
    // Why:      Two such writes mean nothing more can be taken now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stable = 0;
    // ```
    let mut stable = 0;
    // `let began = Instant::now();` starts the wait's clock.
    let began = Instant::now();
    // `for iteration in 0..16` allows up to sixteen writes.
    for iteration in 0..16 {
        // What:     `std::fs::read_to_string(cgroup.file("memory.current")).expect(...).trim().parse::<u64>().
        //           expect(...)` reads the bytes of memory the group uses.
        // Why:      The amount written is what the kernel reclaims up to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = Number(readFileSync(join(cgroup, 'memory.current'), 'utf8'));
        // ```
        let before = std::fs::read_to_string(cgroup.file("memory.current"))
            .expect("read memory.current")
            .trim()
            .parse::<u64>()
            .expect("a memory.current number");
        // What:     `assert!(began.elapsed() < WAIT_LIMIT, ...)` fails naming what was waited for when the whole
        //           settling has taken too long.
        // Why:      A missing lock means more memory has to be swapped out, and the wait must still end by
        //           itself with a message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (began.elapsed() >= WAIT_LIMIT) throw new Error(`memory.reclaim did not settle: ${before} bytes after ${iteration} writes`);
        // ```
        assert!(
            began.elapsed() < WAIT_LIMIT,
            "memory.reclaim did not settle within {WAIT_LIMIT:?}: memory.current is {before} bytes after {iteration} writes"
        );
        // What:     `run_with_deadline(what, work)` runs the blocking write on another thread and fails naming
        //           `what` and the bytes asked for when it does not finish within `WAIT_LIMIT`.
        // Why:      A write to `memory.reclaim` swaps pages and can block on a slow disk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // withDeadline(`writing ${before} bytes to memory.reclaim`, () => writeReclaim(before));
        // ```
        let reclaim_path = cgroup.file("memory.reclaim");
        let request = format!("{before}\n");
        let written = run_with_deadline(
            &format!("writing {before} bytes to memory.reclaim"),
            move || return write_cgroup_file(&reclaim_path, &request),
        );
        // What:     `if let Err(error) = written && error.raw_os_error() != Some(libc::EAGAIN)` ignores the normal
        //           shortfall answer, and retries `1G` on `EINVAL` with its own deadline.
        // Why:      `EAGAIN` after partial reclaim is progress.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (writeFailed && error.code !== 'EAGAIN') { ... }
        // ```
        if let Err(error) = written
            && error.raw_os_error() != Some(libc::EAGAIN)
        {
            if error.raw_os_error() == Some(libc::EINVAL) {
                let retry_path = cgroup.file("memory.reclaim");
                let _ = run_with_deadline("writing 1G to memory.reclaim", move || {
                    return write_cgroup_file(&retry_path, "1G\n");
                });
            } else {
                panic!("memory.reclaim failed: {error}");
            }
        }
        // `std::thread::sleep(Duration::from_millis(50))` lets reclaim settle before reading again.
        std::thread::sleep(Duration::from_millis(50));
        // What:     `let after = ...` reads the group's memory after the write.
        // Why:      The difference tells whether this write took memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const after = Number(readFileSync(join(cgroup, 'memory.current'), 'utf8'));
        // ```
        let after = std::fs::read_to_string(cgroup.file("memory.current"))
            .expect("read memory.current")
            .trim()
            .parse::<u64>()
            .expect("a memory.current number");
        // What:     `if before.saturating_sub(after) < 32 * 1024 { stable += 1; } else { stable = 0; }` counts
        //           writes that took little or moved a lot.
        // Why:      Two quiet writes end the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (before - after < 32 * 1024) stable++; else stable = 0;
        // ```
        if before.saturating_sub(after) < 32 * 1024 {
            stable += 1;
        } else {
            stable = 0;
        }
        // `if stable >= 2 { return; }` ends after two quiet writes.
        if stable >= 2 {
            return;
        }
    }
    // What:     A loop that ended without two quiet writes says what it waited for.
    // Why:      A missing lock must fail the test and never hang or pass silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`memory.reclaim did not settle after 16 writes: memory.current is ${current}`);
    // ```
    let current = std::fs::read_to_string(cgroup.file("memory.current"))
        .expect("read memory.current")
        .trim()
        .parse::<u64>()
        .expect("a memory.current number");
    panic!(
        "memory.reclaim did not settle within {WAIT_LIMIT:?} or 16 writes: memory.current is {current} bytes"
    );
}

/// What:
///     Reads the cumulative major page fault count of `pid` from `/proc/<pid>/stat`.
///     `pid` is the process number.
/// Why:
///     The difference across a window counts the major faults that window took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function majorFaults(pid: number): number;
/// ```
fn major_faults(pid: i32) -> u64 {
    // What:     `std::fs::read_to_string(format!("/proc/{pid}/stat")).expect(...)` reads the process's statistics.
    // Why:      Field 12 after the command name is the major fault count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(`/proc/${pid}/stat`, 'utf8');
    // ```
    let text =
        std::fs::read_to_string(format!("/proc/{pid}/stat")).expect("read the server's stat");
    // What:     `text.rsplit_once(')').expect(...).1` takes the fields after the command name in parentheses;
    //           `.split_whitespace().nth(9)` takes field 12 (state is index 0, major faults index 9).
    // Why:      A command name may contain spaces or parentheses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = text.slice(text.lastIndexOf(')') + 1).trim().split(/\s+/); return Number(fields[9]);
    // ```
    let after_name = text
        .rsplit_once(')')
        .expect("a command name in parentheses")
        .1;
    let field = after_name
        .split_whitespace()
        .nth(9)
        .expect("a major fault count");
    // `field.parse::<u64>().expect("a major fault count")` returns the number.
    return field.parse::<u64>().expect("a major fault count");
}

/// What:
///     Opens one link,
///     lets its window show,
///     and answers how many major page faults the server took.
///     `&mut Desk` is lent;
///     `link` is the address shown.
/// Why:
///     The test judges each measured window by this count and never by time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openWindowAndCountFaults(desk: Desk, link: string): number;
/// ```
fn open_window_and_count_faults(
    desk: &mut Desk,
    server_pid: i32,
    link: &str,
) -> u64 {
    // `let before = major_faults(server_pid);` is the count before the link arrives.
    let before = major_faults(server_pid);
    // What:     `desk.hosting.send_link(link)` sends a request from the test itself, as a client would;
    //           `desk.hosting.wait_for_windows(1)` waits for its window; `desk.hosting.wait_for_text(link)` waits
    //           for the window's text.
    // Why:      The faults taken until the text shows are the window's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const connection = desk.hosting.sendLink(link);
    // desk.hosting.waitForWindows(1); desk.hosting.waitForText(link);
    // ```
    let mut connection = desk.hosting.send_link(link);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text(link);
    // `let after = major_faults(server_pid);` is the count while the window is open.
    let after = major_faults(server_pid);
    // What:     `desk.hosting.key("esc")` closes the window; `assert_eq!(answer(&mut connection), Some(Answer::Done))`
    //           checks the answer; `desk.hosting.wait_for_windows(0)` waits for the window to be gone.
    // Why:      The next link comes only after this window closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // desk.hosting.key('esc'); assert.equal(answer(connection), 'done'); desk.hosting.waitForWindows(0);
    // ```
    desk.hosting.key("esc");
    assert_eq!(answer(&mut connection), Some(Answer::Done));
    desk.hosting.wait_for_windows(0);
    // `return after.saturating_sub(before);` returns the faults this window took.
    return after.saturating_sub(before);
}

/// What:
///     Lists the mappings of `pid` that have locked pages,
///     from `/proc/<pid>/smaps`.
///     `pid` is the process number.
/// Why:
///     A test failure shows which files the keeper locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockedMappings(pid: number): string;
/// ```
fn locked_mappings(pid: i32) -> String {
    // `let text = std::fs::read_to_string(...).unwrap_or_default();` reads the map list or answers empty.
    let text = std::fs::read_to_string(format!("/proc/{pid}/smaps")).unwrap_or_default();
    // `let mut current = String::new(); let mut lines = Vec::new();` starts the summary's lines and the mapping header.
    let mut current = String::new();
    let mut lines = Vec::new();
    // `for line in text.lines()` visits each line.
    for line in text.lines() {
        // What:     `line.contains("-") && ...` recognizes a mapping header line.
        // Why:      A mapping's `Locked:` line follows its header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.endsWith('p') && line.includes('-')) current = line;
        // ```
        if line.contains("-")
            && line
                .split_whitespace()
                .nth(1)
                .is_some_and(|perms| return perms.ends_with('p'))
        {
            current = line.to_owned();
        }
        // What:     `if let Some(rest) = line.strip_prefix("Locked:")` takes the locked kilobytes line;
        //           `rest.trim_start()... != "0"` keeps mappings with locked pages.
        // Why:      Unlocked mappings are not of interest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.startsWith('Locked:') && Number(line.split(/\s+/)[1]) > 0) lines.push(`${current} -> ${line}`);
        // ```
        if let Some(rest) = line.strip_prefix("Locked:")
            && rest
                .split_whitespace()
                .next()
                .is_some_and(|value| return value != "0")
        {
            lines.push(format!("{current} -> {line}"));
        }
    }
    // `lines.join("\n")` returns the summary.
    return lines.join("\n");
}

/// What:
///     Fails with the names of every requirement that is missing:
///     root,
///     active swap,
///     and a writable cgroup2 memory controller under `/sys/fs/cgroup`.
///     Answers the trial's cgroup when all are there.
/// Why:
///     The memory-taken tests need all three and must say which one is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireTrialCgroup(): TrialCgroup;
/// ```
fn require_trial_cgroup() -> TrialCgroup {
    // `let mut missing: Vec<&str> = Vec::new();` lists the missing names.
    let mut missing: Vec<&str> = Vec::new();
    // What:     `unsafe { libc::geteuid() } != 0` adds root; `!swap_is_active()` adds swap.
    // Why:      Root is needed for `/proc/sys/vm/drop_caches` and the cgroup, and swap shows the private
    //           remainder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (geteuid() !== 0) missing.push('root'); if (!swapIsActive()) missing.push('swap');
    // ```
    if unsafe { libc::geteuid() } != 0 {
        missing.push("root");
    }
    if !swap_is_active() {
        missing.push("swap");
    }
    // What:     `match TrialCgroup::create()` takes the cgroup or adds the cgroup controller to the missing list.
    // Why:      Without it the group has no `memory.reclaim`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cgroup; try { cgroup = TrialCgroup.create(); } catch { missing.push('writable cgroup2 memory controller'); }
    // ```
    let created = TrialCgroup::create();
    let cgroup = match created {
        Ok(cgroup) => Some(cgroup),
        Err(_error) => {
            missing.push("writable cgroup2 memory controller under /sys/fs/cgroup");
            None
        }
    };
    // What:     `if !missing.is_empty() { panic!(...); }` fails naming every missing requirement.
    // Why:      The tests fail rather than pass when they cannot judge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (missing.length > 0) throw new Error(`the memory-taken test needs: ${missing.join(', ')}`);
    // ```
    if !missing.is_empty() {
        panic!("the memory-taken test needs: {}", missing.join(", "));
    }
    return cgroup.expect("the cgroup was made");
}

/// What:
///     The process numbers of the helper programs that are direct children of `server_pid`,
///     found by scanning `/proc` for a process whose program is `HELPER_PROGRAM` and whose parent is
///     `server_pid`.
/// Why:
///     The tests check each helper's open files and that none outlives the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function helperProcesses(serverPid: number): number[];
/// ```
fn helper_processes(server_pid: i32) -> Vec<i32> {
    // `let helper = std::fs::canonicalize(HELPER_PROGRAM).expect(...);` resolves the helper's path to compare
    // with `/proc/<pid>/exe`.
    let helper = std::fs::canonicalize(HELPER_PROGRAM).expect("the helper program exists");
    // `let mut found: Vec<i32> = Vec::new();` collects the helper process numbers.
    let mut found: Vec<i32> = Vec::new();
    // `for entry in std::fs::read_dir("/proc").expect("list the processes")` visits each process folder.
    for entry in std::fs::read_dir("/proc").expect("list the processes") {
        // What:     `entry.ok()?.file_name().to_str()?.parse().ok()` keeps only numeric names as process numbers;
        //           `let Ok(process) = ... else { continue; }` skips the rest. `.ok()` drops errors and `?` in a
        //           closure is not used here, so the parsing is done with plain `parse` and `ok`.
        // Why:      `/proc` holds other entries such as `self` and `sys`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const process = Number(entry.name); if (!Number.isInteger(process)) continue;
        // ```
        let Ok(found_entry) = entry else {
            continue;
        };
        let name = found_entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        let Ok(process) = text.parse::<i32>() else {
            continue;
        };
        // Reads the process's program and parent process number.
        let Ok(program) = std::fs::read_link(format!("/proc/{process}/exe")) else {
            continue;
        };
        if program != helper {
            continue;
        }
        let Ok(status) = std::fs::read_to_string(format!("/proc/{process}/status")) else {
            continue;
        };
        // What:     `status.lines().find_map(|line| line.strip_prefix("PPid:")...)` finds the parent line and
        //           parses its number.
        // Why:      Helpers of another test's server run the same program, so only this server's children count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ppid = Number(status.split('\n').find((l) => l.startsWith('PPid:')).split(/\s+/)[1]);
        // ```
        let parent = status.lines().find_map(|line| {
            let rest = line.strip_prefix("PPid:")?;
            return rest.trim().parse::<i32>().ok();
        });
        if parent == Some(server_pid) {
            found.push(process);
        }
    }
    return found;
}

/// What:
///     Waits until the server has at least one helper process,
///     and answers their process numbers.
/// Why:
///     A test inspects the helpers only after the keeper started them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForHelpers(serverPid: number): number[];
/// ```
fn wait_for_helpers(server_pid: i32) -> Vec<i32> {
    // `let helpers: RefCell<Vec<i32>> = RefCell::new(Vec::new());` holds the found helpers.
    let helpers: RefCell<Vec<i32>> = RefCell::new(Vec::new());
    // What:     `wait_without_a_session(what, closure)` repeats the closure until it answers true, with a limit;
    //           the closure borrows the list to change it with `.borrow_mut()`, stores the helpers it found and
    //           answers whether any exist.
    // Why:      The keeper spawns helpers on its own thread a moment after the window closed, and the wait's
    //           closure cannot capture a mutable binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitUntil(() => (helpers = helperProcesses(serverPid)).length > 0);
    // ```
    wait_without_a_session("the server to start a helper", || {
        *helpers.borrow_mut() = helper_processes(server_pid);
        return !helpers.borrow().is_empty();
    });
    return helpers.into_inner();
}

/// What:
///     The targets of every open file descriptor of `pid`,
///     as `/proc/<pid>/fd` links point.
/// Why:
///     A helper inherits no other file:
///     its descriptors are only its two pipes and `/dev/null`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFileTargets(pid: number): string[];
/// ```
fn open_file_targets(pid: i32) -> Vec<String> {
    // `let mut targets: Vec<String> = Vec::new();` holds each target.
    let mut targets: Vec<String> = Vec::new();
    // `for entry in std::fs::read_dir(format!("/proc/{pid}/fd")).expect(...)` visits each descriptor.
    for entry in std::fs::read_dir(format!("/proc/{pid}/fd")).expect("list the helper's open files")
    {
        let Ok(found_entry) = entry else {
            continue;
        };
        // What:     `std::fs::read_link(found_entry.path())` answers the descriptor's target; `.to_string_lossy()
        //           .into_owned()` turns it into owned text.
        // Why:      A socket target names its protocol (`socket:[...]`) and a pipe its kind (`pipe:[...]`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // targets.push(readlinkSync(entry.path()));
        // ```
        if let Ok(target) = std::fs::read_link(found_entry.path()) {
            targets.push(target.to_string_lossy().into_owned());
        }
    }
    return targets;
}

/// What:
///     The lines of `/proc/<pid>/cgroup`,
///     trimmed.
/// Why:
///     The helpers must be in the server's control group,
///     and that group's process list must empty when both end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cgroupLines(pid: number): string;
/// ```
fn cgroup_lines(pid: i32) -> String {
    // `std::fs::read_to_string(...).unwrap_or_default().trim().to_owned()` answers the trimmed text.
    return std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
        .unwrap_or_default()
        .trim()
        .to_owned();
}

/// What:
///     Waits until the trial cgroup lists no process.
///     `cgroup` is the trial's group.
/// Why:
///     Neither an idle end nor a SIGKILL may leave the server or a helper behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilCgroupEmpty(cgroup: TrialCgroup): void;
/// ```
fn wait_until_cgroup_empty(cgroup: &TrialCgroup) {
    // What:     `wait_without_a_session(what, closure)` repeats the closure until the group's `cgroup.procs` is
    //           empty, with a limit; `.trim().is_empty` asks whether it lists nothing.
    // Why:      A process leaves the group a moment after it exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitUntil(() => readFileSync(cgroup.procs, 'utf8').trim() === '');
    // ```
    wait_without_a_session("the trial cgroup to hold no process", || {
        return std::fs::read_to_string(cgroup.file("cgroup.procs"))
            .unwrap_or_default()
            .trim()
            .is_empty();
    });
}

/// What:
///     Checks that every helper of `server_pid` is in the server's cgroup,
///     and that each has only its two pipes and `/dev/null` open,
///     and answers the helpers' process numbers.
/// Why:
///     A helper inherits no other file,
///     not the listening socket and not the Wayland connection,
///     and its memory counts in the server's group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkHelpers(serverPid: number): number[];
/// ```
fn check_helpers(server_pid: i32) -> Vec<i32> {
    // Waits for at least one helper and takes the list.
    let helpers = wait_for_helpers(server_pid);
    // `let server_group = cgroup_lines(server_pid);` is the server's control group.
    let server_group = cgroup_lines(server_pid);
    // `for helper in &helpers` visits each helper.
    for helper in &helpers {
        // What:     `assert_eq!(cgroup_lines(*helper), server_group, ...)` requires the helper in the server's group.
        // Why:      Its locked memory then counts in the group the test reclaims.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.equal(cgroupLines(helper), serverGroup);
        // ```
        assert_eq!(
            cgroup_lines(*helper),
            server_group,
            "helper {helper} is not in the server's cgroup"
        );
        // What:     `let targets = open_file_targets(*helper);` reads the helper's descriptors;
        //           the assertions require two pipes, one `/dev/null` and nothing else, so no socket is open.
        // Why:      A helper keeps no listening socket and no Wayland connection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const targets = openFileTargets(helper); assert.equal(targets.filter((t) => t.startsWith('pipe:')).length, 2); assert.equal(targets.filter((t) => t === '/dev/null').length, 1); assert.equal(targets.length, 3);
        // ```
        let targets = open_file_targets(*helper);
        let pipes = targets
            .iter()
            .filter(|target| return target.starts_with("pipe:"))
            .count();
        let nulls = targets
            .iter()
            .filter(|target| return target.as_str() == "/dev/null")
            .count();
        assert_eq!(
            targets.len(),
            3,
            "helper {helper} has open files besides its two pipes and /dev/null: {targets:?}"
        );
        assert_eq!(
            pipes, 2,
            "helper {helper} does not have exactly two pipes: {targets:?}"
        );
        assert_eq!(
            nulls, 1,
            "helper {helper} does not have exactly one /dev/null: {targets:?}"
        );
        for target in &targets {
            assert!(
                target.starts_with("pipe:") || target == "/dev/null",
                "helper {helper} inherited another file: {target}"
            );
        }
    }
    return helpers;
}

/// What:
///     A waiting server whose memory was taken holds its next window's pages,
///     and follows a link in another script for the window after that.
///     Needs root,
///     swap and a writable cgroup2 memory controller;
///     fails naming which is missing.
/// Why:
///     The measurement showed a server whose memory had been taken read 14.39 MB and took 383 major faults;
///     the private pages and the helpers' file pages must leave none or a bounded remainder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the waiting server holds what its next window needs', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary, root, swap and a writable cgroup; run via the test.memory-taken Pants target"]
fn the_waiting_server_holds_the_pages_its_next_window_needs() {
    // `let started = Instant::now();` starts the phase timing printed in the log.
    let started = Instant::now();
    // Makes the trial's cgroup or fails naming the missing requirement.
    let cgroup = require_trial_cgroup();
    // What:     `drop_page_cache();` drops the system's clean page cache.
    // Why:      The server's first window then charges its files to its own group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dropPageCache();
    // ```
    drop_page_cache();
    note_phase(started, "page cache dropped");
    // What:     `Desk::new("server-pages-in-memory")` starts the compositor with fixtures and no server.
    // Why:      The test starts the server itself inside the cgroup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const desk = new Desk('server-pages-in-memory');
    // ```
    let mut desk = Desk::new("server-pages-in-memory");
    note_phase(started, "compositor started");
    // What:     `start_server_in_cgroup(&mut desk, &cgroup, Path::new(SERVER_PROGRAM), 300)` starts the real
    //           server with a five-minute idle time; `desk.listening_server()` waits until it listens and
    //           returns its process number.
    // Why:      The server is the program under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = startServerInCgroup(desk, cgroup, SERVER_PROGRAM, 300); const pid = desk.listeningServer();
    // ```
    let mut server = start_server_in_cgroup(&mut desk, &cgroup, Path::new(SERVER_PROGRAM), 300);
    let server_pid = desk.listening_server();
    note_phase(started, "server listening");
    assert_eq!(
        server_pid,
        i32::try_from(server.child.id()).expect("a process number")
    );
    // What:     The first link is plain Latin script, and the second is another link of the same kind.
    // Why:      One first window loads the server's fonts and pages; the second measures what was kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLink = 'https://example.test/first'; const secondLink = 'https://example.test/second';
    // ```
    let first_link = "https://example.test/first";
    let second_link = "https://example.test/second";
    // What:     Opens the first window without judging faults, waits for its keeper pass, then reclaims the
    //           server's memory until nothing more goes.
    // Why:      The measured second window opens after its memory was taken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openAndClose(desk, firstLink); waitForKeepPasses(desk, 1); reclaimUntilStable(cgroup);
    // ```
    let _ = open_window_and_count_faults(&mut desk, server_pid, first_link);
    note_phase(started, "first window opened and closed");
    wait_for_keep_passes(&desk, 1);
    note_phase(started, "first keep pass written");
    // What:     Waits for a helper and checks it is in the server's cgroup and has only its two pipes and
    //           `/dev/null` open.
    // Why:      The helper must inherit no other file and its memory must count in the server's group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const helpers = checkHelpers(serverPid); assert.ok(helpers.length > 0);
    // ```
    let _helpers = check_helpers(server_pid);
    note_phase(started, "helpers checked");
    reclaim_until_stable(&cgroup);
    note_phase(started, "server memory reclaimed");
    // What:     Measures the second ASCII link's major faults and requires at most the bound.
    // Why:      The locked pages must keep its disk reads away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondFaults = openWindowAndCountFaults(desk, pid, secondLink);
    // assert(secondFaults <= MAXIMUM_MAJOR_FAULTS, ...);
    // ```
    let second_faults = open_window_and_count_faults(&mut desk, server_pid, second_link);
    note_phase(started, "second window opened and closed");
    // What:     `eprintln!` prints the measured count to the test's standard error; the `!` marks a macro.
    // Why:      A reader of the run's log sees what the window took beside the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(`the second window took ${secondFaults} major faults`);
    // ```
    eprintln!("the second window took {second_faults} major faults");
    assert!(
        second_faults <= MAXIMUM_MAJOR_FAULTS,
        "the second window took {second_faults} major faults, above {MAXIMUM_MAJOR_FAULTS}; server log:\n{}\nlocked mappings:\n{}",
        desk.server_log(),
        locked_mappings(server_pid)
    );
    wait_for_keep_passes(&desk, 2);
    let _ = check_helpers(server_pid);
    // What:     A link in Cyrillic, a script the first link did not have, opens and closes without judging its
    //           faults; then the keeper pass runs and reclaim takes the server's memory again.
    // Why:      This shows the change follows fonts loaded later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cyrillicLink = 'https://example.test/Привет'; openAndClose(desk, cyrillicLink); waitForKeepPasses(desk, 3); reclaimUntilStable(cgroup);
    // ```
    let cyrillic_first_link = "https://example.test/Привет";
    let _ = open_window_and_count_faults(&mut desk, server_pid, cyrillic_first_link);
    note_phase(started, "cyrillic window opened and closed");
    wait_for_keep_passes(&desk, 3);
    note_phase(started, "third keep pass written");
    reclaim_until_stable(&cgroup);
    note_phase(started, "server memory reclaimed again");
    // What:     Another Cyrillic link of the same kind measures faults and requires at most the bound.
    // Why:      The pages the Cyrillic window loaded must be kept for the next one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cyrillicSecondLink = 'https://example.test/Проверка'; const fourthFaults = openWindowAndCountFaults(desk, pid, cyrillicSecondLink);
    // assert(fourthFaults <= MAXIMUM_MAJOR_FAULTS, ...);
    // ```
    let cyrillic_second_link = "https://example.test/Проверка";
    let fourth_faults = open_window_and_count_faults(&mut desk, server_pid, cyrillic_second_link);
    note_phase(started, "fourth window opened and closed");
    eprintln!("the fourth window took {fourth_faults} major faults");
    assert!(
        fourth_faults <= MAXIMUM_MAJOR_FAULTS,
        "the fourth window took {fourth_faults} major faults, above {MAXIMUM_MAJOR_FAULTS}; server log:\n{}\nlocked mappings:\n{}",
        desk.server_log(),
        locked_mappings(server_pid)
    );
    wait_for_keep_passes(&desk, 4);
    // What:     Asks the server to leave, waits for it to end, and lets the cgroup go.
    // Why:      The server ends after its idle time and nothing outlives it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // desk.askTheServerToLeave(); server.waitUntilEnded();
    // ```
    desk.ask_the_server_to_leave();
    server.wait_until_ended();
    note_phase(started, "server ended");
    wait_until_cgroup_empty(&cgroup);
    drop(cgroup);
}

/// What:
///     Waits until none of `helpers` is still running the helper program,
///     failing after the limit.
/// Why:
///     A helper ends when the server ends,
///     however the server ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertHelpersGone(helpers: number[]): void;
/// ```
fn assert_helpers_gone(helpers: &[i32]) {
    // `let helper = std::fs::canonicalize(HELPER_PROGRAM).expect(...);` is the helper's resolved path.
    let helper = std::fs::canonicalize(HELPER_PROGRAM).expect("the helper program exists");
    // `let began = Instant::now();` starts the wait's clock.
    let began = Instant::now();
    // `loop { ... }` repeats until none is left or the limit runs out.
    loop {
        // What:     `let mut remaining = 0_usize;` counts the helpers still found; `for pid in helpers` visits
        //           each recorded process number; `std::fs::read_link(...).ok() == Some(helper.clone())` checks
        //           whether it still runs the helper program.
        // Why:      A gone process has no `/proc/<pid>/exe`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let remaining = 0; for (const pid of helpers) if (readlinkSync(`/proc/${pid}/exe`) === helper) remaining++;
        // ```
        let mut remaining = 0_usize;
        for pid in helpers {
            if std::fs::read_link(format!("/proc/{pid}/exe")).ok().as_ref() == Some(&helper) {
                remaining += 1;
            }
        }
        // `if remaining == 0 { return; }` ends the wait when none is left.
        if remaining == 0 {
            return;
        }
        // What:     `assert!(began.elapsed() < WAIT_LIMIT, ...)` fails after the limit with the left helpers.
        // Why:      A helper that outlives its server is the defect the test looks for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (began.elapsed() > WAIT_LIMIT) throw new Error(`helpers left: ${helpers}`);
        // ```
        assert!(
            began.elapsed() < WAIT_LIMIT,
            "{remaining} helpers are still running after the server ended: {helpers:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///     A server that ends by its idle time leaves no helper behind.
///     Needs root,
///     swap and a writable cgroup2 memory controller;
///     fails naming which is missing.
/// Why:
///     The helper sleeps in a read on its pipe,
///     whose writing end only the server holds,
///     so ending the server ends the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an idle end leaves no helper', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary, root, swap and a writable cgroup; run via the test.memory-taken Pants target"]
fn an_idle_end_leaves_no_helper_behind() {
    let cgroup = require_trial_cgroup();
    drop_page_cache();
    let mut desk = Desk::new("server-idle-no-helper");
    // What:     `start_server_in_cgroup(..., 2)` starts the server with a two-second idle time.
    // Why:      The test waits for the server to end by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = startServerInCgroup(desk, cgroup, SERVER_PROGRAM, 2); const pid = desk.listeningServer();
    // ```
    let mut server = start_server_in_cgroup(&mut desk, &cgroup, Path::new(SERVER_PROGRAM), 2);
    let server_pid = desk.listening_server();
    // Opens and closes one window so the keeper starts its helper, then checks the helper.
    let _ = open_window_and_count_faults(&mut desk, server_pid, "https://example.test/first");
    wait_for_keep_passes(&desk, 1);
    let helpers = check_helpers(server_pid);
    // What:     `server.wait_until_ended()` waits for the two-second idle end;
    //           `wait_until_cgroup_empty(&cgroup)` waits until nothing is left in the group.
    // Why:      The server ends by its idle time and its helper must end with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // server.waitUntilEnded(); waitUntilCgroupEmpty(cgroup); assertHelpersGone(helpers);
    // ```
    server.wait_until_ended();
    wait_until_cgroup_empty(&cgroup);
    assert_helpers_gone(&helpers);
    drop(cgroup);
}

/// What:
///     A server killed with SIGKILL leaves no helper behind.
///     Needs root,
///     swap and a writable cgroup2 memory controller;
///     fails naming which is missing.
/// Why:
///     Killing the server closes its writing end of the helper's pipe,
///     which is the helper's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('SIGKILL leaves no helper', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary, root, swap and a writable cgroup; run via the test.memory-taken Pants target"]
fn a_killed_server_leaves_no_helper_behind() {
    let cgroup = require_trial_cgroup();
    drop_page_cache();
    let mut desk = Desk::new("server-killed-no-helper");
    // What:     `start_server_in_cgroup(..., 300)` starts the server with a long idle time.
    // Why:      The test ends the server by force before its idle time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = startServerInCgroup(desk, cgroup, SERVER_PROGRAM, 300); const pid = desk.listeningServer();
    // ```
    let mut server = start_server_in_cgroup(&mut desk, &cgroup, Path::new(SERVER_PROGRAM), 300);
    let server_pid = desk.listening_server();
    // Opens and closes one window so the keeper starts its helper, then checks the helper.
    let _ = open_window_and_count_faults(&mut desk, server_pid, "https://example.test/first");
    wait_for_keep_passes(&desk, 1);
    let helpers = check_helpers(server_pid);
    // What:     `server.child.kill()` sends SIGKILL on Unix; `server.wait_for_any_status()` reaps it and marks
    //           it waited for.
    // Why:      A server ended by force must still end its helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // server.child.kill(); server.waitForAnyStatus();
    // ```
    server.child.kill().expect("kill the server with SIGKILL");
    let status = server.wait_for_any_status();
    assert!(!status.success(), "the killed server ended with {status}");
    // Waits until nothing remains in the group and no helper process is left.
    wait_until_cgroup_empty(&cgroup);
    assert_helpers_gone(&helpers);
    drop(cgroup);
}

/// What:
///     A server with no helper program beside it writes one line that the helper program is missing,
///     starts nothing again after a later window,
///     and still shows windows.
///     Needs root,
///     swap and a writable cgroup2 memory controller;
///     fails naming which is missing.
/// Why:
///     The descriptor closing before exec must leave open the pipe through which the start reports a missing
///     program;
///     otherwise the server would think a helper started that never ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a server without its helper program still shows windows', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary, root, swap and a writable cgroup; run via the test.memory-taken Pants target"]
fn a_server_without_a_helper_program_logs_it_once_and_still_shows_windows() {
    let cgroup = require_trial_cgroup();
    drop_page_cache();
    let mut desk = Desk::new("server-without-helper");
    // What:     Copies the server program alone into the test's folder, with no helper program beside it.
    // Why:      The server looks for the helper beside its own file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copied = join(folder, 'monochromatic-browser-selector-server'); copyFileSync(SERVER_PROGRAM, copied); chmodSync(copied, 0o755);
    // ```
    let copied = desk
        .hosting
        .folder
        .path
        .join("monochromatic-browser-selector-server");
    std::fs::copy(SERVER_PROGRAM, &copied).expect("copy the server program");
    std::fs::set_permissions(&copied, std::fs::Permissions::from_mode(0o755))
        .expect("make the copied server executable");
    let mut server = start_server_in_cgroup(&mut desk, &cgroup, &copied, 300);
    let server_pid = desk.listening_server();
    let _ = open_window_and_count_faults(&mut desk, server_pid, "https://example.test/first");
    wait_for_keep_passes(&desk, 1);
    // What:     `let log_after_first = desk.server_log();` reads what the server wrote so far;
    //           `.matches("the helper program").count()` counts its lines naming the missing helper.
    // Why:      The missing program must be named once and no helper may have started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = desk.serverLog(); assert.equal(count(log, 'the helper program'), 1); assert.equal(helperProcesses(pid).length, 0);
    // ```
    let log_after_first = desk.server_log();
    assert_eq!(
        log_after_first.matches("the helper program").count(),
        1,
        "the missing helper was not named once; log:\n{log_after_first}"
    );
    assert!(
        log_after_first.contains("could not be started"),
        "the line does not say the helper could not be started; log:\n{log_after_first}"
    );
    assert!(
        helper_processes(server_pid).is_empty(),
        "a helper ran although its program is missing"
    );
    let _ = open_window_and_count_faults(&mut desk, server_pid, "https://example.test/second");
    wait_for_keep_passes(&desk, 2);
    let log_after_second = desk.server_log();
    assert_eq!(
        log_after_second.matches("the helper program").count(),
        1,
        "the missing helper was named again after a later window; log:\n{log_after_second}"
    );
    assert!(
        helper_processes(server_pid).is_empty(),
        "a helper ran although its program is missing"
    );
    desk.ask_the_server_to_leave();
    server.wait_until_ended();
    wait_until_cgroup_empty(&cgroup);
    drop(cgroup);
}

/// What:
///     A killed helper's pages are held again after the next window closes.
///     Needs root,
///     swap and a writable cgroup2 memory controller;
///     fails naming which is missing.
/// Why:
///     A helper killed when the system ran out of memory releases its pages;
///     the server must notice it ended and offer those pages to a new helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a killed helper is replaced after the next window', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary, root, swap and a writable cgroup; run via the test.memory-taken Pants target"]
fn a_killed_helper_s_held_pages_are_held_again_after_the_next_window() {
    let cgroup = require_trial_cgroup();
    drop_page_cache();
    let mut desk = Desk::new("helper-killed-and-replaced");
    let mut server = start_server_in_cgroup(&mut desk, &cgroup, Path::new(SERVER_PROGRAM), 300);
    let server_pid = desk.listening_server();
    let _ = open_window_and_count_faults(&mut desk, server_pid, "https://example.test/first");
    wait_for_keep_passes(&desk, 1);
    let helpers = check_helpers(server_pid);
    let killed = helpers[0];
    // What:     `unsafe { libc::kill(killed, libc::SIGKILL) }` kills the chosen helper at once.
    // Why:      It is the process the server must notice ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(killed, 'SIGKILL');
    // ```
    let answered = unsafe { libc::kill(killed, libc::SIGKILL) };
    assert_eq!(answered, 0, "kill helper {killed}");
    assert_helpers_gone(&[killed]);
    let _ = open_window_and_count_faults(&mut desk, server_pid, "https://example.test/second");
    wait_for_keep_passes(&desk, 2);
    // What:     `desk.server_log().lines().filter(|line| line.contains(KEEPING_THE_PAGES)).last()` takes the
    //           latest keep-pass line; the assertion requires it to say that new file bytes were held.
    // Why:      The killed helper's pages must have been offered and held again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastKeep = desk.serverLog().split('\n').filter((line) => line.includes(KEEPING_THE_PAGES)).at(-1) ?? '';
    // assert(!lastKeep.includes(' 0 new file bytes held,'), lastKeep);
    // ```
    let log = desk.server_log();
    let last_keep_line = log
        .lines()
        .filter(|line| return line.contains(KEEPING_THE_PAGES))
        .next_back()
        .unwrap_or("");
    assert!(
        !last_keep_line.contains(" 0 new file bytes held,"),
        "the pages the killed helper held were not asked for again: {last_keep_line}\n{log}"
    );
    let helpers_now = helper_processes(server_pid);
    assert!(
        !helpers_now.is_empty(),
        "no helper runs after the killed one: {log}"
    );
    assert!(
        !helpers_now.contains(&killed),
        "the killed helper {killed} is still listed: {helpers_now:?}"
    );
    desk.ask_the_server_to_leave();
    server.wait_until_ended();
    wait_until_cgroup_empty(&cgroup);
    drop(cgroup);
}
