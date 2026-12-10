//! What:
//!  Controls of the two calls this build opens late:
//!  a store that cannot be opened answers the same refusal however often the pass asks,
//!  and a device that could not be opened answers its own refusal.
//! Why:
//!  The reason these calls open late is a refusal the pass must not turn into a
//!  stop before it withdraws this boot's readiness
//!  (`crate::worktree_clone_shutdown_unmount_pass`,
//!  `the_boots_readiness`,
//!  which withdraws before it decides anything),
//!  so what a control proves is that a failed open answers a refusal and keeps
//!  it rather than opening again on every mount.
//!  A control cannot open `/dev/zfs` on this machine
//!  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
//!  "No test on the host opens `/dev/zfs`"),
//!  so the device's control hands the refusal the open would answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const store = new StoreOpenedWhenRead(noSuchFolder); expect(store.recorded()).toEqual(store.recorded());
//! ```

use super::{
    DeviceOpenedWhenAsked,
    StoreOpenedWhenRead,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::STORE_FOLDER_MODE;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::slot_walk_calls::DatasetGuids;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::WorktreesFolder;
/// The call that gives a folder an explicit mode,
/// which the account's umask would otherwise decide.
use std::os::unix::fs::PermissionsExt;
use std::sync::OnceLock;

/// A store that is not there answers its refusal,
/// and answers the same one when the pass asks again after the folder was made,
/// which is the whole of "opened once".
///
/// Why:
///  The pass asks the store once for the whole run and once per mount's proof,
///  and a second open per mount would be a second reading of a folder another
///  account could have replaced between them.
///  Two reads of one absent folder answer the same words either way,
///  so the control makes the folder between them:
///  an open of it now answers the root-control refusal instead,
///  and only a store opened once can still answer the first refusal.
#[test]
fn a_store_that_is_not_there_answers_the_same_refusal_twice() {
    let folder: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("late-store-absent")
            .join("store")
            .join("not-made");
    let store: StoreOpenedWhenRead = StoreOpenedWhenRead::at(folder.as_path());
    let first: String = store
        .recorded()
        .expect_err("a store that is not there is refused");
    assert!(
        !first.is_empty(),
        "the refusal says why the store was not read"
    );
    // What:     `create_dir_all` makes the folder the first read found absent, with the mode the store's own design names.
    // Why:      A second open of this folder answers a refusal of its own, so the two asks can be told apart.
    std::fs::create_dir_all(folder.as_path()).expect("the fixture store folder is made");
    std::fs::set_permissions(
        folder.as_path(),
        std::fs::Permissions::from_mode(STORE_FOLDER_MODE),
    )
    .expect("the fixture store folder's mode");
    // What:     `second` is the answer the pass's next ask gets, which is the first refusal again only while the store is opened once.
    // Why:      This is the one reading that separates one open from one open per ask.
    let second: String = store
        .recorded()
        .expect_err("the store is still not a store");
    assert_eq!(
        first, second,
        "the store is opened once, so both asks answer its one refusal"
    );
    // What:     `entries` is what the folder holds once both asks have been answered.
    // Why:      Reading a store writes nothing into it, and a record left there would be a store this control made.
    let entries: Vec<std::path::PathBuf> = std::fs::read_dir(folder.as_path())
        .expect("the fixture store folder is read")
        .map(|entry| return entry.expect("a directory entry").path())
        .collect();
    assert!(
        entries.is_empty(),
        "reading a store that is not a store writes nothing: {entries:?}"
    );
}

/// A device that could not be opened answers that refusal for every GUID asked of it,
/// and opens nothing a second time.
///
/// Why:
///  The refusal is the value this control states,
///  because the open it stands for would touch this machine's `/dev/zfs`;
///  what it proves is the branch the pass takes after a failed open,
///  and that the device is opened once rather than once per mount.
#[test]
fn a_device_that_could_not_be_opened_answers_its_refusal() {
    let said: String = String::from("the device this control states could not be opened");
    let device: DeviceOpenedWhenAsked = DeviceOpenedWhenAsked {
        opened: OnceLock::from(Err(said.clone())),
    };
    let first: String = device
        .live_guid("pool/container/one")
        .expect_err("the stated open failed");
    let second: String = device
        .live_guid("pool/container/two")
        .expect_err("the stated open failed for this mount too");
    assert_eq!(first, said, "the refusal is the open's own");
    assert_eq!(second, said, "and it is not read again for a later mount");
}
