//! The helper program alone,
//! spoken to over its pipes:
//! a wrong inode,
//! a missing file,
//! a refused lock and a closed pipe.
//! None of these needs root,
//! swap,
//! a cgroup or a compositor.

/// The request and answer records of the conversation.
/// What:
///     `FileRangeToHold` is one requested range;
///     `HoldingOutcome` is how much of it was held;
///     `read_answers` and `write_request` are the two directions.
/// Why:
///     These tests speak the same protocol the server speaks to its helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as conversation from '@monochromatic-dev/browser-selector-shared/file-pages-asked-of-a-helper';
/// ```
use browser_selector_shared_by_client_and_server::file_pages_asked_of_a_helper::{
    FileRangeToHold,
    HoldingOutcome,
    read_answers,
    write_request,
};
/// The kernel's page size.
/// What:
///     `rustix::param::page_size` answers one page's byte length.
/// Why:
///     The refused-lock test gives the helper a limit of one page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `os.constants` has no page size.
/// ```
use rustix::param::page_size;
/// The standard library's input and output.
/// What:
///     `io` carries `Error` and `Result`;
///     `BufReader` reads the helper's answers in blocks;
///     `Write` gives `flush` and `write_all`.
/// Why:
///     The tests read the helper's pipes and flush their writes.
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
/// An open file's metadata.
/// What:
///     `MetadataExt` adds `dev` and `ino` to file metadata on Unix.
/// Why:
///     The tests build requests with the real file's device and inode,
///     and with a wrong inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::MetadataExt;
/// Setting a limit on the helper before it starts.
/// What:
///     `CommandExt` adds `pre_exec`,
///     which runs a closure in the child before it execs the helper.
/// Why:
///     One test gives the helper a lock limit of one page so its lock is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: set the child's rlimit before exec.
/// ```
use std::os::unix::process::CommandExt;
/// A borrowed path and an owned path.
/// What:
///     `Path` is a path someone else owns;
///     `PathBuf` owns its text.
/// Why:
///     The tests write a temporary file and name its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A started program and its streams.
/// What:
///     `Child` is the started helper;
///     `ChildStdin` and `ChildStdout` are its two pipes;
///     `Command` describes the program;
///     `Stdio` names where its streams go.
/// Why:
///     The tests start the real helper program and talk to it.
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
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     Waiting for the helper to end has a limit.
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
///     The wait for the helper counts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// The helper program Cargo built for these tests.
/// What:
///     `env!("CARGO_BIN_EXE_...")` is its path,
/// written into the test while it is built;
///     the `!` marks a macro,
/// code that writes code.
/// Why:
///     The tests run the real program of the code they test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_PROGRAM = import.meta.env.CARGO_BIN_EXE;
/// ```
const HELPER_PROGRAM: &str = env!("CARGO_BIN_EXE_monochromatic-browser-selector-file-pages-holder");

/// How long the helper may take to end in a test.
/// Why:
///     A helper that never ends fails the test instead of hanging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_LIMIT = 10000;
/// ```
const WAIT_LIMIT: Duration = Duration::from_secs(10);

/// What:
///     One started helper and the two pipe ends the test uses.
/// Why:
///     Each test starts its own helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HelperConversation = { child: ChildProcess; stdin?: ChildStdin; stdout: BufReader<ChildStdout> };
/// ```
struct HelperConversation {
    /// The started helper program.
    child: Child,
    /// The pipe the helper reads requests from,
    /// or nothing once a test closed it.
    stdin: Option<ChildStdin>,
    /// The pipe the helper writes answers to.
    stdout: BufReader<ChildStdout>,
}

/// What:
///     Starts the helper program with pipes for its input and output and a discarded error stream.
///     `lock_limit` is the lock limit in bytes to give it before it execs,
///     or nothing for the inherited one.
/// Why:
///     The tests need to speak to a real helper,
///     and one test needs its lock refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startHelper(lockLimit?: number): HelperConversation;
/// ```
fn start_helper(lock_limit: Option<u64>) -> HelperConversation {
    // Describes the helper with its pipes and no error output.
    let mut command = Command::new(HELPER_PROGRAM);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // What:     `if let Some(bytes) = lock_limit` runs when a limit is given; `unsafe { command.pre_exec(...) }`
    //           sets the child's `RLIMIT_MEMLOCK` with `setrlimit` before it execs the helper.
    // Why:      A helper with a lock limit of one page answers that it holds less.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lockLimit !== undefined) command.onSpawn(() => setrlimit(RLIMIT_MEMLOCK, lockLimit));
    // ```
    if let Some(bytes) = lock_limit {
        unsafe {
            command.pre_exec(move || {
                let limit = libc::rlimit {
                    rlim_cur: bytes as libc::rlim_t,
                    rlim_max: bytes as libc::rlim_t,
                };
                let answered = libc::setrlimit(libc::RLIMIT_MEMLOCK, &limit);
                if answered != 0 {
                    return Err(io::Error::last_os_error());
                }
                return Ok(());
            });
        }
    }
    // What:     `command.spawn().expect(...)` starts the helper; `.stdin.take()` and `.stdout.take()` take its
    //           pipe ends out of the handle.
    // Why:      The test writes requests and reads answers over them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(command); return { child, stdin: child.stdin, stdout: child.stdout };
    // ```
    let mut child = command.spawn().expect("start the helper");
    let stdin = child.stdin.take().expect("the helper's request pipe");
    let stdout = child.stdout.take().expect("the helper's answer pipe");
    return HelperConversation {
        child,
        stdin: Some(stdin),
        stdout: BufReader::new(stdout),
    };
}

