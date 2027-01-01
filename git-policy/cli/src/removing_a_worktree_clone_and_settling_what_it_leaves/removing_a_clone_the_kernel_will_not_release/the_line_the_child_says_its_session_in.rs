//! What:
//!  The one line the detached child writes to the parent that forked it,
//!  in both the shapes it takes:
//!  the session and group it leads and the directory it changed to,
//!  or the call that stopped it before it made the act,
//!  with the bound the parent reads it under and the handle the parent keeps.
//! Why:
//!  A process number is the same before and after a change of session,
//!  so the parent's handle is the `fork`'s answer,
//!  and the session's number and the group's number are what the parent could not know without being told.
//!  The child says that one line and the parent reads it before it returns,
//!  so the parent can tell a child that started a session from one a call stopped,
//!  and a child that wrote neither ends the parent's read at its end of file.
//!  Both shapes are words this module's callers and its controls read back,
//!  so each is written once,
//!  and the pipe and the byte-level writes are `the_detached_child.rs`'s own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = `session ${pid} group ${group} cwd ${escaped}`;   // or `failed ${step} ${errno}`
//! const read = readTheSessionLine(number, line);                  // throws ChildRefusal
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_childs_report::ChildRefusal;
use std::os::fd::RawFd;
use std::path::PathBuf;

/// The word the child's one line to its parent begins with when it started a session.
/// Why:
///  The parent must read the session the child started and no other news,
///  so the line is one word and four fields and a line that begins otherwise is refused.
pub(crate) const THE_SESSION_LINE: &str = "session";

/// The word the child's one line begins with when a call stopped it before it had a request to answer.
/// Why:
///  The command that forked is still there at that instant and its own answer reaches a person,
///  so the failure is said back through the same pipe rather than filed as a receipt for a request
///  that never began.
pub(crate) const THE_FAILED_LINE: &str = "failed";

/// What:
///  The step a refusal names when the child's own line said that a call stopped it before it acted.
/// Why:
///  `detach` tells this one answer,
///  after which no act follows,
///  from every other refusal it gives once a child exists,
///  after which the act may be running,
///  and it tells them by this name,
///  so no second copy of the words can drift from the one the line is read into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CHILD_STOPPED_STEP = 'the child before it acted';
/// ```
pub(crate) const THE_CHILD_STOPPED_STEP: &str = "the child before it acted";

/// The most bytes the child's one line takes.
/// Why:
///  The parent reads it off a pipe before it returns,
///  and a line without a bound would let a child a test's own closure inherited read the parent into memory.
pub(crate) const MAXIMUM_SESSION_LINE_BYTES: usize = 4096;

/// What:
///  The handle the parent keeps of the child that took the act:
///  its process number,
///  the session and the group it leads,
///  and the directory it changed to.
/// Why:
///  A person reads where the act went on,
///  and a control ends the child through the number the fork answered,
///  which is the one number that names it before and after it changed its session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheDetachedChild = { number; session; group; directory };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TheDetachedChild {
    /// The child's process number,
    /// which is also the number of the session and of the group it leads.
    pub(crate) number: i32,
    /// The session the child started.
    pub(crate) session: i32,
    /// The process group the child leads.
    pub(crate) group: i32,
    /// The directory the child changed to before it acted.
    pub(crate) directory: PathBuf,
}

/// What:
///  Tell the parent which session and group this child leads,
///  and the directory it changed to.
/// Why:
///  A process number is the same before and after a change of session,
///  so the parent's handle is the fork's answer,
///  and the session's number and the group's number are what the parent could not know without being told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(report, `session ${getpid()} group ${getpgrp()} cwd ${escape(cwd())}\n`);
/// ```
pub(crate) fn writes_the_session_it_started(report: RawFd) {
    // SAFETY: `getpid` and `getpgrp` take no argument and read one number each.
    let number: i32 = unsafe { libc::getpid() };
    // SAFETY: `getpgrp` reads this process's group, which `setsid` has already made its own number.
    let group: i32 = unsafe { libc::getpgrp() };
    let mut here: [u8; MAXIMUM_SESSION_LINE_BYTES] = [0; MAXIMUM_SESSION_LINE_BYTES];
    // SAFETY: the buffer is this call's own and its length is the length the call may write into it.
    let filled: *mut libc::c_char =
        unsafe { libc::getcwd(here.as_mut_ptr().cast::<libc::c_char>(), here.len()) };
    if filled.is_null() {
        says_what_stopped_it(
            report,
            "getcwd",
            std::io::Error::last_os_error().raw_os_error(),
        );
        end_now(1);
    }
    // SAFETY: a non-null answer is this call's own buffer, which the kernel ended with a NUL byte.
    let owned: &std::ffi::CStr = unsafe { std::ffi::CStr::from_ptr(filled) };
    let directory: &str = match owned.to_str() {
        Ok(directory) => directory,
        Err(_error) => {
            says_what_stopped_it(report, "getcwd", Some(libc::EINVAL));
            end_now(1);
        }
    };
    let line: String = format!(
        "{THE_SESSION_LINE} {number} group {group} cwd {}\n",
        escaped(directory)
    );
    write_all(report, line.as_bytes());
}

/// What:
///  Say through the pipe which call stopped the child and the errno it answered,
///  which ends the parent's read and its own answer.
/// Why:
///  At this instant the command that forked is still running and its sentence reaches a person on the terminal,
///  so a receipt for a request that never began would be the wrong place and the parent is the right one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(report, `failed ${step} ${errno}\n`);
/// ```
pub(crate) fn says_what_stopped_it(
    report: RawFd,
    step: &str,
    errno: Option<i32>,
) {
    let number: String = match errno {
        Some(answered) => answered.to_string(),
        None => String::from("none"),
    };
    let line: String = format!("{THE_FAILED_LINE} {step} {number}\n");
    write_all(report, line.as_bytes());
}

