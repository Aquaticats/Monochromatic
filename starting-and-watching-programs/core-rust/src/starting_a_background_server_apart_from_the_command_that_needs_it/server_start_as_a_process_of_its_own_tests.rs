//! Controls of the detached start:
//! the process leaves the command's session and terminal,
//! its output goes to the file it was given,
//! and the middle process reports its number.

use super::*;
/// What:
///  `fixture` makes one empty folder of this control's own,
///  removed with this thread's fixtures however the control ends.
/// Why:
///  Every control here writes a log in a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './disposable_test_folders.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
/// What:
///  `wait_until` asks a question again and again until it answers yes or the run's own patience is spent.
/// Why:
///  A process the start made does what it does in its own time,
///  so a control waits for the fact and never sleeps for a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitUntil } from './the_bounds_a_controls_wait_gives_up_under.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;

/// A folder of this control's own under the test fixtures.
fn folder(name: &str) -> PathBuf {
    return fixture(&format!("detached-{name}"));
}

/// What:
///  The four fields of `/proc/<pid>/stat` this control reads:
///  the process group the process is in (field 5),
///  the session it is in (field 6),
///  the number of the process that forked it (field 4),
///  and the clock ticks after boot at which it started (field 22).
/// Why:
///  A red of this control printed one session number against another and said nothing about either process,
///  so a reader could not tell a server that had not made its session yet from a number the kernel had given out again;
///  the four are read together,
///  from the one file,
///  so a red's sentence describes one look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheProcessAsTheKernelGivesIt = { group: number; session: number; parent: number; startedAfterBoot: number }
/// ```
#[derive(Clone, Copy)]
struct TheProcessAsTheKernelGivesIt {
    /// Field 5:
    /// the process group the process is in.
    group: u32,
    /// Field 6:
    /// the session the process is in.
    session: u32,
    /// Field 4:
    /// the number of the process that forked it.
    parent: u32,
    /// Field 22:
    /// the clock ticks after boot at which it started.
    started_after_boot: u64,
}

/// What:
///  `the_process_as_the_kernel_gives_it(pid)` reads those four fields of `/proc/<pid>/stat`,
///  or nothing when the kernel shows no process of that number.
/// Why:
///  The command name sits in parentheses and may hold spaces and parentheses of its own,
///  so the fields are read after the last closing parenthesis,
///  as `process_tree.rs` reads the same file;
///  a process that has ended is a fact a red has to state,
///  so its absence is nothing and never a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProcessAsTheKernelGivesIt(pid: number): TheProcessAsTheKernelGivesIt | undefined
/// ```
fn the_process_as_the_kernel_gives_it(pid: i32) -> Option<TheProcessAsTheKernelGivesIt> {
    let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after: &str = stat.get(stat.rfind(')')? + 2..)?;
    let fields: Vec<&str> = after.split(' ').collect();
    // After the name: index 1 is the parent (field 4), 2 the group (5), 3 the session (6), 19 the start (22).
    let parent: u32 = fields.get(1)?.parse().ok()?;
    let group: u32 = fields.get(2)?.parse().ok()?;
    let session: u32 = fields.get(3)?.parse().ok()?;
    let started_after_boot: u64 = fields.get(19)?.parse().ok()?;
    return Some(TheProcessAsTheKernelGivesIt {
        group,
        session,
        parent,
        started_after_boot,
    });
}

/// What:
///  The same four fields of this test process.
/// Why:
///  A red's sentence names the session the server would be in if it had made none of its own,
///  which is this process's session,
///  and a reader has no other way to tell the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thisTestProcess = () => theProcessAsTheKernelGivesIt(process.pid)!
/// ```
fn this_test_process() -> TheProcessAsTheKernelGivesIt {
    let number: i32 = i32::try_from(std::process::id()).expect("a process number");
    return the_process_as_the_kernel_gives_it(number).expect("this test process is in /proc");
}

/// What:
///  The facts a reader of a red needs in one sentence:
///  the number this control asked about and where it took that number from,
///  the session,
///  process group,
///  parent and start time the kernel gives that process,
///  and the session and start time the kernel gives this test process.
/// Why:
///  The red of 2026-12-08 printed `left: Some(1026184)` against `right: Some(1195650)` and nothing else,
///  so a reader could not tell a server still in the command's session from a number given out again;
///  every fact here is the kernel's own record of this control's own two processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe(pid) // 'the server is process 1195650, the number the middle process wrote to the pipe of the start: ...'
/// ```
fn what_the_kernel_says_about(pid: i32) -> String {
    let mine: TheProcessAsTheKernelGivesIt = this_test_process();
    let about_it: String = match the_process_as_the_kernel_gives_it(pid) {
        Some(its) => format!(
            "the kernel gives it session {}, process group {}, parent {} and the start {} clock ticks after boot",
            its.session, its.group, its.parent, its.started_after_boot
        ),
        // The absence is a fact a red must state: the number named a process the kernel no longer shows.
        None => String::from("the kernel shows no process of that number now"),
    };
    return format!(
        "the server is process {pid}, the number the middle process wrote to the pipe of the start, and {about_it}; this \
         test process is {} and the kernel gives it session {} from {} clock ticks after boot",
        std::process::id(),
        mine.session,
        mine.started_after_boot
    );
}

