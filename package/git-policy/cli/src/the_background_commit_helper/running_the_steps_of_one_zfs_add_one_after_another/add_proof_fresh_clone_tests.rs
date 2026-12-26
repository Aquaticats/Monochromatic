//! Controls for the fresh clone proof's own steps without a pool.

use super::super::add_proof_compare_clone_cleanup::CleansUpTheCompareClone;
use super::super::add_proof_kept_path::read_kept_path;
use super::super::add_proof_unanswered::{
    a_control_uses_receipts_at,
    read_unanswered_proof,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::a_control_shortens_the_mount_wait_to;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::time::{
    Duration,
    Instant,
};

/// A cleanup stand-in that leaves no comparison clone and always accepts.
struct AKeepingCleanup;

impl CleansUpTheCompareClone for AKeepingCleanup {
    fn clear_the_compare_clone(
        &self,
        _common_dir: &std::path::Path,
        _home: &std::path::Path,
        _slot: &str,
        _record: &BindingRecord,
        _worktrees_parent: &std::path::Path,
        _device: &OpenedDevice,
    ) -> Result<(), String> {
        return Ok(());
    }
}

/// A sync of a folder that cannot be opened is refused,
/// so the caller keeps the tree.
#[test]
fn a_folder_that_cannot_be_opened_fails_its_sync() {
    let missing = std::path::Path::new("/nonexistent-clone-folder-for-sync");
    let refused = super::sync_the_folder(missing).expect_err("a missing folder cannot be synced");
    assert!(
        refused.contains("cannot be opened for its sync"),
        "{refused}"
    );
}

/// A missing mount record of this add uses the binding's origin snapshot and always compares.
/// A damaged record refuses,
/// and another snapshot refuses when checked against the binding.
#[test]
fn a_missing_mount_record_compares_with_the_bindings_origin_snapshot() {
    use super::{
        fill_proof_for_settle,
        proof_names_the_adds_origin,
    };
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
        FillTreeProof,
        fill_tree_name,
        publish_origin_proof,
    };
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
        fixture,
        remove,
    };
    let root = fixture("fill-proof-missing-record");
    let home = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("record home");
    let slot = root.join("topic");
    let registration = home.join("worktrees/topic");
    std::fs::create_dir_all(slot.as_path()).expect("slot");
    std::fs::create_dir_all(registration.as_path()).expect("registration");
    let record = record_naming(
        Phase::Mounted,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: fixture\n".to_vec()),
    );
    let missing = fill_proof_for_settle(home.as_path(), "topic", &record)
        .expect("a missing record falls back to the binding");
    assert_eq!(
        missing.proof,
        FillTreeProof::OriginSnapshot(record.origin_snapshot.clone())
    );
    assert!(
        missing.compare_always,
        "a missing record must compare against the origin snapshot"
    );
    proof_names_the_adds_origin(&missing.proof, &record).expect("the binding names the origin");
    let path = home.join(fill_tree_name("topic"));
    std::fs::write(path.as_path(), b"not a record line\n").expect("damaged record");
    let damaged = fill_proof_for_settle(home.as_path(), "topic", &record)
        .expect_err("a damaged record keeps the tree");
    assert!(damaged.contains("without `=`"), "{damaged}");
    publish_origin_proof(
        home.as_path(),
        "topic",
        &record.nonce,
        "tank/checkout@other",
    )
    .expect("another snapshot proof");
    let another = fill_proof_for_settle(home.as_path(), "topic", &record)
        .expect("a readable record is selected");
    assert_eq!(
        another.proof,
        FillTreeProof::OriginSnapshot(String::from("tank/checkout@other"))
    );
    assert!(!another.compare_always);
    let refused = proof_names_the_adds_origin(&another.proof, &record)
        .expect_err("another snapshot keeps the tree");
    assert!(refused.contains("another origin snapshot"), "{refused}");
    publish_origin_proof(
        home.as_path(),
        "topic",
        &record.nonce,
        record.origin_snapshot.as_str(),
    )
    .expect("the binding's snapshot proof");
    let matching = fill_proof_for_settle(home.as_path(), "topic", &record)
        .expect("a matching record is selected");
    assert_eq!(
        matching.proof,
        FillTreeProof::OriginSnapshot(record.origin_snapshot.clone())
    );
    assert!(!matching.compare_always);
    proof_names_the_adds_origin(&matching.proof, &record).expect("the matching snapshot stands");
    remove(root.as_path());
}

/// A failed cleanup beside a comparison difference puts both sentences in the answer,
/// and a failed cleanup beside an accepted comparison leaves the comparison standing.
#[test]
fn a_cleanup_failure_is_named_beside_the_comparison_difference() {
    let differs: String = String::from("the tree differs from the fresh copy: plain.txt differs");
    let cleanup: String = String::from("the dataset is busy");
    let both = super::the_comparison_and_its_cleanup(Err(differs.clone()), Err(cleanup.clone()))
        .expect_err("a difference keeps the tree");
    assert!(both.contains(differs.as_str()), "{both}");
    assert!(both.contains(cleanup.as_str()), "{both}");
    assert!(
        both.contains("could not be removed after the comparison"),
        "{both}"
    );
    let only_difference = super::the_comparison_and_its_cleanup(Err(differs.clone()), Ok(()))
        .expect_err("a difference keeps the tree");
    assert_eq!(only_difference, differs);
    super::the_comparison_and_its_cleanup(Ok(()), Err(cleanup.clone()))
        .expect("a comparison that found nothing stands when only the cleanup fails");
    super::the_comparison_and_its_cleanup(Ok(()), Ok(())).expect("both accepted");
}

