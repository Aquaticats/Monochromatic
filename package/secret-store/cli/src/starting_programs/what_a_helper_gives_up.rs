//! What:
//! The things a helper process gives up before it works on alone.
//! Why:
//! It needs nothing from the program that started it,
//! and it must not be able to gain rights later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Nothing alike: a process cannot clear its own environment or close all files.
//! ```

/// What:
/// Files and folders.
/// Why:
/// The helpers give up their working folder and their standard streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync } from 'node:fs';
/// import { chdir } from 'node:process';
/// ```
use std::fs::{
    self,
    OpenOptions,
};

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Every step here can be refused by Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// The number of an open file.
/// Why:
/// Linux names open files by their numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::os::fd::{
    AsRawFd,
    RawFd,
};

/// What:
/// Calls to the system about signals and privileges.
/// Why:
/// Clearing the environment and setting `no_new_privs` have no standard library call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike in Node.js.
/// ```
use rustix::process::{
    Pid,
    Signal,
    getppid,
    set_parent_process_death_signal,
};

/// What:
/// The switch that stops a process from gaining new rights.
/// Why:
/// The helper needs no right that it does not already have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike in Node.js.
/// ```
use rustix::thread::set_no_new_privs;

/// What:
/// Reads this process's soft and hard open file limits.
/// Why:
/// The helper raises its soft limit to the hard one and the door bounds its connections from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFileLimit(): { soft: bigint; hard: bigint };
/// ```
fn open_file_limit() -> io::Result<libc::rlimit> {
    // What:
    // The limit that Linux writes for this process.
    // Why:
    // Both numbers come from one call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = { soft: 0n, hard: 0n };
    // ```
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is writable and lives until the call returns.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    return Ok(limit);
}

/// What:
/// Reads this process's soft open file limit.
/// Why:
/// The door sets its connection bound from the limit the helper has now.
///
pub fn soft_open_file_limit() -> io::Result<u64> {
    let limit = open_file_limit()?;
    return Ok(limit.rlim_cur);
}

/// What:
/// Raises this process's soft open file limit to its hard limit.
/// Why:
/// A package manager opens more connections than a small soft limit fits,
/// and the hard limit is the most this process may use.
///
pub fn raise_the_soft_open_file_limit_to_the_hard_one() -> io::Result<()> {
    let limit = open_file_limit()?;
    if limit.rlim_cur >= limit.rlim_max {
        return Ok(());
    }
    // What:
    // The limit with its soft number raised to the hard one.
    // Why:
    // `setrlimit` changes both numbers from one structure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = { soft: limit.hard, hard: limit.hard };
    // ```
    let wanted = libc::rlimit {
        rlim_cur: limit.rlim_max,
        rlim_max: limit.rlim_max,
    };
    // SAFETY: `wanted` lives until the call returns, and only this process's limit changes.
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const wanted) } != 0 {
        return Err(io::Error::last_os_error());
    }
    return Ok(());
}