/// What:
///  The server's fields once it has made a session of its own,
///  or the fields it has when the run's own patience is spent.
/// Why:
///  The start answers once the middle process is gone,
///  and the session is made after that,
///  by the server itself:
///  `setsid()` stands in `become_the_server`,
///  so a read taken the instant `start_as_a_process_of_its_own` answers can still see the session the server inherited from this control.
///  The wait is the run's own bounded one,
///  and the fields are read once more after it,
///  so a failed assertion prints what the wait ended on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitUntil(() => theProcessAsTheKernelGivesIt(pid)?.session === pid); return theProcessAsTheKernelGivesIt(pid)
/// ```
fn the_server_once_it_has_a_session_of_its_own(pid: i32) -> Option<TheProcessAsTheKernelGivesIt> {
    let number: u32 = u32::try_from(pid).expect("a process number");
    // The wait's own answer is not read: the fields below are the claim, and they print what the wait ended on.
    let _waited: bool = wait_until(&|| {
        return the_process_as_the_kernel_gives_it(pid)
            .is_some_and(|its| return its.session == number);
    });
    return the_process_as_the_kernel_gives_it(pid);
}

/// What:
///  The started process is in a session and a process group of its own,
///  and its output is in the file it was given.
/// Why:
///  A command's terminal,
///  its shell and the signal that ends them must not end the server;
///  the program is the one the control names and its own sleep keeps it there while the control reads.
#[test]
fn the_started_process_leaves_the_commands_session_and_writes_to_its_file() {
    let root: PathBuf = folder("detach");
    let log: PathBuf = root.join("out.log");
    let started: Option<i32> = start_as_a_process_of_its_own(&BackgroundServer {
        program: PathBuf::from("/usr/bin/env"),
        arguments: vec![
            OsStr::new("sh").to_os_string(),
            OsStr::new("-c").to_os_string(),
            OsStr::new("echo from-the-server; sleep 1").to_os_string(),
        ],
        log: log.clone(),
        manager: None,
    })
    .expect("the start happens");
    let pid: i32 = started.expect("the middle process names the server");
    let server: Option<TheProcessAsTheKernelGivesIt> =
        the_server_once_it_has_a_session_of_its_own(pid);
    // The one sentence every assertion below prints, so a red names both processes and where the number came from.
    let sentence: String = what_the_kernel_says_about(pid);
    let number: u32 = u32::try_from(pid).expect("a process number");
    assert_eq!(
        server.map(|its| return its.session),
        Some(number),
        "the server leads its own session: {sentence}"
    );
    assert_eq!(
        server.map(|its| return its.group),
        Some(number),
        "and its own process group: {sentence}"
    );
    assert_ne!(
        server.map(|its| return its.session),
        Some(this_test_process().session),
        "the session of the control that started it is not the server's: {sentence}"
    );
    // What: the server writes its words to its log in its own time, and the file is read once they are there.
    // Why:  the middle process reports the number before the server execs, so the words are not there at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // waitUntil(() => (readFileSync(log, 'utf8') ?? '').includes('from-the-server'));
    // ```
    let _written: bool = wait_until(&|| {
        return std::fs::read_to_string(log.as_path())
            .is_ok_and(|text| return text.contains("from-the-server"));
    });
    let written: String = std::fs::read_to_string(log.as_path()).unwrap_or_default();
    assert!(
        written.contains("from-the-server"),
        "the server's output from-the-server did not arrive in its file: {written}"
    );
}

/// What:
///  A program that is not there costs a start that ends,
///  never a hang,
///  and leaves the file it was given.
/// Why:
///   The one failure left is a server that does not come up,
///  and its record is that file.
#[test]
fn a_program_that_is_not_there_ends_the_start_and_leaves_its_file() {
    let root: PathBuf = folder("missing");
    let log: PathBuf = root.join("out.log");
    let started: Option<i32> = start_as_a_process_of_its_own(&BackgroundServer {
        program: root.join("no-such-program"),
        arguments: Vec::new(),
        log: log.clone(),
        manager: None,
    })
    .expect("the start happens");
    assert!(
        started.is_some(),
        "the middle process names the child it started"
    );
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(log.exists(), "the file the output was to go to is there");
}

/// What:
///  A log that is not a plain file is refused,
///  and nothing is started into it.
/// Why:
///  A named pipe at the log's name held every commit of the Git wrapper for ever:
///  the append waited for a reader that never came,
///  so the type is read before anything is opened or started.
///  The control plants a socket file and not a pipe,
///  because a start that lost the check fails at once on a socket and would hang on a pipe.
#[test]
fn a_log_that_is_not_a_plain_file_is_refused() {
    let root: PathBuf = folder("log-socket");
    let log: PathBuf = root.join("out.log");
    // What: `mknod` with `S_IFSOCK` makes a file of the socket type at a path, which the standard library has no call
    //       for, and `CString` is the closing-zero text the call reads.
    // Why:  binding a socket would do the same only for a path short enough for a socket address, which a fixture's path
    //       is not on every machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mknodSync(log, constants.S_IFSOCK | 0o600); // Node has no such call
    // ```
    let path: CString =
        CString::new(log.as_os_str().as_bytes()).expect("a path without a zero byte");
    // SAFETY: `path` is a closing-zero text that lives through the call, and the call reads nothing else of this process.
    let made: libc::c_int = unsafe { libc::mknod(path.as_ptr(), libc::S_IFSOCK | 0o600, 0) };
    assert_eq!(
        made,
        0,
        "a socket file where the log goes: {}",
        std::io::Error::last_os_error()
    );
    let refused: std::io::Error = start_as_a_process_of_its_own(&BackgroundServer {
        program: PathBuf::from("/bin/true"),
        arguments: Vec::new(),
        log: log.clone(),
        manager: None,
    })
    .expect_err("a socket file is no log");
    assert!(
        refused.to_string().contains("is not a regular file"),
        "{refused}"
    );
}
