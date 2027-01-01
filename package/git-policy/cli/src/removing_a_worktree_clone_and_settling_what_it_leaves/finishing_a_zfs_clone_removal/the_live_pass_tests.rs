//! What:
//!  The controls of the live pass:
//!  a repository the route never served costs one look,
//!  asks no reader and prints nothing,
//!  and the look reads the configured plan folder and no other.
//! Why:
//!  The pass runs before every forwarded command,
//!  so the healthy state is the state that matters most:
//!  it must not open a pool,
//!  write a record or create the folder it looked for.
//!  The reader is a seam here,
//!  so a control shows the guard missing without opening this machine's ZFS device.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(finishTheRemovalPlansOver(commonDir, recorder)).toEqual([]);
//! expect(recorder.asked).toBe(false);
//! ```

use super::{
    TheDatasetReaderOpener,
    TheLivePassOneCommandRuns,
    finish_the_removal_plans_over,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    plans_folder,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader;
use std::cell::Cell;
use std::path::PathBuf;

/// What:
///  The reader opener a control hands the pass:
///  it records that it was asked and opens nothing.
/// Why:
///  The guard is about whether the pass asks for a reader at all,
///  and a control that answered with a real reader would open this machine's ZFS device,
///  which no control may do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorder = { asked: false, open() { this.asked = true; throw new Error('no device'); } };
/// ```
struct TheReaderThatRecords {
    asked: Cell<bool>,
}

impl TheReaderThatRecords {
    fn new() -> TheReaderThatRecords {
        return TheReaderThatRecords {
            asked: Cell::new(false),
        };
    }
}

impl TheDatasetReaderOpener for TheReaderThatRecords {
    fn open(&self) -> Result<ZfsDatasetReader, String> {
        self.asked.set(true);
        return Err(String::from("a control opens no device"));
    }
}

#[test]
fn a_repository_with_no_plan_folder_prints_nothing_and_asks_no_reader() {
    let common: PathBuf = fixture("the_live_pass_with_no_plan_folder");
    let reader: TheReaderThatRecords = TheReaderThatRecords::new();
    let said: Vec<String> = finish_the_removal_plans_over(&TheLivePassOneCommandRuns {
        common_dir: common.as_path(),
        reader: &reader,
        watch_owed: false,
    });
    assert!(
        !reader.asked.get(),
        "a repository the route never served opens no pool, and this one asked for a reader"
    );
    assert!(
        said.is_empty(),
        "a repository the route never served prints no line, and this one printed {said:?}"
    );
    assert!(
        !plans_folder(common.as_path()).exists(),
        "the pass looked for the plan folder and left it exactly as it found it"
    );
}

#[test]
fn the_look_reads_the_configured_plan_folder_and_no_other() {
    // The configured folder decides: with it standing the pass asks for the reader, and a reader that
    // answers an error is reported rather than reading as an empty folder.
    let configured: PathBuf = fixture("the_live_pass_configured_place");
    let folder: PathBuf = plans_folder(configured.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the configured plan folder is made");
    let asked: TheReaderThatRecords = TheReaderThatRecords::new();
    let said: Vec<String> = finish_the_removal_plans_over(&TheLivePassOneCommandRuns {
        common_dir: configured.as_path(),
        reader: &asked,
        watch_owed: false,
    });
    assert!(
        asked.asked.get(),
        "the configured plan folder stands, so the pass asks the pool before it reads a plan"
    );
    assert!(
        said.iter()
            .any(|line| return line.contains("the pool could not be read")),
        "a reader that cannot open is one line about the pool: {said:?}"
    );
    assert!(
        folder.is_dir(),
        "a device that could not be opened removes nothing from the folder it did not list"
    );

    // Another place with the same leaf name decides nothing, because the pass reads the configured one.
    let elsewhere: PathBuf = fixture("the_live_pass_another_place");
    let decoy: PathBuf = home_folder(elsewhere.as_path()).join("plans");
    std::fs::create_dir_all(decoy.as_path()).expect("the other place's folder is made");
    let unasked: TheReaderThatRecords = TheReaderThatRecords::new();
    let quiet: Vec<String> = finish_the_removal_plans_over(&TheLivePassOneCommandRuns {
        common_dir: elsewhere.as_path(),
        reader: &unasked,
        watch_owed: false,
    });
    assert!(
        !unasked.asked.get(),
        "a folder that is not the configured place stands, and the pass asked for the pool anyway"
    );
    assert!(
        quiet.is_empty(),
        "a folder that is not the configured place prints nothing: {quiet:?}"
    );
    assert!(
        decoy.is_dir(),
        "the pass never looked at the other place, so it removed nothing there"
    );
}
