//! Controls for the compare-clone record:
//!  a record of this add names only its private slot and clone,
//!  while a missing,
//!  damaged or other add's record keeps the tree untouched.

use super::{
    compare_clone_name,
    read_compare_clone,
    recovery_slot,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

const CLONE: &str = "tank/clones/topic";
const SNAPSHOT: &str = "tank/checkout@origin";

/// Write one compare-clone record text for the slot.
fn written(
    home: &Path,
    slot: &str,
    text: &str,
) {
    let path: PathBuf = home.join(compare_clone_name(slot));
    std::fs::write(path.as_path(), text.as_bytes()).expect("the compare-clone record");
}

/// The record this add writes reads back,
/// and every field of another add or name is refused.
#[test]
fn a_compare_clone_record_names_only_this_adds_own_second_clone() {
    let root: PathBuf = fixture("compare-clone-record");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let ours: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let theirs: RequestNonce = RequestNonce::fresh().expect("another nonce");
    let temp_slot: String = recovery_slot("topic");
    assert_eq!(
        read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
            .expect("no record reads nothing"),
        None
    );
    let folder: ObjectId = ObjectId {
        device: 1,
        inode: 2,
        birth: Some((3, 4)),
    };
    let good: String = format!(
        "slot=topic\ntempSlot={temp_slot}\nclone=tank/clones/{temp_slot}\nsnapshot={SNAPSHOT}\nfolder={}\nnonce={}\n",
        folder.encode(),
        ours.as_str()
    );
    written(home.as_path(), "topic", good.as_str());
    let found = read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
        .expect("the record reads")
        .expect("the record stands");
    assert_eq!(found.temp_slot, temp_slot);
    assert_eq!(found.clone, format!("tank/clones/{temp_slot}"));
    assert_eq!(found.snapshot, SNAPSHOT);
    assert_eq!(found.folder, folder);
    assert!(
        read_compare_clone(home.as_path(), "topic", &theirs, CLONE, SNAPSHOT)
            .expect_err("another add's nonce is refused")
            .contains("another slot or add")
    );
    let wrong_slot: String = good.replace("slot=topic", "slot=other");
    written(home.as_path(), "topic", wrong_slot.as_str());
    assert!(
        read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
            .expect_err("another slot is refused")
            .contains("another slot or add")
    );
    let wrong_temp: String = good.replace(temp_slot.as_str(), "cli-git-recovery-0000000000000000");
    written(home.as_path(), "topic", wrong_temp.as_str());
    assert!(
        read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
            .expect_err("another temp slot is refused")
            .contains("did not make")
    );
    let wrong_clone: String = good.replace(
        format!("tank/clones/{temp_slot}").as_str(),
        "tank/clones/other-slot",
    );
    written(home.as_path(), "topic", wrong_clone.as_str());
    assert!(
        read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
            .expect_err("another clone is refused")
            .contains("did not make")
    );
    let wrong_snapshot: String = good.replace(SNAPSHOT, "tank/checkout@other");
    written(home.as_path(), "topic", wrong_snapshot.as_str());
    assert!(
        read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
            .expect_err("another snapshot is refused")
            .contains("did not make")
    );
    written(home.as_path(), "topic", "damaged");
    assert!(
        read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
            .expect_err("a damaged record is refused")
            .contains("without `=`")
    );
    let wrong_folder: String = good.replace(folder.encode().as_str(), "not-an-identity");
    written(home.as_path(), "topic", wrong_folder.as_str());
    assert!(
        read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
            .expect_err("a damaged folder identity is refused")
            .contains("cannot be read")
    );
    written(home.as_path(), "topic", "slot=topic\n");
    assert!(
        read_compare_clone(home.as_path(), "topic", &ours, CLONE, SNAPSHOT)
            .expect_err("an incomplete record is refused")
            .contains("incomplete")
    );
    remove(root.as_path());
}
