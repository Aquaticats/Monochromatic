//! Controls for reading a descriptor's file:
//! the file it has open is found on a mount whose attributes are in memory,
//! and a mount that this kernel cannot answer for is refused rather than waited on.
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
///  and the control reaps the `true` it started,
///  so both take the crate's own end rather than none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from './child-waited-for-within-a-ceiling.ts'
/// ```
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::the_file_a_descriptor_holds_open::OpenedFile;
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
/// What:
///  `CHILD_TEST_DEADLINE` is the crate's own bound on how long a child of a control may run before the control counts it
///  as a child that did not end (siblings:
///  `STOP_GRACE`,
///  which bounds only the reap after a kill;
///  the harness's five minutes,
///  which is not the crate's bound).
/// Why:
///  The `true` this file starts ends by itself,
///  so its reap is the deadline the crate gives a test child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHILD_TEST_DEADLINE } from '../testing/child-test-process.ts'
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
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
struct DescriptorHolder {
    /// The `sh` that holds the descriptor,
    /// or nothing once the `Drop` below took it to end and reap it.
    ///  `Option<Child>` is the sibling a reader might expect of `Child`:
    ///    a bounded wait takes the child by value,
    ///    and a `Drop` may not move a field out of `self`.
    child: Option<Child>,
}

impl DescriptorHolder {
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
        // const holder = new DescriptorHolder({ child });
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

impl Drop for DescriptorHolder {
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

/// The device and inode a file has.
fn identity_of_file(file: &Path) -> OpenedFile {
    let metadata: std::fs::Metadata = std::fs::metadata(file).expect("the file's own metadata");
    return OpenedFile {
        device: metadata.dev(),
        inode: metadata.ino(),
    };
}

/// A table of a process that the kernel does not know:
/// its record names a mount,
/// and its mount table says what that mount is.
fn table_with_mount(
    root: &Path,
    mount: Option<u64>,
    kind: Option<&str>,
) -> PathBuf {
    let process: PathBuf = root.join("proc").join("4242");
    std::fs::create_dir_all(process.join("fdinfo")).expect("the record directory");
    std::fs::create_dir_all(process.join("fd")).expect("the descriptor directory");
    // A control's `/proc` names a descriptor by a link to its file, as the kernel's does: the text of that link is what
    //  says the descriptor can be a file at all, before any record of it is opened (`descriptor_record.rs`).
    let held: PathBuf = root.join("held");
    std::fs::write(&held, b"held\n").expect("the file the descriptor names");
    std::os::unix::fs::symlink(&held, process.join("fd").join("3"))
        .expect("a descriptor of the control's own");
    match mount {
        Some(number) => std::fs::write(
            process.join("fdinfo").join("3"),
            format!("pos:\t0\nflags:\t0100000\nmnt_id:\t{number}\nino:\t1\n"),
        )
        .expect("a record naming a mount"),
        None => std::fs::write(
            process.join("fdinfo").join("3"),
            "pos:\t0\nflags:\t0100000\nino:\t1\n",
        )
        .expect("a record naming no mount"),
    }
    match kind {
        Some(name) => std::fs::write(
            process.join("mountinfo"),
            format!("7 1 0:43 / / rw - {name} none rw\n"),
        )
        .expect("a mount table"),
        None => std::fs::write(
            process.join("mountinfo"),
            "8 1 0:44 / /other rw - btrfs none rw\n",
        )
        .expect("a mount table that names another mount"),
    }
    return process;
}

/// A descriptor of another process is read as the file it has open,
/// and another file is another identity.
#[test]
fn a_descriptor_of_another_process_is_the_file_it_has_open() {
    let root: PathBuf = fixture("open-file-of-descriptor");
    let held: PathBuf = root.join("held");
    let other: PathBuf = root.join("other");
    std::fs::write(&held, b"held\n").expect("the file the child holds");
    std::fs::write(&other, b"other\n").expect("another file");
    let holder: DescriptorHolder = DescriptorHolder::start(held.as_path());
    let opened: OpenedFile = opened_file_of(holder.process().as_path(), std::ffi::OsStr::new("3"))
        .expect("the descriptor is read");
    assert_eq!(
        opened,
        identity_of_file(held.as_path()),
        "the descriptor names the file it has open"
    );
    assert_ne!(
        opened,
        identity_of_file(other.as_path()),
        "another file is another identity"
    );
    remove(root.as_path());
}

/// A descriptor on a file system served by another process or machine is refused:
/// its attributes are not in the memory of this kernel,
/// and walking its path would wait on a server that has stopped.
#[test]
fn a_descriptor_on_a_mount_that_is_not_local_is_refused() {
    let root: PathBuf = fixture("open-file-not-local");
    let process: PathBuf = table_with_mount(root.as_path(), Some(7), Some("fuse"));
    let error: std::io::Error = opened_file_of(process.as_path(), std::ffi::OsStr::new("3"))
        .expect_err("a fuse mount is not read");
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported, "{error}");
    assert!(
        error.to_string().contains("`fuse`"),
        "the reason names the file system: {error}"
    );
    remove(root.as_path());
}

/// A descriptor whose mount the process's own table does not name is refused:
/// an unknown mount is not known to be local.
#[test]
fn a_descriptor_on_a_mount_the_table_does_not_name_is_refused() {
    let root: PathBuf = fixture("open-file-unknown-mount");
    let process: PathBuf = table_with_mount(root.as_path(), Some(7), None);
    let error: std::io::Error = opened_file_of(process.as_path(), std::ffi::OsStr::new("3"))
        .expect_err("an unknown mount is not read");
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported, "{error}");
    assert!(
        error
            .to_string()
            .contains("not in the process's mount table"),
        "{error}"
    );
    remove(root.as_path());
}