/// What:
///  One path with the two characters a reader could split the line on escaped.
/// Why:
///  The line is read back field by field,
///  and a directory whose name holds a line feed would otherwise put a field on a second line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escaped(text: string): string { return text.replaceAll('\\', '\\\\').replaceAll('\n', '\\n'); }
/// ```
pub(crate) fn escaped(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '\\' {
            out.push_str("\\\\");
        } else if character == '\n' {
            out.push_str("\\n");
        } else {
            out.push(character);
        }
    }
    return out;
}

/// What:
///  Read the one line the child writes before it acts,
///  bounded,
///  and answer the bytes it wrote.
/// Why:
///  The parent waits for this line and for nothing else,
///  so a child that wrote none answers an empty text and a child that wrote more than the bound
///  is cut off rather than read into memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOneLine(fd: number): Uint8Array;   // up to the newline, or to the bound
/// ```
pub(crate) fn read_one_line(read_end: RawFd) -> Vec<u8> {
    let mut read: Vec<u8> = Vec::new();
    let mut one: [u8; 1] = [0; 1];
    loop {
        if read.len() >= MAXIMUM_SESSION_LINE_BYTES {
            break;
        }
        // SAFETY: the buffer is this call's own one byte and the descriptor is the parent's read end.
        let taken: libc::ssize_t =
            unsafe { libc::read(read_end, one.as_mut_ptr().cast::<libc::c_void>(), one.len()) };
        if taken <= 0 {
            break;
        }
        if one[0] == b'\n' {
            break;
        }
        read.push(one[0]);
    }
    return read;
}

/// What:
///  Read the session and group the child leads out of the line it wrote,
///  and answer the handle the parent keeps.
/// Why:
///  The parent's own handle is the fork's answer,
///  and the session and the group are the child's news:
///  a line this build did not write is refused rather than read as a session,
///  because a parent that guessed would print a session nobody started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheSessionLine(number: number, line: string): TheDetachedChild;   // throws ChildRefusal
/// ```
pub(crate) fn read_the_session_line(
    number: libc::pid_t,
    line: &str,
) -> Result<TheDetachedChild, ChildRefusal> {
    if let Some(rest) = line.strip_prefix(format!("{THE_FAILED_LINE} ").as_str()) {
        let mut fields = rest.split(' ');
        let step: &str = fields.next().unwrap_or("a call");
        let errno: Option<i32> = match fields.next() {
            Some(word) => match word.parse::<i32>() {
                Ok(value) => Some(value),
                Err(_) => None,
            },
            None => None,
        };
        return Err(ChildRefusal {
            calling: THE_CHILD_STOPPED_STEP,
            errno,
            said: format!("{step} stopped the child before it made the act"),
        });
    }
    let Some(rest) = line.strip_prefix(format!("{THE_SESSION_LINE} ").as_str()) else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: format!(
                "the child wrote no line beginning `{THE_SESSION_LINE} `, so nothing says which session it started"
            ),
        });
    };
    let Some((leader_field, after_group)) = rest.split_once(" group ") else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: String::from("the child's line names no group"),
        });
    };
    let Some((group_field, directory)) = after_group.split_once(" cwd ") else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: String::from("the child's line names no directory"),
        });
    };
    let Ok(session) = leader_field.parse::<i32>() else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: String::from("the session the child's line names is not a number"),
        });
    };
    let Ok(group) = group_field.parse::<i32>() else {
        return Err(ChildRefusal {
            calling: "read",
            errno: None,
            said: String::from("the group the child's line names is not a number"),
        });
    };
    return Ok(TheDetachedChild {
        number,
        session,
        group,
        directory: PathBuf::from(directory),
    });
}

/// What:
///  Close one descriptor this call owns.
/// Why:
///  Each end of the pipe is closed on the side that does not read or write it,
///  so the reader sees the writer's end of file and a descriptor is not left in a child that outlives its parent.
pub(crate) fn close(descriptor: RawFd) {
    // SAFETY: the descriptor is this call's own and is closed exactly once.
    let _closed: libc::c_int = unsafe { libc::close(descriptor) };
}

/// What:
///  Write every byte of the child's line,
///  and say nothing when the parent has gone.
/// Why:
///  A parent that died closes its read end,
///  and the child's own end is then the one thing it must not wait on.
pub(crate) fn write_all(
    descriptor: RawFd,
    mut bytes: &[u8],
) {
    while !bytes.is_empty() {
        // SAFETY: the bytes are this call's own and the descriptor is the child's write end.
        let written: libc::ssize_t = unsafe {
            libc::write(
                descriptor,
                bytes.as_ptr().cast::<libc::c_void>(),
                bytes.len(),
            )
        };
        if written <= 0 {
            return;
        }
        bytes = &bytes[usize::try_from(written).unwrap_or(0)..];
    }
}

/// What:
///  End this child at once,
///  never through the parent's frames.
/// Why:
///  A child that returned would run a second copy of the command,
///  and `_exit` makes no call the child may not make after a fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(status) // without running any cleanup of the parent's
/// ```
pub(crate) fn end_now(status: libc::c_int) -> ! {
    // SAFETY: `_exit` ends this process at once and takes no argument but its status.
    unsafe { libc::_exit(status) }
}