/// What:
/// Gives up what a helper does not need:
/// environment variables,
/// inherited open files,
/// the working folder and the terminal.
/// `kept` names the open files that the helper still needs.
/// Why:
/// Nothing of the program that started it should stay open or leak into what it does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveUpWhatAHelperDoesNotNeed(kept: number[]): void;
/// ```
pub fn give_up_what_a_helper_does_not_need(kept: &[RawFd]) -> io::Result<()> {
    // What:
    // Removes every environment variable.
    // Why:
    // The helper takes no settings from its parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.env = {};
    // ```
    //
    // SAFETY: this runs in a fresh process that is not sharing its environment with another thread.
    if unsafe { libc::clearenv() } != 0 {
        return Err(io::Error::last_os_error());
    }
    // What:
    // Moves the working folder to the root.
    // Why:
    // A path beside the caller must not mean anything to the helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.chdir('/');
    // ```
    std::env::set_current_dir("/")?;
    // What:
    // An open `/dev/null`.
    // Why:
    // The three standard streams point there after the helper leaves its parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const devNull = openSync('/dev/null', 'r+');
    // ```
    let dev_null = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/null")?;
    // What:
    // The number of that file.
    // Why:
    // `dup2` copies it onto the three standard streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nullNumber = devNull.fd;
    // ```
    let null_number: RawFd = dev_null.as_raw_fd();
    // What:
    // Points standard input, output and error at `/dev/null`.
    // Why:
    // Podman waits for the end of what it could read from those streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let target of [0, 1, 2]) dup2(nullNumber, target);
    // ```
    for target in 0..3 {
        // SAFETY: `dev_null` is open, and `target` is a standard stream number.
        if unsafe { libc::dup2(null_number, target) } == -1 {
            return Err(io::Error::last_os_error());
        }
    }
    // What:
    // Closes the original handle unless it is one of the standard streams.
    // Why:
    // No extra file stays open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (nullNumber > 2) closeSync(nullNumber);
    // ```
    if null_number > 2 {
        drop(dev_null);
    }
    // What:
    // The numbers of open files that are not kept.
    // Why:
    // Linux has no standard call that closes all of them except a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unwanted = readdirSync('/proc/self/fd').map(Number).filter(n => n > 2 && !kept.includes(n));
    // ```
    let unwanted: Vec<RawFd> = {
        // What:
        // The folder where Linux lists the open files of this process.
        // Why:
        // Each entry is named by its number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = readdirSync('/proc/self/fd');
        // ```
        let entries = fs::read_dir("/proc/self/fd")?;
        // What:
        // The numbers to close.
        // Why:
        // The list is collected before anything is closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const numbers: number[] = [];
        // ```
        let mut numbers: Vec<RawFd> = Vec::new();
        for item in entries {
            // What:
            // One entry of the list.
            // Why:
            // Its name is a file number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entry = entries.next();
            // ```
            let entry = item?;
            // What:
            // The file number as text.
            // Why:
            // `/proc/self/fd` names each file by its number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = entry.name;
            // ```
            let text: String = entry.file_name().to_string_lossy().into_owned();
            // What:
            // The number parsed from the name.
            // Why:
            // Numbers above two are the inherited files.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const number = Number(text);
            // ```
            let Ok(number) = text.parse::<RawFd>() else {
                continue;
            };
            if number > 2 && !kept.contains(&number) {
                numbers.push(number);
            }
        }
        numbers
    };
    // What:
    // Closes every file that the helper does not need.
    // Why:
    // Podman waits for the files it gave to the hook, too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const number of unwanted) close(number);
    // ```
    for number in unwanted {
        // SAFETY: the number came from this process's own list of open files.
        if unsafe { libc::close(number) } == -1 {
            let problem = io::Error::last_os_error();
            if problem.raw_os_error() != Some(libc::EBADF) {
                return Err(problem);
            }
        }
    }
    // What:
    // Sets `no_new_privs` on this process.
    // Why:
    // It then cannot gain rights through a set-user-id program or a capability.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prctl(PR_SET_NO_NEW_PRIVS, 1);
    // ```
    set_no_new_privs(true)?;
    return Ok(());
}

/// What:
/// Detaches the helper from the terminal that started it.
/// Why:
/// The terminal and the hook process must not wait for the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: `detached: true` in `spawn`.
/// ```
pub fn leave_the_terminal_behind() -> io::Result<()> {
    // What:
    // Makes this process the leader of a new session with no terminal.
    // Why:
    // A signal meant for the terminal does not reach the helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setsid();
    // ```
    //
    // SAFETY: the process was just forked and is not a process group leader.
    if unsafe { libc::setsid() } == -1 {
        return Err(io::Error::last_os_error());
    }
    return Ok(());
}

/// What:
/// Makes a process end when its parent ends.
/// Why:
/// The process inside the container must leave no process behind if the outside helper dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: `child.unref()` does the opposite.
/// ```
pub fn end_with_the_parent() -> io::Result<()> {
    // What:
    // The parent as it was when this process looked.
    // Why:
    // If it ended already, the death signal will not come.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = process.ppid;
    // ```
    let parent: Option<Pid> = getppid();
    // What:
    // Asks Linux to send `SIGKILL` when the parent ends.
    // Why:
    // Nothing can be left waiting after its partner is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prctl(PR_SET_PDEATHSIG, SIGKILL);
    // ```
    set_parent_process_death_signal(Some(Signal::KILL))?;
    // What:
    // Checks whether the parent ended before the signal was set.
    // Why:
    // That race would otherwise leave this process running alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.ppid !== parent) throw new Error('the parent ended');
    // ```
    if getppid() != parent {
        return Err(io::Error::other(
            "the parent ended before it could be watched",
        ));
    }
    return Ok(());
}
