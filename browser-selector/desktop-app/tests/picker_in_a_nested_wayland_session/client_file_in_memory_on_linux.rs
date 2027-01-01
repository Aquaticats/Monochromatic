//! What the running server does with the client's own file:
//! keeps it in memory so that starting the client takes no major page fault for it,
//! and gives an old file up when an update replaces it.

/// The client's desk and its program path.
/// What:
///     `crate::` starts a path at this test program's own top;
///     `Desk` is the compositor with a disposable home and runtime folder,
///     and `CLIENT_PROGRAM` the path Cargo built the client at.
/// Why:
///     The test runs the real client and server in a compositor of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Desk, CLIENT_PROGRAM } from './running_client.ts';
/// ```
use crate::running_client::{
    CLIENT_PROGRAM,
    Desk,
};
/// The server's program path,
/// an answer,
/// and a wait without a compositor.
/// What:
///     `SERVER_PROGRAM` is the path Cargo built the server at,
///     `answer` reads one answer from the server,
///     and `wait_without_a_session` waits for a condition with a limit.
/// Why:
///     The test starts the server itself and checks that it still answers after an update.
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
///     `Answer` is one of the server's four answers;
///     `Done` is the one for a cancelled window.
/// Why:
///     The probe request is cancelled and its answer checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// Asking the kernel to drop a file's pages.
/// What:
///     `rustix::fs::fadvise` calls `posix_fadvise`;
///     `Advice::DontNeed` asks the kernel to forget the file's cached pages.
/// Why:
///     The control needs the client's file out of memory before the server or client starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `posix_fadvise(fd, 0, 0, POSIX_FADV_DONTNEED)`.
/// ```
use rustix::fs::{
    Advice,
    fadvise,
};
/// The size of one memory page.
/// What:
///     `rustix::param::page_size` answers the kernel's page size in bytes.
/// Why:
///     `mincore` reports one byte for each page of the mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `os.constants` has no page size.
/// ```
use rustix::param::page_size;
/// An open file.
/// What:
///     `File` is a file this value owns and closes when it goes out of use.
/// Why:
///     The drop and the residency check each open the client's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// Opening a file with chosen permissions.
/// What:
///     `OpenOptions` describes how to open a file before it is opened.
/// Why:
///     The test writes then synchronizes the file before it drops its pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `openSync(path, 'r+')`.
/// ```
use std::fs::OpenOptions;
/// The standard library's input and output failures.
/// What:
///     `io::Error::last_os_error` reads the error of the failed C call just made.
/// Why:
///     A failed `mincore` or `wait4` reports the kernel's own reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// The number of an open stream.
/// What:
///     `AsRawFd` is the trait with `as_raw_fd`,
/// which gives the kernel's number of an open file.
/// Why:
///     `mmap` takes the file's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `file.fd`.
/// ```
use std::os::fd::AsRawFd;
/// Making a copied program executable.
/// What:
///     `PermissionsExt` adds Unix mode bits to file permissions.
/// Why:
///     The copies of the programs in a test's home must be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// Paths,
/// borrowed and owned.
/// What:
///     `Path` is a path someone else owns;
///     `PathBuf` is a path this value owns,
///     as `String` is to `str`.
/// Why:
///     Programs and files are named by one,
/// and the copies' paths are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns,
///     the sibling of the borrowed `Path`.
/// Why:
///     The copied programs' paths are kept past the helper that made them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// A started program.
/// What:
///     `Child` is the handle of a program this test started.
/// Why:
///     The server and the client are started directly so the test can count faults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// Where a started program's output goes.
/// What:
///     `Stdio` names standard input,
/// output or error of a child;
///     `Stdio::null()` discards it.
/// Why:
///     The measured client's output is not read and must not fill a pipe.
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
///     No wait of the test is without a limit.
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

/// The words the server logs each time it locks the client file in memory.
/// I copied them from `src/client_file_kept_in_memory_on_linux.rs`,
/// the constant `KEEPING_THE_FILE` of the program this test runs.
/// Why:
///     The update test waits for a second such line after replacing the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPING_THE_FILE = 'keeping the client file in memory';
/// ```
const KEEPING_THE_FILE: &str = "keeping the client file in memory";

/// How long a test waits for a program or a record before failing.
const WAIT_LIMIT: Duration = Duration::from_secs(60);

