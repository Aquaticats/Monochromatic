//! What:
//!  The fixture root that the controls of the btrfs primitives and of the subvolume migration need,
//! and the loud
//!  report where there is none.
//! Why:
//!  The real btrfs ioctls need a btrfs filesystem under the fixture root.
//! The container gate's fixture root is a tmpfs the container makes,
//! which is never a btrfs
//!  filesystem,
//!  so they cannot run there.
//! A control that silently passed there would claim coverage it does not have,
//! so a control that
//!  needs btrfs fails with the reason unless the run states that the absence is known,
//!  through the variable whose name the caller passes in,
//!  which the gate image sets;
//! with the variable it prints one line per control that did not run,
//! naming the control.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const root = await btrfsFixture(name); // throws unless the run acknowledged that btrfs is absent
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::PathBuf;

/// What:
///  The two variables the run states a btrfs fixture root through,
///  which the program's own test support names:
///  the one that acknowledges "this run has no btrfs fixture root"
///  and the one that moves every fixture root.
/// Why:
///  Both names are the program's,
///  and a library that wrote one itself could not stand beside another program's run,
///  so the caller passes them and this file reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureRootVariables = { acknowledged: string; fixtureRoot: string };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct FixtureRootVariables<'a> {
    /// The variable that acknowledges that this run has no btrfs fixture root.
    pub(crate) acknowledged: &'a str,
    /// The variable that moves every fixture root,
    ///  which the refusal names because pointing it at a btrfs directory is one way forward.
    pub(crate) fixture_root: &'a str,
}

/// What:
///  A fresh fixture directory on btrfs,
/// or `None` after reporting that the control did not run.
///  `Option<PathBuf>` is the owned path or nothing.
/// Why:
///   `None` is only returned when the run acknowledged that btrfs is absent;
/// otherwise the call panics with the
///  filesystem it found and the two ways forward (point the run's fixture-root variable at a btrfs directory,
/// or acknowledge).
///  Both variable names are the caller's and arrive in `variables`:
///  a library that spelled them could not stand beside another program's run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function btrfsFixture(name: string, variables: { acknowledged: string; fixtureRoot: string }): string | undefined;
/// ```
pub(crate) fn btrfs_fixture(
    name: &str,
    variables: FixtureRootVariables<'_>,
) -> Option<PathBuf> {
    let root: PathBuf = fixture(name);
    let kind: Result<FilesystemKind, _> = filesystem_kind(root.as_path());
    if kind == Ok(FilesystemKind::Btrfs) {
        return Some(root);
    }
    let acknowledged: bool = std::env::var_os(variables.acknowledged).is_some_and(|value| {
        return !value.is_empty();
    });
    assert!(
        acknowledged,
        "the control {name} needs a btrfs fixture root, but {} is on {kind:?}; set {} to a directory on \
         btrfs, or set {}=1 to state that this run has none",
        root.display(),
        variables.fixture_root,
        variables.acknowledged
    );
    eprintln!(
        "BTRFS CONTROL NOT RUN: {name} (fixture root {} is on {kind:?}; the host task native:test:host:btrfs covers it)",
        root.display()
    );
    return None;
}

/// What:
///  The same,
/// plus the information whether the mount allows an unprivileged subvolume removal.
/// Why:
///   Controls that destroy a subvolume with the ioctl have two correct outcomes,
/// by the mount option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removalAllowed = (await readMountFacts(root))?.hasOption('user_subvol_rm_allowed');
/// ```
pub(crate) fn removal_allowed(root: &std::path::Path) -> bool {
    return crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::read_mount_facts(root)
        .ok()
        .flatten()
        .is_some_and(|facts| {
            return facts.has_option("user_subvol_rm_allowed");
        });
}

/// What:
///  End the filesystem's running transaction,
///  so every write made before this call is committed.
/// Why:
///   A subvolume created in the transaction that still runs already reports that transaction's id as its
/// generation,
/// and a snapshot made before the transaction ends carries the same id,
/// so a control that reads a generation and later compares a snapshot's creation transaction against
///  it can prove nothing at all.
/// A repository outside a control has been committed many times,
/// and a control that kills a
///  worktree add inside its first transaction is testing a state no repository is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// syncfs(openSync(path, 'r')) // btrfs commits its running transaction
/// ```
pub(crate) fn commit_the_filesystem(path: &std::path::Path) {
    use std::os::fd::AsRawFd;
    let directory: std::fs::File =
        std::fs::File::open(path).expect("the directory whose filesystem is committed");
    // SAFETY: `directory` holds an open descriptor for the mount `syncfs` is asked about, and the call neither reads nor writes through it.
    let result: libc::c_int = unsafe { libc::syncfs(directory.as_raw_fd()) };
    assert_eq!(
        result,
        0,
        "the filesystem holding {} is committed: {}",
        path.display(),
        std::io::Error::last_os_error()
    );
}
