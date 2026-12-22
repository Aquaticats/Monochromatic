//! What:
//!  Reads the process table for processes whose arguments name one disposable fixture directory.
//! Why:
//!  A deadline stop must reach the stand-in and the child process it started,
//!  and a test failure must leave neither running.
//!  Only `/proc/<pid>/cmdline` is read;
//!  no process environment is read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const holding = await processesNaming({ text: fixtureDirectory });
//! ```

use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;
use std::time::Instant;

/// Linux errno 3,
/// `ESRCH`,
/// for a process that ended between the listing and the command line read.
const ESRCH_RAW_OS_ERROR: i32 = 3;

/// Milliseconds between two process table looks,
/// short enough to catch a child soon after it starts.
const PROCESS_LOOK_PAUSE_MILLISECONDS: u64 = 10;

/// The test's own cleanup bound,
/// twice the stop grace the bounded runner owes a stopped command.
pub const CLEANUP_PATIENCE: Duration = STOP_GRACE.saturating_mul(2);

/// Pauses between two process table looks.
fn pause_between_looks() {
    // What: `thread::sleep` waits one short pause.
    // Why:  A busy loop would spend the host's CPU while a child starts or ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // await pause({ milliseconds: processLookPauseMilliseconds });
    // ```
    thread::sleep(Duration::from_millis(PROCESS_LOOK_PAUSE_MILLISECONDS));
}

/// Whether a failed command line read belongs to a process that ended or cannot be read.
fn is_missing_process_error(error: &std::io::Error) -> bool {
    // What: `matches!` accepts the two error kinds a vanished process gives.
    // Why:  A process may end between the `/proc` listing and its command line read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // error.code === 'ENOENT' || error.code === 'ESRCH' || error.code === 'EACCES' || error.code === 'EPERM'
    // ```
    if matches!(
        error.kind(),
        ErrorKind::NotFound | ErrorKind::PermissionDenied
    ) {
        return true;
    }
    // What: compares the raw Linux error against ESRCH.
    // Why:  A process that disappeared can report ESRCH rather than ENOENT.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // error.code === 'ESRCH'
    // ```
    return error.raw_os_error() == Some(ESRCH_RAW_OS_ERROR);
}

/// Returns the process numbers whose command line holds the given fixture directory text.
pub fn process_numbers_naming(text: &str) -> Vec<i32> {
    // What: `holding` collects every matching process number.
    // Why:  The caller waits for one child to appear and then waits for all to disappear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const holding: number[] = [];
    // ```
    let mut holding: Vec<i32> = Vec::new();
    // What: `entries` is the kernel's `/proc` listing.
    // Why:  Every process directory carries its process number as its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const entries = await readdir('/proc');
    // ```
    let entries = fs::read_dir("/proc").expect("process table is readable");
    for listing_entry in entries {
        // What: `read_entry` is one directory entry or the error of a vanished read.
        // Why:  A failed listing entry is a vanished process, which this look steps over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // for (const entry of entries) { ... }
        // ```
        let read_entry = match listing_entry {
            Ok(entry) => entry,
            Err(error) if is_missing_process_error(&error) => continue,
            Err(error) => panic!("process table entry could not be read: {error}"),
        };
        // What: `name` is the entry's file name.
        // Why:  Only numeric names are process directories.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const name = entry.fileName().toString();
        // ```
        let name: String = read_entry.file_name().to_string_lossy().into_owned();
        // What: parses the process number or skips a non-process entry.
        // Why:  `/proc` also holds files such as `cpuinfo`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const pid = Number(name); if (!Number.isInteger(pid)) continue;
        // ```
        let pid: i32 = match name.parse::<i32>() {
            Ok(value) => value,
            Err(_error) => continue,
        };
        // What: `cmdline_path` names this process's own argument bytes.
        // Why:  The rule bans reading another process's environment, not its arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const commandLine = await readFile(`/proc/${entry}/cmdline`, 'utf8');
        // ```
        let cmdline_path: PathBuf = PathBuf::from(format!("/proc/{pid}/cmdline"));
        // What: `bytes` is the null-separated argument array.
        // Why:  The stand-in's child carries the fixture directory in its arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const commandLine = await readFile(`/proc/${entry}/cmdline`, 'utf8');
        // ```
        let bytes: Vec<u8> = match fs::read(cmdline_path.as_path()) {
            Ok(value) => value,
            Err(error) if is_missing_process_error(&error) => continue,
            Err(error) => panic!("process command line could not be read: {error}"),
        };
        // What: `command_line` renders the argument bytes as text.
        // Why:  The fixture directory is UTF-8 text in the child's argument.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const commandLine = bytes.toString('utf8');
        // ```
        let command_line: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
        if command_line.contains(text) {
            // What: records this matching process number.
            // Why:  The caller waits for these numbers to disappear.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // holding.push(Number(entry));
            // ```
            holding.push(pid);
        }
    }
    return holding;
}