/// What:
///     Asks the kernel to drop the pages of `path` from memory.
///     `&Path` is a path lent to read.
/// Why:
///     The test asks both before the server starts and while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropFromMemory(path: string): void {
///   const file = openSync(path, 'r+');
///   fsyncSync(file.fd);
///   posixFadvise(file.fd, 0, 0, POSIX_FADV_DONTNEED);
/// }
/// ```
fn drop_file_from_memory(path: &Path) {
    // What:     `OpenOptions::new().read(true).write(true).open(path)` opens the file for reading and writing;
    //           `.expect(...)` stops the test with the words when the file cannot be opened.
    // Why:      `sync_all` needs a writable handle and `posix_fadvise` takes an open file's number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(path, 'r+');
    // ```
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .expect("open the client file to drop it from memory");
    // What:     `.sync_all()` writes the file's dirty pages to disk and waits until they are written;
    //           `.expect(...)` stops the test when the system refuses.
    // Why:      `posix_fadvise` does not drop pages that are still dirty from writing the copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fsyncSync(file.fd);
    // ```
    file.sync_all()
        .expect("the client file could not be written to disk before dropping it");
    // What:     `fadvise(&file, 0, None, Advice::DontNeed)` tells the kernel to drop the whole file's cached
    //           pages; `&file` lends the open file, `None` means to the end, and `.expect(...)` stops the test
    //           when the system refuses the advice.
    // Why:      The control and the measured run must start with the file not in memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // posixFadvise(file.fd, 0, 0, POSIX_FADV_DONTNEED);
    // ```
    fadvise(&file, 0, None, Advice::DontNeed)
        .expect("the kernel refused to drop the client file from memory");
}

/// What:
///     Drops the pages of `path` from memory and proves with `mincore` that they left.
///     `&Path` is a path lent to read.
/// Why:
///     Without the drop the client might find its pages in memory anyway and the test would prove nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropFromMemoryAndProveIt(path: string): void {
///   dropFromMemory(path);
///   if (fileIsInMemory(path)) throw new Error('this file system did not drop the file from memory');
/// }
/// ```
fn drop_file_from_memory_and_prove_it(path: &Path) {
    // What:     Drops the file's pages from memory.
    // Why:      The next check asks the kernel where they went.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dropFromMemory(path);
    // ```
    drop_file_from_memory(path);
    // What:     `if file_is_in_memory(path) { ... }` runs the block when any page is still resident.
    // Why:      A file system that ignores the advice would let a broken server look good; the test says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileIsInMemory(path)) {
    //   throw new Error('this file system did not drop the client file from memory with posix_fadvise(POSIX_FADV_DONTNEED)');
    // }
    // ```
    if file_is_in_memory(path) {
        // What:     `panic!(...)` ends the test with the message; `!` marks a macro, code that writes code.
        // Why:      The test judges nothing when the drop did nothing, and it must not pass silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('this file system did not drop the client file from memory with posix_fadvise(POSIX_FADV_DONTNEED)');
        // ```
        panic!(
            "this file system did not drop the client file from memory with posix_fadvise(POSIX_FADV_DONTNEED), so this test cannot judge whether the server keeps it"
        );
    }
}

