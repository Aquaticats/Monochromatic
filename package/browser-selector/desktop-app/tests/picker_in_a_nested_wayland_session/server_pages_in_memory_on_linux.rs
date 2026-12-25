//! What the waiting server keeps in memory for its next window:
//! after a window closes and the system takes everything it may from the server's cgroup,
//! the next window of the same kind opens with no or few major page faults,
//! and a link in a script the first window did not have is followed the same way.
//!
//! The test needs root,
//! active swap and a writable cgroup2 memory controller,
//! and says which of these is missing when it cannot judge.
//! It judges page fault counts from `/proc/<pid>/stat`,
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
/// I copied them from `src/window_pages_kept_in_memory_on_linux.rs`,
/// the constant `KEEPING_THE_PAGES` of the program this test runs.
/// Why:
///     The test waits for one such line after each window closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPING_THE_PAGES = 'keeping the pages a window needs in memory';
/// ```
const KEEPING_THE_PAGES: &str = "keeping the pages a window needs in memory";

/// The most major page faults a later window may take.
/// The measurement page says the reclaim arm without the change took
/// 383 major faults (376 to 390) in three trials,
/// and the locked remainder is the small library part not locked.
/// Why:
///     Major faults are disk reads;
/// a later window must avoid them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_MAJOR_FAULTS = 64;
/// ```
const MAXIMUM_MAJOR_FAULTS: u64 = 64;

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
        if !controllers.split_whitespace().any(|name| return name == "memory") {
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
            if !enabled.split_whitespace().any(|name| return name == "memory") {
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
            parent.join("cgroup.subtree_control").to_string_lossy().as_ref(),
            "+memory",
        )?;
        let child = parent.join("trial");
        std::fs::create_dir(&child)?;
        // `Ok(Self { parent, child })` returns the group record.
        return Ok(Self { parent, child });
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
    return text.lines().skip(1).any(|line| return !line.trim().is_empty());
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
    // What:     `unsafe { libc::sync() }` writes dirty pages to storage; it is unsafe because it is a C call.
    // Why:      `drop_caches` drops only clean pages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sync();
    // ```
    unsafe {
        libc::sync();
    }
    // `std::fs::write("/proc/sys/vm/drop_caches", "3\n").expect(...)` drops the page cache or stops the test.
    std::fs::write("/proc/sys/vm/drop_caches", "3\n")
        .expect("drop the page cache before the trial");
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
                assert!(status.success(), "the server ended with {status}");
                return;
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
        .arg("300")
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
    // What:     `wait_without_a_session(what, closure)` calls the closure until it answers true, with a limit.
    // Why:      The keeper writes the line from its own thread a moment after the window closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitUntil(() => count(desk.serverLog(), KEEPING_THE_PAGES) >= wanted);
    // ```
    wait_without_a_session(
        "the server to keep the pages its next window needs",
        || return desk.server_log().matches(KEEPING_THE_PAGES).count() >= wanted,
    );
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
    // `for _ in 0..16` allows up to sixteen writes.
    for _ in 0..16 {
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
        // What:     `write_cgroup_file(&cgroup.file("memory.reclaim"), &format!("{before}\n"))` asks the kernel to
        //           reclaim; `if let Err(error) = ... && error.raw_os_error() != Some(libc::EAGAIN)` ignores the
        //           normal shortfall answer, and retries `1G` on `EINVAL`.
        // Why:      The measurement page records `EAGAIN` after partial reclaim as progress.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeFileSync(reclaimPath, `${before}\n`); } catch (error) { if (error.code !== 'EAGAIN') { ... } }
        // ```
        if let Err(error) = write_cgroup_file(
            &cgroup.file("memory.reclaim"),
            &format!("{before}\n"),
        ) && error.raw_os_error() != Some(libc::EAGAIN)
        {
            if error.raw_os_error() == Some(libc::EINVAL) {
                let _ = write_cgroup_file(&cgroup.file("memory.reclaim"), "1G\n");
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
        // `if stable >= 2 { break; }` stops after two quiet writes.
        if stable >= 2 {
            break;
        }
    }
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
    let text = std::fs::read_to_string(format!("/proc/{pid}/stat")).expect("read the server's stat");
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
        if line.contains("-") && line.split_whitespace().nth(1).is_some_and(|perms| return perms.ends_with('p')) {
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
                .trim_start()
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
///     A waiting server whose memory was taken holds its next window's pages,
///     and follows a link in another script for the window after that.
///     Needs root,
///     swap and a writable cgroup2 memory controller;
///     prints which is missing.
/// Why:
///     The previous measurement showed the reclaim arm read 14.39 MB and took 383 major faults;
///     the locked pages must leave none or a bounded remainder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noRequirements)('the waiting server holds what its next window needs', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary, root, swap and a writable cgroup; run via the test.wayland Pants target"]
fn the_waiting_server_holds_the_pages_its_next_window_needs() {
    // What:     `let mut missing = Vec::new();` lists what the test needs; `if unsafe { libc::geteuid() } != 0`
    //           adds root; `if !swap_is_active()` adds swap.
    // Why:      The test says which requirement is missing and judges nothing without them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing = []; if (geteuid() !== 0) missing.push('root'); if (!swapIsActive()) missing.push('swap');
    // ```
    let mut missing = Vec::new();
    if unsafe { libc::geteuid() } != 0 {
        missing.push("root");
    }
    if !swap_is_active() {
        missing.push("swap");
    }
    // `if !missing.is_empty() { eprintln!("skipping ..."); return; }` prints the missing names and leaves.
    if !missing.is_empty() {
        eprintln!(
            "skipping the_waiting_server_holds_the_pages_its_next_window_needs: needs {}",
            missing.join(", ")
        );
        return;
    }
    // What:     `let cgroup = match TrialCgroup::create() { Ok(cgroup) => cgroup, Err(error) => { eprintln!(...);
    //           return; } };` makes the trial's cgroup or prints that a writable cgroup is missing.
    // Why:      The server must be alone in a group whose memory can be reclaimed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cgroup; try { cgroup = TrialCgroup.create(); } catch (error) { console.error(...); return; }
    // ```
    let cgroup = match TrialCgroup::create() {
        Ok(cgroup) => cgroup,
        Err(error) => {
            eprintln!(
                "skipping the_waiting_server_holds_the_pages_its_next_window_needs: needs a writable cgroup2 memory controller under /sys/fs/cgroup: {error}"
            );
            return;
        }
    };
    // What:     `drop_page_cache();` drops the system's clean page cache.
    // Why:      The server's first window then charges its files to its own group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dropPageCache();
    // ```
    drop_page_cache();
    // What:     `Desk::new("server-pages-in-memory")` starts the compositor with fixtures and no server.
    // Why:      The test starts the server itself inside the cgroup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const desk = new Desk('server-pages-in-memory');
    // ```
    let mut desk = Desk::new("server-pages-in-memory");
    // What:     `start_server_in_cgroup(&mut desk, &cgroup, Path::new(SERVER_PROGRAM))` starts the real server;
    //           `desk.listening_server()` waits until it listens and returns its process number.
    // Why:      The server is the program under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = startServerInCgroup(desk, cgroup, SERVER_PROGRAM); const pid = desk.listeningServer();
    // ```
    let mut server = start_server_in_cgroup(&mut desk, &cgroup, Path::new(SERVER_PROGRAM));
    let server_pid = desk.listening_server();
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
    wait_for_keep_passes(&desk, 1);
    reclaim_until_stable(&cgroup);
    // What:     Measures the second ASCII link's major faults and requires at most the bound.
    // Why:      The locked pages must keep its disk reads away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondFaults = openWindowAndCountFaults(desk, pid, secondLink);
    // assert(secondFaults <= MAXIMUM_MAJOR_FAULTS, ...);
    // ```
    let second_faults = open_window_and_count_faults(&mut desk, server_pid, second_link);
    assert!(
        second_faults <= MAXIMUM_MAJOR_FAULTS,
        "the second window took {second_faults} major faults, above {MAXIMUM_MAJOR_FAULTS}; server log:\n{}\nlocked mappings:\n{}",
        desk.server_log(),
        locked_mappings(server_pid)
    );
    wait_for_keep_passes(&desk, 2);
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
    wait_for_keep_passes(&desk, 3);
    reclaim_until_stable(&cgroup);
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
    drop(cgroup);
}
