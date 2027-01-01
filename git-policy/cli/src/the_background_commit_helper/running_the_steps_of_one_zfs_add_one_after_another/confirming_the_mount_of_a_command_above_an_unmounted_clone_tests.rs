//! What:
//!  Controls for the two independent mount readings:
//!  one mounted reading settles the question,
//!  two absent readings confirm absence,
//!  and a failed reading is never turned into absence.
//! Why:
//!  A mount table read while other mounts come and go can omit an attached mount,
//!  so these controls pin the confirmation rule without a pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(confirmedMountPresence({ first: undefined, second: 7 })).toEqual({ kind: 'mounted', device: 7 });
//! ```

use super::{
    MountBack,
    MountPresence,
    UnmountedCloneSeams,
    confirmed_mount_presence,
    independent_mount_device,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

/// The two scripted readings this control asks.
struct TwoReadings {
    first: Result<Option<u64>, String>,
    second: Result<Option<u64>, String>,
}

impl UnmountedCloneSeams for TwoReadings {
    fn mount_device(
        &self,
        _slot_path: &Path,
        _clone_dataset: &str,
    ) -> Result<Option<u64>, String> {
        return self.first.clone();
    }

    fn confirm_mount_device(
        &self,
        _slot_path: &Path,
        _clone_dataset: &str,
    ) -> Result<Option<u64>, String> {
        return self.second.clone();
    }

    fn process_is_in_mounted_tree(
        &self,
        _process_start: &Path,
        _mounted_device: u64,
    ) -> Result<bool, String> {
        unreachable!("this control asks only the mount readings")
    }

    fn request_mount_back(
        &self,
        _common_dir: &Path,
        _slot: &str,
        _record: &BindingRecord,
        _slot_path: &Path,
    ) -> Result<MountBack, String> {
        unreachable!("this control asks only the mount readings")
    }

    fn holder_is_a_removal(
        &self,
        _common_dir: &Path,
        _record: &BindingRecord,
        _slot_path: &Path,
    ) -> Result<bool, String> {
        unreachable!("this control asks only the mount readings")
    }

    fn files_besides_git(
        &self,
        _slot_path: &Path,
    ) -> Result<Option<(Vec<std::ffi::OsString>, bool)>, String> {
        unreachable!("this control asks only the mount readings")
    }

    fn enter_mounted(
        &self,
        _process_start: &Path,
    ) -> Result<(), String> {
        unreachable!("this control asks only the mount readings")
    }
}

/// One mounted reading settles the question without a second reading.
#[test]
fn a_mounted_first_reading_needs_no_confirmation() {
    let seams = TwoReadings {
        first: Ok(Some(7)),
        second: Err(String::from("the second reading must not be asked")),
    };
    assert_eq!(
        confirmed_mount_presence(&seams, Path::new("/fixture/slot"), "tank/clones/topic"),
        MountPresence::Mounted(7)
    );
}

/// A reading that says absent is confirmed by the independent reading.
#[test]
fn an_absent_first_reading_is_confirmed_by_the_second() {
    let mounted = TwoReadings {
        first: Ok(None),
        second: Ok(Some(7)),
    };
    assert_eq!(
        confirmed_mount_presence(&mounted, Path::new("/fixture/slot"), "tank/clones/topic"),
        MountPresence::Mounted(7)
    );
    let absent = TwoReadings {
        first: Ok(None),
        second: Ok(None),
    };
    assert_eq!(
        confirmed_mount_presence(&absent, Path::new("/fixture/slot"), "tank/clones/topic"),
        MountPresence::ConfirmedAbsent
    );
}

/// A failed reading is never the answer not mounted:
/// the second reading must find the mount,
/// or the result is unreadable.
#[test]
fn a_failed_reading_is_mounted_or_unreadable_never_absent() {
    let recovered = TwoReadings {
        first: Err(String::from("the mount table omitted the clone's mount")),
        second: Ok(Some(7)),
    };
    assert_eq!(
        confirmed_mount_presence(&recovered, Path::new("/fixture/slot"), "tank/clones/topic"),
        MountPresence::Mounted(7)
    );
    let not_confirmed = TwoReadings {
        first: Err(String::from("the mount table omitted the clone's mount")),
        second: Ok(None),
    };
    match confirmed_mount_presence(
        &not_confirmed,
        Path::new("/fixture/slot"),
        "tank/clones/topic",
    ) {
        MountPresence::Unreadable(reason) => {
            assert!(
                reason.contains("failed reading is no confirmation"),
                "{reason}"
            );
        }
        other => panic!("a failed reading must not become {other:?}"),
    }
    let absent_then_failed = TwoReadings {
        first: Ok(None),
        second: Err(String::from("the independent reading failed")),
    };
    assert!(matches!(
        confirmed_mount_presence(
            &absent_then_failed,
            Path::new("/fixture/slot"),
            "tank/clones/topic",
        ),
        MountPresence::Unreadable(_)
    ));
}

/// The independent reading of a plain folder finds no clone mount.
#[test]
fn the_independent_reading_of_a_plain_folder_finds_no_clone_mount() {
    let root: PathBuf = fixture("confirming-mount-plain-folder");
    assert_eq!(
        independent_mount_device(root.as_path(), "tank/clones/topic")
            .expect("a plain folder's mount is readable"),
        None
    );
    remove(root.as_path());
}