/// What:
///     Whether any page of `path` is in memory,
///     as `mincore` reports on a read-only shared mapping of the file.
///     `&Path` is a path lent to read.
/// Why:
///     The drop has to be shown,
///     and this is the kernel's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileIsInMemory(path: string): boolean {
///   const file = openSync(path, 'r');
///   const length = statSync(path).size;
///   const mapping = mmap(null, length, PROT_READ, MAP_SHARED, file.fd, 0);
///   const vec = new Uint8Array(Math.ceil(length / pageSize));
///   mincore(mapping, length, vec);
///   munmap(mapping, length);
///   return vec.some((byte) => (byte & 1) !== 0);
/// }
/// ```
fn file_is_in_memory(path: &Path) -> bool {
    // What:     `File::open(path)` opens the file read-only; `.expect(...)` stops on failure.
    // Why:      The mapping is made from the open file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(path, 'r');
    // ```
    let file = File::open(path).expect("open the client file for mincore");
    // What:     `.metadata().expect(...)` reads the open file's metadata; `.len()` is its length as a `u64`.
    // Why:      `mmap` and `mincore` take the length in bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = statSync(path).size;
    // ```
    let length = usize::try_from(
        file.metadata()
            .expect("read the client file's metadata")
            .len(),
    )
    .expect("the client file fits in memory");
    // What:     `libc::mmap(null_mut(), length, PROT_READ, MAP_SHARED, file.as_raw_fd(), 0)` maps the whole file
    //           read-only and shared at an address the kernel chooses; it is unsafe because it returns a raw
    //           address. `MAP_FAILED` is the failure value that C returns.
    // Why:      `mincore` asks about pages through a mapping of the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mapping = mmap(null, length, PROT_READ, MAP_SHARED, file.fd, 0);
    // ```
    let mapping = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            length,
            libc::PROT_READ,
            libc::MAP_SHARED,
            file.as_raw_fd(),
            0,
        )
    };
    // What:     `assert_ne!(mapping, libc::MAP_FAILED, ...)` stops the test when the mapping failed.
    // Why:      Without a mapping the kernel cannot be asked about the pages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mapping === MAP_FAILED) throw new Error('the client file could not be mapped');
    // ```
    assert_ne!(
        mapping,
        libc::MAP_FAILED,
        "the client file could not be mapped: {}",
        io::Error::last_os_error()
    );
    // What:     `page_size()` is the page size in bytes; `.div_ceil(page)` rounds the page count up.
    // Why:      `mincore` fills one byte for each page of the mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pages = Math.ceil(length / pageSize);
    // ```
    let pages = length.div_ceil(page_size());
    // What:     `vec![0u8; pages]` makes a zero-filled byte list of that length.
    // Why:      `mincore` writes one byte per page into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const residency = new Uint8Array(pages);
    // ```
    let mut residency = vec![0_u8; pages];
    // What:     `libc::mincore(mapping, length, residency.as_mut_ptr())` asks the kernel which pages are resident;
    //           it is unsafe because it writes into the list through a raw pointer and reads the mapping.
    // Why:      Its answer is the proof the drop worked or did not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = mincore(mapping, length, residency);
    // ```
    let result = unsafe { libc::mincore(mapping, length, residency.as_mut_ptr().cast()) };
    // What:     `assert_eq!(result, 0, ...)` stops the test when `mincore` failed.
    // Why:      A failed query is not evidence either way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result !== 0) throw new Error('mincore failed');
    // ```
    assert_eq!(result, 0, "mincore failed: {}", io::Error::last_os_error());
    // What:     `let _ = unsafe { libc::munmap(mapping, length) }` removes the test's mapping again;
    //           `let _` discards the answer.
    // Why:      The test's own mapping must not keep the file alive during later steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // munmap(mapping, length);
    // ```
    let _ = unsafe { libc::munmap(mapping, length) };
    // What:     `.iter().any(|byte| ...)` asks whether any page's low bit is set; `byte & 1 != 0` means resident;
    //           `|byte|` is an arrow function with its parameter between the bars.
    // Why:      One resident page is enough for the drop not to have taken effect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return residency.some((byte) => (byte & 1) !== 0);
    // ```
    return residency.iter().any(|byte| return (*byte & 1) != 0);
}

/// What:
///     A program this test started and the fact that it has been waited for.
///     `reaped` is true once its status was taken,
///     so dropping the record does not kill a reused number.
/// Why:
///     A failed test must not leave a server or client running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChildProgram = { child: ChildProcess; reaped: boolean };
/// ```
struct ChildProgram {
    /// The started program.
    child: Child,
    /// Whether the program was already waited for.
    reaped: bool,
}

/// What:
///     Waiting for a started program and measuring its major page faults.
/// Why:
///     Both tests start real programs and must end them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ChildProgram { majorFaultsAfterExit(): number; waitUntilEnded(): void; }
/// ```
impl ChildProgram {
    /// What:
    ///     Wraps a started program that has not been waited for yet.
    /// Why:
    ///     The record is built right after `spawn`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const started = new ChildProgram(child);
    /// ```
    fn new(child: Child) -> Self {
        // What:     `Self { child, reaped: false }` builds the record with the handle and the unset flag.
        // Why:      Dropping it before waiting kills the program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { child, reaped: false };
        // ```
        return Self {
            child,
            reaped: false,
        };
    }

