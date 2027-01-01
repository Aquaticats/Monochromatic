//! The signal is raised for real,
//! in a child process:
//! a handler is per process,
//! and a process without one is ended,
//! which only a parent can watch.

/// Import the handler and the wait for it.
use super::{
    take_interrupts,
    wait_for_interrupt,
};
/// Import the closing the app answers the signal with.
use crate::files_on_a_leaving_volume::{
    close_files_under,
    target_of,
};
/// Import the standard library's open file.
/// What:
///     `File` is one open file.
/// Why:
///     The child holds one on the pretended card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from "node:fs/promises";
/// ```
use std::fs::File;
/// Import the way to read a file's number.
/// What:
///     `AsRawFd` gives a `File` the method that answers its number.
/// Why:
///     The list of open files is asked by number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fileHandle.fd`
/// ```
use std::os::fd::AsRawFd;
/// Import reading how a child process ended.
/// What:
///     `ExitStatusExt` adds `signal()`,
/// the signal a process was ended by.
/// Why:
///     A failure says whether the signal ended the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `signal` argument of a child process's `exit` event
/// ```
use std::os::unix::process::ExitStatusExt;
/// Import starting a program.
/// What:
///     `Command` builds and runs a child process.
/// Why:
///     The test runs itself again as the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from "node:child_process";
/// ```
use std::process::Command;
/// Import a whole number shared with a signal handler.
/// What:
///     `AtomicBool` is a flag read and written in one step,
/// and `Ordering` says how strictly.
/// Why:
///     The handler that was there before records that it still ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Atomics`
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// Set in the environment of the child,
/// so the test knows which of the two it is.
const CHILD: &str = "INTERRUPT_TEST_CHILD";

/// Seconds the child may take before the system ends it,
/// so a signal that is never told fails the test instead of leaving it waiting.
const CHILD_LIMIT_SEC: libc::c_uint = 30;

/// Set by [`earlier_handler`].
static EARLIER_HEARD: AtomicBool = AtomicBool::new(false);

/// A handler that was in place before ours.
extern "C" fn earlier_handler(_signal: libc::c_int) {
    EARLIER_HEARD.store(true, Ordering::SeqCst);
}

/// Runs the named test of this file again in a process of its own and asserts that it ran and ended well.
/// A test program that knows no test of that name runs none and ends well too,
/// so the count it prints is asked for as well.
fn passes_in_a_child(test_name: &str) {
    let program = std::env::current_exe().expect("the test's own program");
    let ended = Command::new(program)
        .args(["--exact", test_name, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .expect("the child starts");
    let printed = String::from_utf8_lossy(&ended.stdout);
    assert!(
        ended.status.success(),
        "the child ended with {}, by signal {:?}: {printed}{}",
        ended.status,
        ended.status.signal(),
        String::from_utf8_lossy(&ended.stderr)
    );
    assert!(
        printed.contains("1 passed"),
        "the child ran no test named {test_name}: {printed}"
    );
}

/// The order of the audit:
/// the signal comes while a file of the card is open and nothing announced it.
#[test]
fn an_interrupt_leaves_the_process_alive_and_its_files_on_the_card_closed() {
    if std::env::var_os(CHILD).is_none() {
        return passes_in_a_child(
            "interrupt_from_volume_service::tests::an_interrupt_leaves_the_process_alive_and_its_files_on_the_card_closed",
        );
    }
    // `env!` puts the crate's own folder in while compiling; its `target` is where this crate's tests keep files.
    let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-scratch")
        .join(format!("interrupt-test-card-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the card");
    std::fs::write(folder.join("track.opus"), b"sound").expect("a track");
    let open = File::open(folder.join("track.opus")).expect("the track opens");
    // The system lists resolved paths.
    let card = folder.canonicalize().expect("the card's real path");
    assert!(take_interrupts(), "the handler is in place");
    // SAFETY: `raise` takes one integer and sends the signal to this thread.
    unsafe { libc::raise(libc::SIGINT) };
    assert!(wait_for_interrupt(), "the signal is told");
    for thread in close_files_under(std::slice::from_ref(&card)).threads {
        thread.join().expect("the closing ends");
    }
    let now = target_of(open.as_raw_fd()).expect("the number still names something");
    assert!(
        !now.starts_with(&card),
        "the file is let go, but the number names {now:?}"
    );
    std::fs::remove_dir_all(&card).expect("the card folder goes");
}

/// Somebody who handled the signal before still hears it.
#[test]
fn an_earlier_handler_of_the_interrupt_still_runs() {
    if std::env::var_os(CHILD).is_none() {
        return passes_in_a_child(
            "interrupt_from_volume_service::tests::an_earlier_handler_of_the_interrupt_still_runs",
        );
    }
    // SAFETY: the handler only stores a flag, which a handler may do.
    unsafe {
        libc::signal(
            libc::SIGINT,
            earlier_handler as extern "C" fn(libc::c_int) as libc::sighandler_t,
        )
    };
    // SAFETY: `alarm` takes one integer and arms a timer of this process.
    unsafe { libc::alarm(CHILD_LIMIT_SEC) };
    assert!(take_interrupts(), "the handler is in place");
    // SAFETY: as in the test above.
    unsafe { libc::raise(libc::SIGINT) };
    assert!(wait_for_interrupt(), "the signal is told");
    assert!(
        EARLIER_HEARD.load(Ordering::SeqCst),
        "the earlier handler ran"
    );
}