/// What:
///     Asks a helper to hold `ranges` and reads one answer for each.
///     `helper` is lent to change;
///     `ranges` are lent to read.
/// Why:
///     Every test makes one request and checks its answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(helper: HelperConversation, ranges: FileRangeToHold[]): FileRangeAnswer[];
/// ```
fn ask(
    helper: &mut HelperConversation,
    ranges: &[FileRangeToHold],
) -> Vec<browser_selector_shared_by_client_and_server::file_pages_asked_of_a_helper::FileRangeAnswer>
{
    // What:     `helper.stdin.as_mut().expect(...)` takes the open request pipe from its slot, lent to write;
    //           `write_request(stdin, ranges)` writes the request and `.flush()` sends it.
    // Why:      The helper sleeps in a read until the whole request arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdin = helper.stdin!; writeRequest(stdin, ranges); stdin.flush();
    // ```
    let stdin = helper.stdin.as_mut().expect("the request pipe is open");
    write_request(stdin, ranges).expect("write a request");
    stdin.flush().expect("flush the request");
    // Reads one answer for each range and returns them.
    return read_answers(&mut helper.stdout).expect("read the answers");
}

/// What:
///     Waits for `helper` to end,
///     killing it after the limit.
///     Answers its exit status.
/// Why:
///     A helper that never ends must fail the test and leave no process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForEnd(helper: HelperConversation): ExitStatus;
/// ```
fn wait_for_end(mut helper: HelperConversation) -> std::process::ExitStatus {
    // `let began = Instant::now();` starts the wait's clock.
    let began = Instant::now();
    // `loop { ... }` repeats until the helper ends or the limit runs out.
    loop {
        // What:     `if let Some(status) = helper.child.try_wait().expect(...)` takes the status when the
        //           helper ended.
        // Why:      `try_wait` does not block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = tryWait(helper.child); if (status) return status;
        // ```
        if let Some(status) = helper.child.try_wait().expect("ask about the helper") {
            return status;
        }
        // What:     `assert!(began.elapsed() < WAIT_LIMIT, ...)` fails after the limit; the block before the
        //           failure kills and reaps the helper.
        // Why:      No test waits forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (began.elapsed() > WAIT_LIMIT) { helper.child.kill(); throw new Error('the helper did not end'); }
        // ```
        if began.elapsed() >= WAIT_LIMIT {
            let _ = helper.child.kill();
            let _ = helper.child.wait();
            panic!("the helper did not end within {WAIT_LIMIT:?}");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
///     Makes a disposable folder under Cargo's test folder for one test,
///     with a file of `bytes` bytes in it.
///     `name` names the test.
///     Answers the folder and the file's path.
/// Why:
///     The tests need a real file whose device and inode they know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureFile(name: string, bytes: number): [string, string];
/// ```
fn fixture_file(
    name: &str,
    bytes: usize,
) -> (PathBuf, PathBuf) {
    // `Path::new(env!("CARGO_TARGET_TMPDIR"))` is the folder Cargo gives a test for its files.
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    // `let _ = std::fs::remove_dir_all(&folder);` clears a previous run's folder; `&folder` lends it.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("make the test's folder");
    // `folder.join("fixture.bin")` is the file's path; `vec![0_u8; bytes]` is its content.
    let file = folder.join("fixture.bin");
    std::fs::write(&file, vec![0_u8; bytes]).expect("write the fixture file");
    return (folder, file);
}

/// What:
///     A request for a file's pages whose inode is one more than the file's own.
/// Why:
///     A file replaced on disk has another inode,
///     and the helper must leave it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a wrong inode is left out', () => { });
/// ```
#[test]
fn a_file_with_another_inode_is_left_out() {
    // Makes a one-page file and reads its real metadata.
    let (folder, file) = fixture_file("helper-wrong-inode", 4096);
    let metadata = std::fs::metadata(&file).expect("read the fixture's metadata");
    // What:     `FileRangeToHold { ... }` names the file's device and one more than its inode, so the helper
    //           finds another file identity; `.to_string_lossy()` puts the path on the bytes of the request.
    // Why:      The helper compares device and inode with the request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const range = { device: metadata.dev, inode: metadata.ino + 1, offset: 0, length: 4096, path: Buffer.from(file) };
    // ```
    let range = FileRangeToHold {
        device: metadata.dev(),
        inode: metadata.ino() + 1,
        offset: 0,
        length: 4096,
        path: file.to_string_lossy().as_bytes().to_vec(),
    };
    // Starts the helper and asks it to hold the range.
    let mut helper = start_helper(None);
    let answers = ask(&mut helper, &[range]);
    // What:     `assert_eq!(answers.len(), 1)` checks one answer; the outcome must be `NotHeldFileChanged`,
    //           no byte held, and a reason written.
    // Why:      A wrong inode must hold nothing and say why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(answers.length, 1); assert.equal(answers[0].outcome, 'not-held-file-changed'); assert.equal(answers[0].heldBytes, 0); assert.ok(answers[0].reason.length > 0);
    // ```
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].outcome, HoldingOutcome::NotHeldFileChanged);
    assert_eq!(answers[0].held_bytes, 0);
    assert!(!answers[0].reason.is_empty());
    // What:     `drop(helper.stdin.take())` closes the helper's request pipe and keeps the whole record to wait
    //           on; `.take()` empties the slot.
    // Why:      The helper ends cleanly when its pipe closes.
    drop(helper.stdin.take());
    // `assert!(wait_for_end(helper).success())` requires the clean end.
    assert!(wait_for_end(helper).success());
    let _ = std::fs::remove_dir_all(&folder);
}

/// What:
///     A request for a path that does not exist is left out and says why.
/// Why:
///     A library removed while the server mapped it cannot be opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a missing file is left out', () => { });
/// ```
#[test]
fn a_missing_file_is_left_out() {
    // Makes a folder and names a file in it that was never written.
    let (folder, _existing) = fixture_file("helper-missing-file", 0);
    let missing = folder.join("not-there.bin");
    // What:     `if missing.exists() { panic!() }` checks the path is absent; `PathBuf::from(&missing)`
    //           keeps the path's type.
    // Why:      The test requires a path with no file at it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existsSync(missing)) throw new Error('the fixture path exists');
    // ```
    assert!(!missing.exists());
    // The request names arbitrary numbers with the missing path.
    let range = FileRangeToHold {
        device: 0,
        inode: 0,
        offset: 0,
        length: 4096,
        path: missing.to_string_lossy().as_bytes().to_vec(),
    };
    let mut helper = start_helper(None);
    let answers = ask(&mut helper, &[range]);
    // The answer is `NotHeldFileChanged`, holds nothing and has a reason.
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].outcome, HoldingOutcome::NotHeldFileChanged);
    assert_eq!(answers[0].held_bytes, 0);
    assert!(!answers[0].reason.is_empty());
    drop(helper.stdin.take());
    assert!(wait_for_end(helper).success());
    let _ = std::fs::remove_dir_all(&folder);
}

