//! The tests of the proof that a profile directory is not in use:
//! the build locks taken without waiting and a scan of every process.
//! Why:
//! Every removal of the lean tools asks for this proof,
//! and the two ways a proof can fail to finish are a lock held somewhere else and a scan the bound ended:
//! neither may answer as a directory nothing uses.

use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

use crate::lean_guard::{
    Guard,
    GuardEnvironment,
    guard_profile,
};
use crate::lean_identity::Deadline;
use crate::lean_lock_probe::KERNEL_LOCK_TABLE;
use crate::lean_test_support::make_profile;
use crate::test_scratch::scratch;

/// What:
/// `fn profile(root: &Path) -> (PathBuf, GuardEnvironment)` is a profile directory with its build lock under the given fixture root,
/// and an environment whose lock table is the kernel's and whose procfs is this test's own empty one.
/// Why:
/// The scan of the real `/proc` would read a thousand processes for a control about a bound,
/// and an empty fixture procfs answers the same question with nothing.
/// The root is the caller's,
/// because the fixture is removed when the value that made it is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const profile = (root: string): [string, GuardEnvironment] => { const made = makeProfile(root, 'debug'); return [made, { lockTable: KERNEL_LOCK_TABLE, procRoot: join(root, 'proc'), ownPid: -1 }]; };
/// ```
fn profile(root: &Path) -> (PathBuf, GuardEnvironment) {
    let made: PathBuf = make_profile(root, "debug");
    let proc_root: PathBuf = root.join("proc");
    fs::create_dir_all(&proc_root).expect("a fixture procfs");
    let environment: GuardEnvironment = GuardEnvironment {
        lock_table: PathBuf::from(KERNEL_LOCK_TABLE),
        proc_root,
        own_pid: -1,
    };
    return (made, environment);
}

/// What:
/// a scan of every process is what proves that no process uses a profile directory.
/// Why:
/// A scan the deadline stopped read some processes and not the rest,
/// and the ones it never reached are exactly the ones that could be using the directory:
/// a guard that answered `Ready` for it would hand a removal a proof that was never made.
/// `Ready` is the only answer every removal accepts,
/// so this is the state in which a cut scan would become a removal.
/// The control is the same directory with a deadline that has not passed,
/// whose proof is made.
#[test]
fn a_guard_whose_scan_the_deadline_stopped_skips_the_directory_and_never_is_ready() {
    let root = scratch();
    let (made, environment) = profile(root.path());
    let stopped: Guard = guard_profile(&made, &environment, &Deadline::after(Duration::ZERO));
    match stopped {
        Guard::Skip(why) => assert!(
            why.contains("scanning the processes"),
            "the answer names the scan the deadline stopped: {why}"
        ),
        Guard::Ready(_) => panic!("a scan the deadline stopped answered as a proof of quiescence"),
        Guard::TableUnread(unread) => {
            panic!("the fixture's process table was not read: {unread:?}")
        }
    }
    // The control: the same directory with a deadline that has not passed is locked and proven.
    let whole: Guard = guard_profile(
        &made,
        &environment,
        &Deadline::after(Duration::from_secs(60)),
    );
    assert!(
        matches!(whole, Guard::Ready(_)),
        "the same directory with its proof made is ready"
    );
}
