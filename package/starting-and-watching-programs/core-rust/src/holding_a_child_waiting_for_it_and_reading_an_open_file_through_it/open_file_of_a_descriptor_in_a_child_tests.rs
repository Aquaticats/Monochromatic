//! Controls for reading a descriptor's file in a bounded child:
//! a mount this process cannot classify still answers,
//! and a child that does not answer is abandoned rather than waited for.
#![cfg(target_os = "linux")]

use super::*;
/// What:
///  `wait_within` collects a child this control owns,
///  ending it at the ceiling it is given
///  (siblings a reader might expect:
///  `Child::wait`,
///  which waits for ever;
///  `finished_within_at`,
///  which bounds work on a thread).
/// Why:
///  The `Drop` below reaps a child it just killed,
///  and a `Drop` cannot leave that reap without an end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from './child-waited-for-within-a-ceiling.ts'
/// ```
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `STOP_GRACE` is the crate's own bound on how long a stop waits after the kill for a member the kernel holds
///  (siblings:
///  `CHILD_TEST_DEADLINE`,
///  which bounds a child that is expected to work;
///  `PATIENCE`,
///  this file's window for the holder to open its descriptor).
/// Why:
///  The holder is killed by this control and then reaped,
///  which is the one state that constant's doc sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STOP_GRACE } from '../push/child-watch-clock-marks-and-stopping.ts'
/// ```
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// `MetadataExt` gives the device and inode a file has.
use std::os::unix::fs::MetadataExt as _;
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a child is given to open its descriptor:
/// the hang limit every test waits under,
/// so a busy machine does not fail a child still opening it.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;

/// A child of this test that holds a descriptor open,
/// in a group of its own so a failed assertion cannot leave it running.
struct Holder {
    /// The `sh` that holds the descriptor,
    /// or nothing once the `Drop` below took it to end and reap it.
    ///  `Option<Child>` is the sibling a reader might expect of `Child`:
    ///    a bounded wait takes the child by value,
    ///    and a `Drop` may not move a field out of `self`.
    child: Option<Child>,
}