/// Two proofs one after another:
/// the first mount wait runs out and records it,
/// and the second keeps the tree with the same sentence at once,
/// also when the fill proof is missing and the comparison always runs.
#[test]
fn a_second_proof_keeps_the_tree_at_once_after_the_handler_did_not_answer() {
    let root: PathBuf = fixture("unanswered-proof-second-proof-at-once");
    let common: PathBuf = root.join(".git");
    let home: PathBuf = root.join("home");
    let worktrees_parent: PathBuf = root.join("worktrees");
    let slot_path: PathBuf = worktrees_parent.join("topic");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let receipts_root: PathBuf = root.join("receipts");
    std::fs::create_dir_all(common.as_path()).expect("common");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::create_dir_all(slot_path.as_path()).expect("slot");
    std::fs::create_dir_all(registration.as_path()).expect("registration");
    std::fs::create_dir_all(receipts_root.as_path()).expect("receipts");
    std::fs::set_permissions(
        receipts_root.as_path(),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("receipts mode");
    let mut record: BindingRecord = record_naming(
        Phase::Mounted,
        slot_path.as_path(),
        registration.as_path(),
        Some(b"gitdir: fixture\n".to_vec()),
    );
    record.repository = common.as_os_str().as_encoded_bytes().to_vec();
    let uid: u32 = unsafe { libc::geteuid() };
    let _receipts_for_this_thread = a_control_uses_receipts_at(receipts_root.clone(), uid);
    let _shortened = a_control_shortens_the_mount_wait_to(Duration::from_millis(20));
    let temp_slot: String = super::super::add_proof_compare_clone_record::recovery_slot("topic");
    let temp_path: PathBuf = worktrees_parent.join(temp_slot.as_str());
    let temp_clone: String = format!("tank/clones/{temp_slot}");
    let first_started: Instant = Instant::now();
    let first: String = super::wait_for_the_compare_clone_mount(
        temp_path.as_path(),
        temp_clone.as_str(),
        slot_path.as_path(),
        home.as_path(),
        "topic",
        &record,
    )
    .expect_err("the handler did not answer");
    let first_elapsed: Duration = first_started.elapsed();
    assert!(
        first_elapsed < Duration::from_secs(1),
        "the seam shortened the mount bound, not waited it out: {first_elapsed:?}"
    );
    assert!(first.contains("root handler did not answer"), "{first}");
    assert!(first.contains("are kept"), "{first}");
    assert!(
        first.contains("reconcile-git-worktree-clone-mounts.service"),
        "{first}"
    );
    assert!(
        first.contains("git worktree remove --force -- topic"),
        "{first}"
    );
    assert!(
        read_unanswered_proof(home.as_path(), "topic", &record.nonce).is_some(),
        "the unanswered proof is recorded"
    );
    assert!(
        read_kept_path(home.as_path(), "topic", &record.nonce).is_none(),
        "no kept-path record stands"
    );
    let device_file: PathBuf = root.join("a-file-opened-as-the-device");
    std::fs::write(device_file.as_path(), b"no pool call is made").expect("device file");
    let device: OpenedDevice = OpenedDevice {
        device: monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice::open_at(
            device_file.as_path(),
        )
        .expect("the device file opens"),
    };
    let second_started: Instant = Instant::now();
    let second: String = match super::the_clone_holds_only_the_adds_changes_with_cleanup(
        common.as_path(),
        home.as_path(),
        "topic",
        &record,
        slot_path.as_path(),
        &device,
        true,
        &AKeepingCleanup,
    ) {
        Ok(_proof) => panic!("the second proof keeps the tree at once"),
        Err(reason) => reason,
    };
    let second_elapsed: Duration = second_started.elapsed();
    assert!(
        second_elapsed < Duration::from_millis(200),
        "the second proof returns well under a second: {second_elapsed:?}"
    );
    assert_eq!(
        second, first,
        "the second proof keeps with the same sentence"
    );
    remove(root.as_path());
}

/// A comparison found a difference after a command asked the try to let go,
/// and it answers that word alone,
/// never naming the tree as different.
#[test]
fn a_difference_while_the_try_lets_go_keeps_the_word_bare() {
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
        GAVE_WAY,
        ask_to_give_way,
        give_way_if_asked,
        watch_for_the_word,
    };
    let home: PathBuf = fixture("fresh-clone-word-bare");
    watch_for_the_word(Some((home.as_path(), "topic")));
    ask_to_give_way(home.as_path(), "topic").expect("the word writes");
    assert_eq!(give_way_if_asked(), Err(String::from(GAVE_WAY)));
    let reason: String = String::from(GAVE_WAY);
    let nonce = crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce::fresh()
        .expect("a nonce");
    let answered: Result<(), String> =
        super::a_refused_comparison(reason.clone(), None, home.as_path(), "topic", &nonce);
    watch_for_the_word(Some((home.as_path(), "topic")));
    watch_for_the_word(None);
    assert_eq!(
        answered,
        Err(reason),
        "the word stands alone when the comparison found a difference"
    );
    remove(home.as_path());
}
