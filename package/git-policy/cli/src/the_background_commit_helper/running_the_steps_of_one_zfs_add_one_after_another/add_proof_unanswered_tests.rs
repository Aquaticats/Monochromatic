//! Controls for the unanswered-proof shortcut:
//!  a record of this add keeps the tree while the handler has not answered since,
//!  a newer receipt tries the proof again,
//!  and a damaged or other add's record is treated as absent.

use super::{
    a_control_uses_receipts_at,
    publish_unanswered_proof,
    read_unanswered_proof,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::unanswered_proof_name;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptMountIdentity,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_kept_path::kept_tree_shortcut;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::format_iso_milliseconds;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// This account's own number.
fn this_uid() -> u32 {
    // SAFETY: `geteuid` takes no argument and changes nothing.
    return unsafe { libc::geteuid() };
}

/// One receipt for `guid` answered at `time`.
fn a_receipt(
    guid: DatasetGuid,
    time: String,
) -> CloneMountReceipt {
    return CloneMountReceipt {
        dataset: guid,
        operation: MountOperation::Mount,
        nonce: RequestNonce::parse("0123456789abcdef0123456789abcdef")
            .expect("the control nonce is valid"),
        outcome: ReceiptOutcome::Done,
        mount: Some(ReceiptMountIdentity {
            mount_id: 9,
            device: 2049,
            inode: 12,
            source: String::from("tank/clones/one"),
            canonical_path: String::from("/checkout/.claude/worktrees/topic"),
        }),
        failed_step: None,
        errno: None,
        said: None,
        boot: String::from("0f3a5c7e-1b2d-4f60-8a9b-0c1d2e3f4a5b"),
        time,
    };
}

/// One fixture record,
/// home and receipt folder.
struct UnansweredFixture {
    root: PathBuf,
    home: PathBuf,
    slot_path: PathBuf,
    record: BindingRecord,
    receipts: ReceiptsFolder,
    receipts_root: PathBuf,
}

fn an_unanswered_fixture(name: &str) -> UnansweredFixture {
    let root: PathBuf = fixture(name);
    let home: PathBuf = root.join("home");
    let slot_path: PathBuf = root.join("worktrees").join("topic");
    let registration: PathBuf = root.join(".git").join("worktrees").join("topic");
    let receipts_root: PathBuf = root.join("receipts");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::create_dir_all(slot_path.as_path()).expect("slot");
    std::fs::create_dir_all(registration.as_path()).expect("registration");
    std::fs::create_dir_all(receipts_root.as_path()).expect("receipts");
    std::fs::set_permissions(
        receipts_root.as_path(),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("receipts mode");
    let record: BindingRecord = record_naming(
        Phase::Mounted,
        slot_path.as_path(),
        registration.as_path(),
        Some(b"gitdir: fixture\n".to_vec()),
    );
    let receipts: ReceiptsFolder = ReceiptsFolder::at(receipts_root.clone(), this_uid());
    return UnansweredFixture {
        root,
        home,
        slot_path,
        record,
        receipts,
        receipts_root,
    };
}

/// Once the handler says it answered anything after the record was written,
/// the shortcut stops keeping the tree and the proof is tried again.
#[test]
fn a_receipt_after_the_record_tries_the_proof_again() {
    let fixture: UnansweredFixture = an_unanswered_fixture("unanswered-proof-answer");
    let seven: DatasetGuid = DatasetGuid::parse("7").expect("canonical guid");
    let eight: DatasetGuid = DatasetGuid::parse("8").expect("canonical guid");
    let before: String = format_iso_milliseconds(2_000_000_000_000);
    let after: String = format_iso_milliseconds(2_000_000_001_000);
    fixture
        .receipts
        .publish(&a_receipt(seven, before))
        .expect("the earlier receipt");
    publish_unanswered_proof(
        fixture.home.as_path(),
        "topic",
        &fixture.record,
        &fixture.receipts,
    )
    .expect("the unanswered-proof record writes");
    let _receipts_for_this_thread =
        a_control_uses_receipts_at(fixture.receipts_root.clone(), this_uid());
    let kept: String =
        kept_tree_shortcut(
            fixture.slot_path.as_path(),
            fixture.home.as_path(),
            "topic",
            &fixture.record.nonce,
        )
        .expect("no answer after the record keeps the tree at once");
    assert!(kept.contains("root handler did not answer"), "{kept}");
    assert!(kept.contains("are kept"), "{kept}");
    assert!(kept.contains("reconcile-git-worktree-clone-mounts.service"), "{kept}");
    assert!(
        kept.contains("git worktree remove --force -- topic"),
        "{kept}"
    );
    fixture
        .receipts
        .publish(&a_receipt(eight, after))
        .expect("the handler's later answer");
    assert!(
        kept_tree_shortcut(
            fixture.slot_path.as_path(),
            fixture.home.as_path(),
            "topic",
            &fixture.record.nonce,
        )
        .is_none(),
        "an answer after the record makes the proof run again"
    );
    remove(fixture.root.as_path());
}

/// A damaged record or one of another add is treated as absent,
/// so the full proof decides and nothing is kept on its word.
#[test]
fn a_damaged_or_other_add_record_is_treated_as_absent() {
    let fixture: UnansweredFixture = an_unanswered_fixture("unanswered-proof-absent");
    let other: RequestNonce = RequestNonce::parse("fedcba9876543210fedcba9876543210")
        .expect("another nonce");
    let mut other_record: BindingRecord = fixture.record.clone();
    other_record.nonce = other;
    publish_unanswered_proof(
        fixture.home.as_path(),
        "topic",
        &other_record,
        &fixture.receipts,
    )
    .expect("another add's record");
    assert!(
        read_unanswered_proof(
            fixture.home.as_path(),
            "topic",
            &fixture.record.nonce,
        )
        .is_none(),
        "another add's record is absent for this add"
    );
    assert!(
        kept_tree_shortcut(
            fixture.slot_path.as_path(),
            fixture.home.as_path(),
            "topic",
            &fixture.record.nonce,
        )
        .is_none(),
        "another add's record keeps nothing"
    );
    let path: PathBuf = fixture.home.join(unanswered_proof_name("topic"));
    std::fs::write(path.as_path(), b"kind=proof-unanswered\ndamaged\n")
        .expect("damaged record");
    assert!(
        kept_tree_shortcut(
            fixture.slot_path.as_path(),
            fixture.home.as_path(),
            "topic",
            &fixture.record.nonce,
        )
        .is_none(),
        "a damaged record keeps nothing"
    );
    let _shown: &Path = fixture.root.as_path();
    remove(fixture.root.as_path());
}