    /// What:
    ///     Waits for the program to end and answers its major page faults from `wait4`'s resource usage.
    ///     `i64` is a 64-bit signed number,
    ///     the sibling of `u32` and `u64`,
    ///     which matches `ru_majflt` here.
    /// Why:
    ///     Major page faults count reads of the program's pages from the disk,
    ///     not time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// majorFaultsAfterExit(): number {
    ///   const { status, usage } = wait4(this.child.pid, WNOHANG, deadline);
    ///   if (status !== 0) throw new Error('the client failed');
    ///   return usage.ru_majflt;
    /// }
    /// ```
    fn major_faults_after_exit(&mut self) -> i64 {
        // What:     `.id()` is the process number; `i32::try_from` converts it to the C library's signed
        //           32-bit process number; `.expect(...)` stops the test when it does not fit.
        // Why:      `wait4` takes the number as a C integer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = this.child.pid;
        // ```
        let pid = i32::try_from(self.child.id()).expect("a process number");
        // What:     `Instant::now()` starts the wait's clock.
        // Why:      A program that never ends fails the test instead of hanging it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const began = performance.now();
        // ```
        let began = Instant::now();
        // What:     `loop { ... }` repeats until a `return` or a failed assertion.
        // Why:      `wait4` with `WNOHANG` answers at once whether the child has ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (;;) { ... }
        // ```
        loop {
            // What:     `status` receives the exit status; `usage` receives the resource usage.
            //           `unsafe { std::mem::zeroed() }` fills a `libc::rusage` with zero bytes before the call.
            // Why:      `wait4` fills both through pointers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const status = new Int32Array(1); const usage = {};
            // ```
            let mut status: libc::c_int = 0;
            let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
            // What:     `libc::wait4(pid, &mut status, WNOHANG, &mut usage)` asks the kernel for the child's end
            //           without waiting; it is unsafe because it writes through both pointers.
            // Why:      One call both reaps the child and reports its major page faults.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const result = wait4(pid, status, WNOHANG, usage);
            // ```
            let result = unsafe { libc::wait4(pid, &mut status, libc::WNOHANG, &mut usage) };
            // What:     `if result == pid { ... }` is the case the child ended and was reaped.
            // Why:      The usage now holds the child's whole life.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (result === pid) { ... }
            // ```
            if result == pid {
                // What:     `self.reaped = true` records that the child was waited for.
                // Why:      `drop` then does not touch its number again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.reaped = true;
                // ```
                self.reaped = true;
                // What:     `libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0` asks whether the child
                //           ended normally with status zero; `assert!(... , ...)` fails the test otherwise.
                // Why:      A crashed client's fault count would say nothing about a normal start.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!exitedWithZero(status)) throw new Error(`the client ended with status ${status}`);
                // ```
                assert!(
                    libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0,
                    "the client ended with status {status}"
                );
                // What:     `usage.ru_majflt` is the number of major page faults the child took;
                //           no trailing `;` makes it the function's return value.
                // Why:      The test judges this count.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return usage.ru_majflt;
                // ```
                return usage.ru_majflt;
            }
            // What:     `assert!(result >= 0, ...)` stops the test when `wait4` failed; a result of zero still
            //           means the child runs.
            // Why:      Only `0` means "not ended yet".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (result < 0) throw new Error(`wait4 failed: ${errno}`);
            // ```
            assert!(result >= 0, "wait4 failed: {}", io::Error::last_os_error());
            // What:     `assert!(began.elapsed() < WAIT_LIMIT, ...)` fails the test after the limit.
            // Why:      A stuck client must fail, not hang.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (performance.now() - began > WAIT_LIMIT) throw new Error('the client did not end');
            // ```
            assert!(
                began.elapsed() < WAIT_LIMIT,
                "the client did not end within {WAIT_LIMIT:?}"
            );
            // What:     `std::thread::sleep(Duration::from_millis(20))` waits a little before asking again.
            // Why:      The child needs a moment to end after its window closed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await sleep(20);
            // ```
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// What:
    ///     Waits for a program that was asked to leave to end with success.
    /// Why:
    ///     The server is ended by a request and its process reaped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUntilEnded(): void {
    ///   const status = await waitForExit(this.child, WAIT_LIMIT);
    ///   if (!status.success) throw new Error(`the server ended with ${status}`);
    /// }
    /// ```
    fn wait_until_ended(&mut self) {
        // What:     `Instant::now()` starts the wait's clock.
        // Why:      No wait is without a limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const began = performance.now();
        // ```
        let began = Instant::now();
        // What:     `loop { ... }` repeats until the program ends or the limit runs out.
        // Why:      `try_wait` answers nothing while the program still runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (;;) { ... }
        // ```
        loop {
            // What:     `self.child.try_wait()` asks the program's status without blocking; `.expect(...)` stops
            //           on a failed query; `if let Some(status) = ...` runs when it ended.
            // Why:      The status tells whether the end was clean.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const status = tryWait(this.child);
            // if (status !== null) { ... }
            // ```
            if let Some(status) = self.child.try_wait().expect("ask about the server") {
                // What:     `self.reaped = true` records that the program was waited for.
                // Why:      `drop` then has nothing left to do.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.reaped = true;
                // ```
                self.reaped = true;
                // What:     `assert!(status.success(), ...)` fails the test unless the exit status is zero.
                // Why:      A server that crashed fails the test even if its last window was fine.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!status.success) throw new Error(`the server ended with ${status}`);
                // ```
                assert!(status.success(), "the server ended with {status}");
                // What:     `return;` leaves the function with no value.
                // Why:      The program ended cleanly.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return;
                // ```
                return;
            }
            // What:     `assert!(began.elapsed() < WAIT_LIMIT, ...)` fails the test after the limit.
            // Why:      A stuck server must fail, not hang.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (performance.now() - began > WAIT_LIMIT) throw new Error('the server did not end');
            // ```
            assert!(
                began.elapsed() < WAIT_LIMIT,
                "the server did not end within {WAIT_LIMIT:?}"
            );
            // What:     Sleeps a little before asking again.
            // Why:      The server leaves a moment after its answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await sleep(20);
            // ```
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// What:
///     Ends a program this test started when the test fails before it was waited for.
/// Why:
///     A failed test must leave no server running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `using started = { [Symbol.dispose]() { child.kill(); } }`.
/// ```
impl Drop for ChildProgram {
    /// What:
    ///     Kills the program and waits for it when it was not already waited for.
    /// Why:
    ///     Dropping happens on success and on a failed assertion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { if (!this.reaped) { this.child.kill(); this.child.wait(); } }
    /// ```
    fn drop(&mut self) {
        // What:     `if self.reaped { return; }` leaves at once when the program already ended and was waited for.
        // Why:      Touching a waited process number could signal another program that got the number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.reaped) return;
        // ```
        if self.reaped {
            return;
        }
        // What:     `.kill()` sends the program a kill signal and `.wait()` reaps it; `let _` discards failures
        //           because both fail when it ended already.
        // Why:      No started program outlives its test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.child.kill(); this.child.wait();
        // ```
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
///     Copies the built client and server into `desk`'s home,
///     beside each other,
///     and makes both executable.
///     Answers the copied client's path and the copied server's path.
/// Why:
///     The test then drops or replaces its own client file,
///     untouched by other tests that run the build's programs at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyProgramsBesideEachOther(desk: Desk): [client: string, server: string] {
///   const copies = join(desk.hosting.home, 'copies');
///   mkdirSync(copies, { recursive: true });
///   const client = join(copies, 'monochromatic-browser-selector');
///   const server = join(copies, 'monochromatic-browser-selector-server');
///   copyFileSync(CLIENT_PROGRAM, client); copyFileSync(SERVER_PROGRAM, server);
///   chmodSync(client, 0o755); chmodSync(server, 0o755);
///   return [client, server];
/// }
/// ```
fn copy_programs_beside_each_other(desk: &Desk) -> (PathBuf, PathBuf) {
    // What:     `desk.hosting.folder.home()` is the test's disposable home; `.join("copies")` adds a folder.
    // Why:      Copies of both programs stand together away from the build's own files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copies = join(desk.hosting.home, 'copies');
    // ```
    let copies = desk.hosting.folder.home().join("copies");
    // What:     `std::fs::create_dir_all(&copies)` makes the folder and its parents.
    // Why:      Both copied programs are written there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(copies, { recursive: true });
    // ```
    std::fs::create_dir_all(&copies).expect("make the copies' folder");
    // What:     The client's file name is the one the shared crate's command line uses;
    //           `copies.join(...)` names it in the copies' folder.
    // Why:      The copied server finds its client beside itself by that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copiedClient = join(copies, 'monochromatic-browser-selector');
    // ```
    let copied_client = copies.join("monochromatic-browser-selector");
    // What:     `copies.join("monochromatic-browser-selector-server")` names the copied server.
    // Why:      The server's own file must stand beside the client's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copiedServer = join(copies, 'monochromatic-browser-selector-server');
    // ```
    let copied_server = copies.join("monochromatic-browser-selector-server");
    // What:     `std::fs::copy(CLIENT_PROGRAM, &copied_client)` copies the built client;
    //           `.expect(...)` stops on failure.
    // Why:      The test's own client file can then be dropped or replaced alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFileSync(CLIENT_PROGRAM, copiedClient);
    // ```
    std::fs::copy(CLIENT_PROGRAM, &copied_client).expect("copy the client");
    // What:     Copies the built server to stand beside the copied client.
    // Why:      The server reads its own path to find the client file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFileSync(SERVER_PROGRAM, copiedServer);
    // ```
    std::fs::copy(SERVER_PROGRAM, &copied_server).expect("copy the server");
    // What:     `Permissions::from_mode(0o755)` makes the mode bits executable by all and writable by the
    //           owner; `set_permissions` applies them. The two calls make both copies runnable.
    // Why:      A copied program that lost its executable permission could not start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(copiedClient, 0o755); chmodSync(copiedServer, 0o755);
    // ```
    std::fs::set_permissions(&copied_client, std::fs::Permissions::from_mode(0o755))
        .expect("make the copied client executable");
    std::fs::set_permissions(&copied_server, std::fs::Permissions::from_mode(0o755))
        .expect("make the copied server executable");
    // What:     `(copied_client, copied_server)` is a pair; no trailing `;` returns it.
    // Why:      The caller names each copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [copiedClient, copiedServer];
    // ```
    return (copied_client, copied_server);
}

/// What:
///     Starts `program` as the picker server in `desk`,
///     with its output in the log file the desk expects.
///     `&Path` and `&mut Desk` are lent.
/// Why:
///     The test starts the server after dropping the client file or beside a copy of the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startServer(desk: Desk, program: string): ChildProgram {
///   const log = openSync(desk.logPath(), 'w');
///   const child = spawn(program, ['--idle-seconds', '300'], { env: desk.environment, stderr: log, stdout: log });
///   return new ChildProgram(child);
/// }
/// ```
fn start_server(
    desk: &mut Desk,
    program: &Path,
) -> ChildProgram {
    // What:     `desk.log_path()` is where the server's log goes for this test's runtime folder.
    // Why:      The log holds its lines and its output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = desk.logPath();
    // ```
    let log_path = desk.log_path();
    // What:     `.parent()` is the log's folder, `.expect(...)` stops the test when there is none;
    //           `std::fs::create_dir_all` makes it and its parents.
    // Why:      The server writes to a log file that must have a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(logPath), { recursive: true });
    // ```
    std::fs::create_dir_all(log_path.parent().expect("the log has a folder"))
        .expect("make the log's folder");
    // What:     `File::create(&log_path)` makes or empties the log file.
    // Why:      Both standard streams go there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = openSync(logPath, 'w');
    // ```
    let log = File::create(&log_path).expect("make the server's log");
    // What:     `.try_clone()` makes a second handle on the same open file; `.expect(...)` stops on failure.
    // Why:      Standard output and standard error are two placements of one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = log;
    // ```
    let output = log.try_clone().expect("copy the server's log handle");
    // What:     `desk.command(program)` describes `program` with the test's home, runtime folder and display;
    //           `.arg(...)` adds one argument; `.stdout(...)` and `.stderr(...)` send both streams into files.
    // Why:      The server runs as the desktop would start it, and its lines are readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = desk.command(program).arg('--idle-seconds').arg('300');
    // command.stdout = log; command.stderr = output;
    // ```
    let mut command = desk.command(program);
    command
        .arg("--idle-seconds")
        .arg("300")
        .stdout(Stdio::from(output))
        .stderr(Stdio::from(log));
    // What:     `.spawn()` starts the program; `.expect(...)` stops the test when it cannot start.
    // Why:      The returned handle holds its process number and can be waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.spawn();
    // ```
    let child = command.spawn().expect("start the server");
    // What:     `ChildProgram::new(child)` wraps the handle; no trailing `;` returns it.
    // Why:      A failed test ends the server through the wrapper's `drop`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new ChildProgram(child);
    // ```
    return ChildProgram::new(child);
}

/// What:
///     With the client's file dropped from memory before the server starts,
///     the client started while the server runs takes no major page fault.
///     The server is readied by a request from the test itself,
///     which has no client file.
/// Why:
///     Without the server keeping the file,
///     the client reads it from disk and major faults are above zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('no major page fault for the client', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn starting_the_client_while_the_server_runs_takes_no_major_fault_for_the_client_file() {
    // What:     `Desk::new(name)` starts a compositor with fixture browsers and no server.
    // Why:      The server must start after the client file was dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const desk = new Desk('client-file-in-memory');
    // ```
    let mut desk = Desk::new("client-file-in-memory");
    // What:     Copies both built programs into this test's home; `&desk` lends the desk.
    //           The pair's first field is the client's copy and its second the server's.
    // Why:      Other tests start the build's client while this one drops its file;
    //           a copy of its own keeps their page loads from putting the file back in memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [copiedClient, copiedServer] = copyProgramsBesideEachOther(desk);
    // ```
    let (copied_client, copied_server) = copy_programs_beside_each_other(&desk);
    // What:     Drops the copied client's pages and fails the test plainly when the file system did not.
    // Why:      A run where the file stays in memory proves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dropFileFromMemoryAndProveIt(copiedClient);
    // ```
    drop_file_from_memory_and_prove_it(&copied_client);
    // What:     Starts the copied server in the test's desk; `&mut desk` and `&Path` are lent.
    // Why:      The server is the program under test, with its client file beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = startServer(desk, copiedServer);
    // ```
    let mut server = start_server(&mut desk, &copied_server);
    // What:     `desk.listening_server()` waits until the server listens and answers its process number;
    //           `i32::try_from(server.child.id())` turns our child's number into the same type.
    // Why:      The listening process must be the server this test started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(desk.listeningServer(), server.child.pid);
    // ```
    assert_eq!(
        desk.listening_server(),
        i32::try_from(server.child.id()).expect("a process number")
    );
    // What:     `desk.hosting.send_link(link)` sends a request from the test itself, as a client would;
    //           it returns the connection the answer arrives on.
    // Why:      The request can only open a window after the server has finished its startup and locked the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ready = desk.hosting.sendLink('https://example.test/server-ready');
    // ```
    let mut ready = desk.hosting.send_link("https://example.test/server-ready");
    // What:     Waits for one window and its text, presses Escape, and checks the answer is "done";
    //           `answer(&mut ready)` reads the server's answer, `Some(Answer::Done)` matches it.
    // Why:      This proves the server is ready before the measured client starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // desk.hosting.waitForWindows(1);
    // desk.hosting.waitForText('https://example.test/server-ready');
    // desk.hosting.key('esc');
    // assert.deepEqual(answer(ready), 'done');
    // desk.hosting.waitForWindows(0);
    // ```
    desk.hosting.wait_for_windows(1);
    desk.hosting
        .wait_for_text("https://example.test/server-ready");
    desk.hosting.key("esc");
    assert_eq!(answer(&mut ready), Some(Answer::Done));
    desk.hosting.wait_for_windows(0);
    // What:     Drops the client's pages again while the server runs.
    // Why:      A server that only read the file once would let the pages leave; a locked mapping keeps them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dropFromMemory(copiedClient);
    // ```
    drop_file_from_memory(&copied_client);
    // What:     `assert!(file_is_in_memory(&copied_client), ...)` requires the kernel to still report pages
    //           resident after the drop.
    // Why:      The server's locked mapping is what must have kept them in memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(fileIsInMemory(copiedClient), 'the server did not keep the client file in memory');
    // ```
    assert!(
        file_is_in_memory(&copied_client),
        "the server did not keep the client file in memory: posix_fadvise(POSIX_FADV_DONTNEED) dropped it while the server ran"
    );
    // What:     `desk.command(&copied_client)` describes the copied client with the test's environment;
    //           `.arg(...)` gives it one link and `.stdout/.stderr(Stdio::null())` discard its output.
    // Why:      The measured client is started here, with the server already running, and its file is the one
    //           dropped from memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clientCommand = desk.command(copiedClient).arg('https://example.test/measured');
    // clientCommand.stdout = null; clientCommand.stderr = null;
    // ```
    let mut client_command = desk.command(&copied_client);
    client_command
        .arg("https://example.test/measured")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // What:     `.spawn()` starts the client; `ChildProgram::new(...)` wraps its handle.
    // Why:      The wrapper gives its major faults and ends it if the test fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const client = new ChildProgram(clientCommand.spawn());
    // ```
    let mut client = ChildProgram::new(client_command.spawn().expect("start the client"));
    // What:     Waits for the client's window and its text, then presses Escape to end the client.
    // Why:      The client does its whole start before its window appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // desk.hosting.waitForWindows(1);
    // desk.hosting.waitForText('https://example.test/measured');
    // desk.hosting.key('esc');
    // ```
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("https://example.test/measured");
    desk.hosting.key("esc");
    // What:     `client.major_faults_after_exit()` waits for the client, reaps it and answers its major faults.
    // Why:      This count is the test's result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const faults = client.majorFaultsAfterExit();
    // ```
    let faults = client.major_faults_after_exit();
    // What:     `assert_eq!(faults, 0, ...)` fails the test and shows the count when any major fault happened.
    // Why:      A major fault is a page read from the disk, which the budget cannot afford.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(faults, 0, `the client took ${faults} major page faults`);
    // ```
    assert_eq!(
        faults, 0,
        "the client took {faults} major page faults after the server started with the client file dropped from memory"
    );
    // What:     Waits for the window to close, asks the server to leave, and waits for its process to end.
    // Why:      The test leaves no server and no window behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // desk.hosting.waitForWindows(0);
    // desk.askTheServerToLeave();
    // server.waitUntilEnded();
    // ```
    desk.hosting.wait_for_windows(0);
    desk.ask_the_server_to_leave();
    server.wait_until_ended();
}

/// What:
///     A server started beside copies of both programs takes a replaced client file over,
///     logs the new file,
///     and still opens a window for a request.
///     `permissions` and the copies keep the built programs untouched.
/// Why:
///     An update replaces the client's file while the server runs,
///     and the old file must be given up without a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a replaced client file is taken over', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn an_update_that_replaces_the_client_file_releases_the_old_file_and_is_taken_over() {
    // What:     `Desk::new(name)` starts a compositor with fixtures and no server.
    // Why:      The copied server has its runtime folder and home here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const desk = new Desk('client-file-replaced');
    // ```
    let mut desk = Desk::new("client-file-replaced");
    // What:     Copies both built programs into this test's home; `&desk` lends the desk.
    // Why:      The replacement changes only this test's copy of the client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [copiedClient, copiedServer] = copyProgramsBesideEachOther(desk);
    // ```
    let (copied_client, copied_server) = copy_programs_beside_each_other(&desk);
    // What:     `copied_client.parent()` is the copies' folder; `.expect(...)` stops the test when it has none.
    // Why:      The new file is staged beside the client's copy before the rename.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copies = dirname(copiedClient);
    // ```
    let copies = copied_client
        .parent()
        .expect("the copied client has a folder");
    // What:     Starts the copied server with the desk's environment and waits for its log line saying it keeps
    //           the client file in memory.
    // Why:      The first lock must succeed before the replacement is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = startServer(desk, copiedServer);
    // await wait(() => desk.serverLog().includes(KEEPING_THE_FILE));
    // ```
    let mut server = start_server(&mut desk, &copied_server);
    wait_without_a_session("the server to keep the client file in memory", || {
        return desk.server_log().matches(KEEPING_THE_FILE).count() >= 1;
    });
    // What:     `copies.join("new-client")` is the staged new file; copying the client there and making it
    //           executable prepares the replacement.
    // Why:      `std::fs::rename` replaces the destination in one step, as the install task does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staged = join(copies, 'new-client');
    // copyFileSync(CLIENT_PROGRAM, staged);
    // chmodSync(staged, 0o755);
    // ```
    let staged = copies.join("new-client");
    std::fs::copy(CLIENT_PROGRAM, &staged).expect("copy the new client");
    std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))
        .expect("make the new client executable");
    // What:     `std::fs::rename(&staged, &copied_client)` replaces the client's file in one step;
    //           `.expect(...)` stops the test when it fails.
    // Why:      This is what installing a new client does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renameSync(staged, copiedClient);
    // ```
    std::fs::rename(&staged, &copied_client).expect("replace the client file");
    // What:     Waits for a second log line saying the file is kept in memory.
    // Why:      The line is written only after the old mapping is released and the new file locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await wait(() => count(desk.serverLog(), KEEPING_THE_FILE) >= 2);
    // ```
    wait_without_a_session("the server to take the new client file over", || {
        return desk.server_log().matches(KEEPING_THE_FILE).count() >= 2;
    });
    // What:     Sends one request from the test, waits for its window, cancels it and checks the answer.
    // Why:      The server must still work after the replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = desk.hosting.sendLink('https://example.test/after-update');
    // desk.hosting.waitForWindows(1);
    // desk.hosting.waitForText('https://example.test/after-update');
    // desk.hosting.key('esc');
    // assert.deepEqual(answer(request), 'done');
    // desk.hosting.waitForWindows(0);
    // ```
    let mut request = desk.hosting.send_link("https://example.test/after-update");
    desk.hosting.wait_for_windows(1);
    desk.hosting
        .wait_for_text("https://example.test/after-update");
    desk.hosting.key("esc");
    assert_eq!(answer(&mut request), Some(Answer::Done));
    desk.hosting.wait_for_windows(0);
    // What:     Asks the server to leave and waits for its process to end.
    // Why:      The test leaves no server behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // desk.askTheServerToLeave();
    // server.waitUntilEnded();
    // ```
    desk.ask_the_server_to_leave();
    server.wait_until_ended();
}