impl Holder {
    /// Start a shell that opens `file` as descriptor 3 and sleeps.
    fn start(file: &Path) -> Self {
        let mut command: Command = Command::new("sh");
        command
            .arg("-c")
            .arg("exec 3<>\"$1\"; exec sleep 120")
            .arg("sh")
            .arg(file.as_os_str())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child: Child = spawn_owned(&mut command).expect("start the holder");
        // What: `Some(child)` puts the started child into the `Option`, so the `Drop` can take it out again.
        // Why:  the bounded reap consumes the child, and the struct must own it until then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holder = new Holder({ child });
        // ```
        let holder: Self = Self {
            child: Some(child),
        };
        let started: Instant = Instant::now();
        // The name alone is not enough: a child of this process has a descriptor of its own before the shell starts,
        // so the descriptor is waited for as a link to this very file.
        while !std::fs::read_dir(holder.process().join("fd"))
            .expect("descriptors")
            .flatten()
            .any(|entry| {
                return entry.file_name() == std::ffi::OsStr::new("3")
                    && std::fs::read_link(entry.path()).is_ok_and(|target| {
                        return target == file;
                    });
            })
        {
            assert!(
                started.elapsed() < PATIENCE,
                "the holder opened descriptor 3"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        return holder;
    }

    /// The process table directory of this host's view of the child.
    fn process(&self) -> PathBuf {
        // What: `as_ref` lends the held child to this call, and `expect` answers it or fails the control.
        // Why:  the holder asks about its child only while the control uses it, when the `Drop` has not taken it yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `/proc/${this.child!.id}`;
        // ```
        return PathBuf::from("/proc").join(
            self.child
                .as_ref()
                .expect("the holder still runs")
                .id()
                .to_string(),
        );
    }
}

impl Drop for Holder {
    /// Kill and reap the holder.
    fn drop(&mut self) {
        // What: `take()` moves the child out of the struct and leaves `None` behind.
        // Why:  the bounded wait owns the child it ends, and a `Drop` may not move a field out of `self`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = this.child; this.child = undefined; if (child === undefined) return;
        // ```
        let Some(mut child) = self.child.take() else {
            return;
        };
        let _killed = child.kill();
        // What: `wait_within` collects the ending of the holder this `Drop` killed, under `STOP_GRACE`.
        // Why:  a holder that never ends must not hold the control's own ending, and a `Drop` has nowhere to report a
        //  failure, so the answer is let go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitWithin(child, STOP_GRACE);
        // ```
        let _waited = wait_within(child, STOP_GRACE);
    }
}

/// An `ask` that answers as a read of a file that is not there does,
/// so the parent's own error is seen.
fn not_there(_name: &CStr) -> std::io::Result<OpenedFile> {
    return Err(std::io::Error::from_raw_os_error(libc::ENOENT));
}

/// An `ask` that has not answered by any ceiling this control gives it:
/// a child asleep in a system call it cannot be ended inside.
fn asleep(_name: &CStr) -> std::io::Result<OpenedFile> {
    // The child sleeps 600 seconds: longer than the 10 s bound below, so a wait that outlasts its
    // ceiling altogether shows instead of letting the sleep end it.
    let how_long: libc::timespec = libc::timespec {
        tv_sec: 600,
        tv_nsec: 0,
    };
    // SAFETY: the interval is a live value of the type the call takes, and no signal handler of this child runs.
    let _slept = unsafe { libc::nanosleep(&raw const how_long, std::ptr::null_mut()) };
    return Err(std::io::Error::from_raw_os_error(libc::EIO));
}

/// A descriptor of another process is answered with the file it has open,
/// by a child,
/// within the ceiling.
#[test]
fn a_child_answers_a_descriptor_of_another_process() {
    let root: PathBuf = fixture("child-descriptor-answer");
    let held: PathBuf = root.join("held");
    std::fs::write(&held, b"held\n").expect("the file the child holds");
    let holder: Holder = Holder::start(held.as_path());
    let opened: OpenedFile =
        opened_file_of_in_a_child(holder.process().as_path(), std::ffi::OsStr::new("3"))
            .expect("the child answers");
    let metadata: std::fs::Metadata =
        std::fs::metadata(held.as_path()).expect("the file's own metadata");
    assert_eq!(
        opened,
        OpenedFile {
            device: metadata.dev(),
            inode: metadata.ino()
        },
        "the child names the file the descriptor has open"
    );
    remove(root.as_path());
}

/// The answer is a refusal the kernel gave,
/// with its own number,
/// rather than an answer invented for it.
#[test]
fn a_refusal_is_the_kernel_number_the_child_read() {
    let root: PathBuf = fixture("child-descriptor-refusal");
    let process: PathBuf = root.join("proc").join("4242");
    std::fs::create_dir_all(process.as_path()).expect("a process directory");
    let error: std::io::Error = read_in_a_child_with(
        process.as_path(),
        std::ffi::OsStr::new("3"),
        CHILD_READ_CEILING,
        not_there,
    )
    .expect_err("a file that is not there is refused");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
    remove(root.as_path());
}

/// A child that has not answered within its ceiling is abandoned,
/// and the caller learns the ceiling rather than the answer,
/// so nothing waits for a server that has stopped.
#[test]
fn a_child_that_does_not_answer_is_abandoned_at_its_ceiling() {
    let root: PathBuf = fixture("child-descriptor-ceiling");
    let process: PathBuf = root.join("proc").join("4242");
    std::fs::create_dir_all(process.as_path()).expect("a process directory");
    let ceiling: Duration = Duration::from_millis(50);
    let began: Instant = Instant::now();
    let error: std::io::Error = read_in_a_child_with(
        process.as_path(),
        std::ffi::OsStr::new("3"),
        ceiling,
        asleep,
    )
    .expect_err("a child that does not answer is abandoned");
    let waited: Duration = began.elapsed();
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut, "{error}");
    assert!(
        error.to_string().contains("50 ms"),
        "the refusal names the ceiling: {error}"
    );
    // The child's sleep is 600 s, the ceiling is 50 ms, and this bound is 10 s: far below the sleep
    // and far above the slowest wait this control saw on the four-suite runs.
    assert!(
        waited < Duration::from_secs(10),
        "the caller waited {waited:?} for a child that never answered"
    );
    remove(root.as_path());
}