/// A record that names no mount is refused:
/// there is nothing to ask about its file system.
#[test]
fn a_descriptor_whose_record_names_no_mount_is_refused() {
    let root: PathBuf = fixture("open-file-no-mount");
    let process: PathBuf = table_with_mount(root.as_path(), None, Some("btrfs"));
    let error: std::io::Error = opened_file_of(process.as_path(), std::ffi::OsStr::new("3"))
        .expect_err("no mount is not read");
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported, "{error}");
    remove(root.as_path());
}

/// A descriptor on a kernel `overlay` mount is read,
/// because that mount's own attributes are in the memory of this kernel,
/// and the file is read by a child whose ceiling bounds the wait
/// (`open_file_of_a_descriptor_in_a_child.rs`).
#[test]
fn a_descriptor_on_an_overlay_mount_is_read_by_a_child() {
    let root: PathBuf = fixture("open-file-overlay");
    let process: PathBuf = table_with_mount(root.as_path(), Some(7), Some("overlay"));
    let held: PathBuf = root.join("held");
    let opened: OpenedFile = opened_file_of(process.as_path(), std::ffi::OsStr::new("3"))
        .expect("the overlay mount is read");
    assert_eq!(
        opened,
        identity_of_file(held.as_path()),
        "the child names the file the descriptor names"
    );
    remove(root.as_path());
}

/// `fuse-overlayfs` is a different file system type,
/// served by a process of this machine,
/// so a descriptor on it stays refused and the refusal names it.
#[test]
fn a_descriptor_on_fuse_overlayfs_is_refused() {
    let root: PathBuf = fixture("open-file-fuse-overlayfs");
    let process: PathBuf = table_with_mount(root.as_path(), Some(7), Some("fuse-overlayfs"));
    let error: std::io::Error = opened_file_of(process.as_path(), std::ffi::OsStr::new("3"))
        .expect_err("a fuse-overlayfs mount is not read");
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported, "{error}");
    assert!(
        error.to_string().contains("`fuse-overlayfs`"),
        "the reason names the file system: {error}"
    );
    remove(root.as_path());
}

/// A descriptor of a process that has ended is the kernel's own refusal,
/// which a caller reads as a process that ended during the scan.
#[test]
fn a_process_that_has_ended_is_an_error() {
    let child: Child = spawn_owned(&mut Command::new("true")).expect("start true");
    let pid: u32 = child.id();
    // What: `wait_within(child, CHILD_TEST_DEADLINE)` collects the `true` this control started, ending it at that deadline.
    // Why:  the control needs the process gone and reaped, and a `true` that never ends must fail here rather than hold the
    //  module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(child, CHILD_TEST_DEADLINE).expect('reap true');
    // ```
    wait_within(child, CHILD_TEST_DEADLINE).expect("reap true");
    let error: std::io::Error = opened_file_of(
        PathBuf::from("/proc").join(pid.to_string()).as_path(),
        std::ffi::OsStr::new("0"),
    )
    .expect_err("a gone process has no record");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
}