/// What:
///     A helper whose lock limit holds one page answers that it holds one page of a three-page range
///     and says the lock was refused or the limit allowed less.
/// Why:
///     Each helper holds up to its own process limit and answers with the bytes it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a refused lock holds less', () => { });
/// ```
#[test]
fn a_lock_beyond_the_limit_holds_less() {
    // What:     `let page = page_size() as usize;` is one page's byte length; `page * 3` is a three-page file.
    // Why:      The helper's limit is one page, so two pages of the request cannot be locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = pageSizeBytes(); const bytes = page * 3;
    // ```
    let page = page_size() as usize;
    let bytes = page * 3;
    let (folder, file) = fixture_file("helper-refused-lock", bytes);
    let metadata = std::fs::metadata(&file).expect("read the fixture's metadata");
    // A request for the whole three-page file with its right device and inode.
    let range = FileRangeToHold {
        device: metadata.dev(),
        inode: metadata.ino(),
        offset: 0,
        length: bytes as u64,
        path: file.to_string_lossy().as_bytes().to_vec(),
    };
    // What:     `start_helper(Some(page as u64))` gives the helper a lock limit of one page before it execs.
    // Why:      The helper's own limit decides how much it can lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const helper = startHelper(page);
    // ```
    let mut helper = start_helper(Some(page as u64));
    let answers = ask(&mut helper, &[range]);
    // The answer holds one page and says fewer than asked were held.
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].outcome, HoldingOutcome::HeldLessLockRefused);
    assert_eq!(answers[0].held_bytes, page as u64);
    assert!(!answers[0].reason.is_empty());
    drop(helper.stdin.take());
    assert!(wait_for_end(helper).success());
    let _ = std::fs::remove_dir_all(&folder);
}

/// What:
///     A helper whose request pipe is closed ends with success and leaves nothing running.
/// Why:
///     The server ends its helpers by closing the writing end of their pipe,
///     also when it is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a closed pipe ends the helper', () => { });
/// ```
#[test]
fn a_closed_pipe_ends_the_helper() {
    // Starts the helper and immediately closes its request pipe.
    let mut helper = start_helper(None);
    drop(helper.stdin.take());
    // What:     `wait_for_end(helper)` waits with a limit and answers the status; `.success()` requires zero.
    // Why:      The server ending must end its helper cleanly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(waitForEnd(helper).success);
    // ```
    assert!(wait_for_end(helper).success());
}
