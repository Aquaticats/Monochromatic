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
use crate::worktree_clone_shutdown_unmount_pass::WorktreesFolder;
use crate::worktree_clone_unmount::slot_walk_calls::DatasetGuids;
use std::sync::OnceLock;

/// A store that is not there answers its refusal,
/// and answers the same one when the pass asks again,
/// which is the whole of "opened once".
///
/// Why:
///  The pass asks the store once for the whole run and once per mount's proof,
///  and a second open per mount would be a second reading of a folder another
///  account could have replaced between them.
#[test]
fn a_store_that_is_not_there_answers_the_same_refusal_twice() {
    let folder: std::path::PathBuf = crate::test_support::fixture("late-store-absent")
        .join("store")
        .join("not-made");
    let store: StoreOpenedWhenRead = StoreOpenedWhenRead::at(folder.as_path());
    let first: String = store
        .recorded()
        .expect_err("a store that is not there is refused");
    let second: String = store.recorded().expect_err("the store is still not there");
    assert!(
        !first.is_empty(),
        "the refusal says why the store was not read"
    );
    assert_eq!(
        first, second,
        "the store is opened once, so both asks answer its one refusal"
    );
    assert!(
        !folder.exists(),
        "reading a store that is not there makes nothing: {}",
        folder.display()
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