/// Waits until one process names the fixture directory,
/// or returns false at the bound.
pub fn wait_for_process_naming(
    text: &str,
    bound: Duration,
) -> bool {
    // What: `started` measures this wait's own elapsed time.
    // Why:  The wait always ends at its stated bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const deadline = performance.now() + bound;
    // ```
    let started: Instant = Instant::now();
    loop {
        // What: checks the process table for the stand-in's child.
        // Why:  Seeing the child proves the held case actually spawned one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // if (processesNaming({ text }).length > 0) return true;
        // ```
        if !process_numbers_naming(text).is_empty() {
            return true;
        }
        // What: returns false once the bound has passed.
        // Why:  The caller must not wait forever for a child that never started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // if (performance.now() >= deadline) return false;
        // ```
        if started.elapsed() >= bound {
            return false;
        }
        // What: pauses briefly before the next look.
        // Why:  One look each pause is the wait itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // await pause({ milliseconds: processLookPauseMilliseconds });
        // ```
        pause_between_looks();
    }
}

/// Sends SIGKILL to every process whose arguments name the fixture directory.
pub fn end_processes_naming(text: &str) {
    // What: `holding` snapshots the matching processes.
    // Why:  Each number is sent a signal now, and a vanished process is skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const holding = await processesNaming({ text });
    // ```
    let holding: Vec<i32> = process_numbers_naming(text);
    for pid in holding {
        // What: converts the process number to rustix's process id type.
        // Why:  `kill_process` needs a validated positive process id.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // process.kill(number, 'SIGKILL');
        // ```
        let raw: Option<Pid> = Pid::from_raw(pid);
        if let Some(process) = raw {
            // What: delivers SIGKILL and ignores a process that already ended.
            // Why:  Cleanup on a failing path must not panic again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // try { process.kill(number, 'SIGKILL'); } catch {}
            // ```
            let _ignored: Result<(), rustix::io::Errno> = kill_process(process, Signal::KILL);
        }
    }
}

/// Waits until no process names the fixture directory,
/// killing survivors at the bound and failing.
pub fn assert_no_process_naming(
    text: &str,
    bound: Duration,
) {
    // What: `started` measures this wait against its own bound.
    // Why:  The wait is the control's, not a promise of the code under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const deadline = performance.now() + bound;
    // ```
    let started: Instant = Instant::now();
    loop {
        // What: `holding` is the current list of processes naming the fixture.
        // Why:  The control passes only once that list is empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const holding = await processesNaming({ text });
        // ```
        let holding: Vec<i32> = process_numbers_naming(text);
        if holding.is_empty() {
            return;
        }
        if started.elapsed() >= bound {
            // What: ends the survivors so a failing assertion leaves nothing running.
            // Why:  Every process found here names this fixture's own directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // await endsProcessesNaming({ text });
            // ```
            end_processes_naming(text);
            // What: fails with the surviving process numbers and the wait's bound.
            // Why:  A process the stand-in started outlived the resolver call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // throw new NativeVerificationError(`processes ${holding.join(', ')} still talked about ${text} ...`);
            // ```
            panic!(
                "processes {holding:?} still named {text} after {} ms, so a process the stand-in started outlived the deadline stop or the resolver call",
                bound.as_millis()
            );
        }
        // What: pauses briefly before looking again.
        // Why:  A killed child disappears from `/proc` after the kernel reaps it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // await pause({ milliseconds: processLookPauseMilliseconds });
        // ```
        pause_between_looks();
    }
}
