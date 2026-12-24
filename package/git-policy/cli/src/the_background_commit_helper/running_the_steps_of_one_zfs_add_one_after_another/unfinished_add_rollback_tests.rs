//! What:
//!  Host controls of the rollback's identity check under the slot's claim:
//!  a matching recorded clone is accepted,
//!  a changed GUID,
//!  creation transaction group or origin is kept with its records,
//!  and a snapshotted record adopts a live clone only from its own origin.
//! Why:
//!  A name reused by another clone must survive a rollback,
//!  and the checks need no pool to prove that the recorded identity is never replaced.

use super::{
    identity_checked_under_the_claim,
    keep_only_the_fills_tree,
    record_the_live_clones_identity,
};
use super::super::unfinished_add_rollback_tree::settle_a_legacy_fill_digest;
use super::super::add_proof_tree::{
    copied_git_before_fill,
    digest_of_the_tree,
    record_fill_change,
    record_first_mount,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::publish_fill_tree;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::PathBuf;

/// The fill never writes a draft into the copied administration.
/// A later checkpoint must preserve evidence of a draft left between steps.
#[test]
fn the_fill_must_not_adopt_an_edit_in_the_copied_git_folder() {
    let root = fixture("fill-keeps-concurrent-draft");
    let home = root.join("home");
    let slot = root.join("topic");
    let admin = slot.join(".git");
    let registration = home.join("worktrees/topic");
    std::fs::create_dir_all(&admin).expect("copied administration");
    std::fs::create_dir_all(&registration).expect("registration");
    let record = the_record(Phase::Mounted, &slot, &registration);
    record_first_mount(&home, "topic", &record.nonce, &slot).expect("the verified mount");
    let original = copied_git_before_fill(&home, "topic", &record.nonce, &slot)
        .expect("the evidence at the start of the fill");
    let checkpoint = || return record_fill_change(&home, "topic", &record.nonce, &slot, &original);
    let check = || return keep_only_the_fills_tree(&home, "topic", &record, &slot);
    check().expect("the untouched mounted clone can be rolled back");
    std::fs::write(slot.join("restored"), b"by the fill").expect("a restored file");
    checkpoint().expect("the changed working files");
    check().expect("a normal fill can be rolled back");
    let draft = admin.join("COMMIT_EDITMSG");
    std::fs::write(&draft, b"save this draft").expect("someone else's edit");
    checkpoint().expect("the next fill step");
    let reason = check().expect_err("the fill never wrote this draft");
    assert!(reason.contains("tree differs"), "{reason}");
    assert_eq!(
        std::fs::read(&draft).expect("the draft stays"),
        b"save this draft"
    );
    std::fs::remove_file(&draft).expect("remove the fixture draft");
    check().expect("removing the added file restores the original proof");
    std::fs::write(slot.join("untracked"), b"kept").expect("a later ordinary file");
    check().expect_err("a working file added after the checkpoint must be kept");
    remove(&root);
}

/// The mount may be served twice before the mounted phase reaches disk.
/// A second notification may accept the old check but cannot replace it.
#[test]
fn a_second_mount_answer_never_adopts_a_draft_under_the_same_nonce() {
    let root = fixture("same-nonce-second-mount");
    let home = root.join("home");
    let slot = root.join("topic");
    let admin = slot.join(".git");
    let registration = home.join("worktrees/topic");
    std::fs::create_dir_all(&admin).expect("copied administration");
    std::fs::create_dir_all(&registration).expect("registration");
    let record = the_record(Phase::Mounted, &slot, &registration);
    let mount = || return record_first_mount(&home, "topic", &record.nonce, &slot);
    mount().expect("the initial record");
    mount().expect("the same unchanged clone");
    let draft = admin.join("draft");
    std::fs::write(&draft, b"keep me").expect("a draft between mount replies");
    mount().expect_err("the second mount must keep the original evidence");
    keep_only_the_fills_tree(&home, "topic", &record, &slot)
        .expect_err("a later rollback still keeps the draft");
    assert_eq!(std::fs::read(&draft).expect("the draft"), b"keep me");
    remove(&root);
}

/// Once the working tree has changed,
/// a checkpoint cannot infer the state of the copied Git administration from a missing or unrecognized record.
#[test]
fn a_fill_never_replaces_lost_or_damaged_evidence_with_a_new_draft() {
    let root = fixture("lost-fill-tree-proof");
    let home = root.join("home");
    let slot = root.join("topic");
    let admin = slot.join(".git");
    let registration = home.join("worktrees/topic");
    std::fs::create_dir_all(&admin).expect("copied administration");
    std::fs::create_dir_all(&registration).expect("registration");
    let record = the_record(Phase::Mounted, &slot, &registration);
    let draft = admin.join("COMMIT_EDITMSG");
    std::fs::write(&draft, b"the person's draft").expect("a draft between checkpoints");
    let checkpoint = || return copied_git_before_fill(&home, "topic", &record.nonce, &slot);
    let check = || return keep_only_the_fills_tree(&home, "topic", &record, &slot);
    checkpoint().expect_err("an absent record cannot establish the first Git digest");
    check().expect_err("missing evidence must keep the tree");
    let other = crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce::fresh()
        .expect("another add's nonce");
    let live = digest_of_the_tree(&slot).expect("another add's proof");
    publish_fill_tree(&home, "topic", &other, &live).expect("a record under another nonce");
    checkpoint().expect_err("another add cannot supply the first Git digest");
    check().expect_err("wrong nonce must keep the tree");
    for damaged in [
        "damaged",
        "copied-git:incomplete",
        "copied-git::",
        "copied-git:wrong:shape",
    ] {
        publish_fill_tree(&home, "topic", &record.nonce, damaged).expect("a damaged record");
        checkpoint().expect_err("a damaged record cannot establish the first Git digest");
        check().expect_err("damaged evidence must keep the tree");
    }
    assert_eq!(
        std::fs::read(&draft).expect("the draft stays"),
        b"the person's draft"
    );
    remove(&root);
}

/// A fill started on a previous release must still be able to recover.
#[test]
fn a_legacy_fill_digest_still_checks_both_the_checkout_and_its_copied_git_files() {
    let root = fixture("legacy-fill-tree-proof");
    let home = root.join("home");
    let slot = root.join("topic");
    let admin = slot.join(".git");
    let registration = home.join("worktrees/topic");
    std::fs::create_dir_all(&admin).expect("the copied Git folder");
    std::fs::create_dir_all(&registration).expect("the record folder");
    let record = the_record(Phase::Mounted, &slot, &registration);
    let digest = digest_of_the_tree(&slot).expect("the original format");
    publish_fill_tree(&home, "topic", &record.nonce, &digest).expect("a legacy record");
    let check = || return keep_only_the_fills_tree(&home, "topic", &record, &slot);
    check().expect("untouched legacy tree");
    let inherited = copied_git_before_fill(&home, "topic", &record.nonce, &slot)
        .expect("an unchanged legacy tree can continue");
    std::fs::write(admin.join("draft"), b"new").expect("a draft");
    check().expect_err("a new draft must survive");
    copied_git_before_fill(&home, "topic", &record.nonce, &slot)
        .expect_err("the legacy proof must not adopt a new draft");
    record_fill_change(&home, "topic", &record.nonce, &slot, &inherited)
        .expect("the fill retains the original administrative digest");
    check().expect_err("the draft still prevents rollback after the upgrade");
    std::fs::remove_file(admin.join("draft")).expect("remove the fixture draft");
    std::fs::write(slot.join("note"), b"work").expect("a working file");
    check().expect_err("a new working file must survive");
    remove(&root);
}

/// The production legacy branch still settles an older digest record as before.
#[test]
fn the_new_proof_settles_a_legacy_digest_as_before() {
    let root = fixture("legacy-digest-production-branch");
    let slot = root.join("topic");
    let admin = slot.join(".git");
    std::fs::create_dir_all(&admin).expect("the copied Git folder");
    let record = the_record(
        Phase::Mounted,
        slot.as_path(),
        root.join("worktrees/topic").as_path(),
    );
    let digest = digest_of_the_tree(&slot).expect("the original format");
    settle_a_legacy_fill_digest(
        root.join("home").as_path(),
        "topic",
        &record,
        slot.as_path(),
        digest.as_str(),
    )
    .expect("untouched legacy tree");
    std::fs::write(admin.join("draft"), b"new").expect("a draft");
    let refused = settle_a_legacy_fill_digest(
        root.join("home").as_path(),
        "topic",
        &record,
        slot.as_path(),
        digest.as_str(),
    )
    .expect_err("a draft differs from the old digest");
    assert!(refused.contains("tree differs"), "{refused}");
    assert_eq!(
        std::fs::read(admin.join("draft")).expect("draft stays"),
        b"new"
    );
    remove(&root);
}

/// One recorded clone identity fixture.
fn the_record(
    phase: Phase,
    slot: &std::path::Path,
    registration: &std::path::Path,
) -> BindingRecord {
    return record_naming(
        phase,
        slot,
        registration,
        Some(b"gitdir: fixture\n".to_vec()),
    );
}

/// A matching live clone and its origin are accepted as the record's own.
#[test]
fn a_matching_identity_is_accepted() {
    let root: PathBuf = fixture("rollback-identity-match");
    let slot: PathBuf = root.join("slot");
    let record: BindingRecord = the_record(
        Phase::Cloned,
        slot.as_path(),
        root.join("registration").as_path(),
    );
    let live: Option<(DatasetGuid, u64)> =
        Some((record.clone_guid.expect("the fixture GUID"), 121_294));
    let checked =
        identity_checked_under_the_claim(&record, live, Some(record.origin_snapshot.as_str()))
            .expect("the matching clone is the record's own");
    assert_eq!(checked, live);
    remove(root.as_path());
}

/// A live clone whose GUID or creation transaction group differs from the record is kept.
#[test]
fn a_changed_guid_or_creation_group_is_kept() {
    let root: PathBuf = fixture("rollback-identity-changed");
    let slot: PathBuf = root.join("slot");
    let record: BindingRecord = the_record(
        Phase::Cloned,
        slot.as_path(),
        root.join("registration").as_path(),
    );
    let other: DatasetGuid = DatasetGuid::parse("777").expect("another canonical GUID");
    let wrong_guid = identity_checked_under_the_claim(
        &record,
        Some((other, 121_294)),
        Some(record.origin_snapshot.as_str()),
    )
    .expect_err("another GUID is not this clone");
    assert!(wrong_guid.contains("GUID 777"), "{wrong_guid}");
    assert!(wrong_guid.contains("its records stay"), "{wrong_guid}");
    let wrong_txg = identity_checked_under_the_claim(
        &record,
        Some((record.clone_guid.expect("the fixture GUID"), 55)),
        Some(record.origin_snapshot.as_str()),
    )
    .expect_err("another creation group is not this clone");
    assert!(wrong_txg.contains("transaction group 55"), "{wrong_txg}");
    let wrong_origin = identity_checked_under_the_claim(
        &record,
        Some((record.clone_guid.expect("the fixture GUID"), 121_294)),
        Some("tank/other@git-worktree-clone-origin-11111111111111111111111111111111"),
    )
    .expect_err("another origin is not this snapshot");
    assert!(wrong_origin.contains("made from"), "{wrong_origin}");
    remove(root.as_path());
}

/// A snapshotted record with no identity adopts a live clone only from its own origin.
#[test]
fn a_snapshotted_record_adopts_only_its_own_origin() {
    let root: PathBuf = fixture("rollback-identity-snapshotted");
    let slot: PathBuf = root.join("slot");
    let record: BindingRecord = the_record(
        Phase::Snapshotted,
        slot.as_path(),
        root.join("registration").as_path(),
    );
    let live: Option<(DatasetGuid, u64)> = Some((
        DatasetGuid::parse("888").expect("a canonical GUID"),
        121_294,
    ));
    assert_eq!(
        identity_checked_under_the_claim(&record, live, Some(record.origin_snapshot.as_str()))
            .expect("the live clone comes from the recorded snapshot"),
        live
    );
    let refused = identity_checked_under_the_claim(&record, live, Some("tank/other@snapshot"))
        .expect_err("another origin's clone is kept");
    assert!(refused.contains("made from"), "{refused}");
    remove(root.as_path());
}

/// A changed live identity leaves the binding's recorded GUID unchanged on disk.
#[test]
fn a_changed_identity_leaves_the_record_unchanged() {
    let root: PathBuf = fixture("rollback-identity-record");
    let common: PathBuf = common_directory_in(root.as_path());
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let record: BindingRecord = the_record(Phase::Cloned, slot.as_path(), registration.as_path());
    publish_under(common.as_path(), &record, "topic");
    let other: DatasetGuid = DatasetGuid::parse("999").expect("a canonical GUID");
    let mut candidate: BindingRecord = record.clone();
    let refusal = record_the_live_clones_identity(
        common.as_path(),
        home_folder(common.as_path()).as_path(),
        "topic",
        &mut candidate,
        Some((other, 121_294)),
        Some(record.origin_snapshot.as_str()),
    )
    .expect_err("a changed GUID refuses");
    assert!(refusal.contains("GUID 999"), "{refusal}");
    assert_eq!(
        candidate.clone_guid, record.clone_guid,
        "the record in memory keeps its GUID"
    );
    let stored: BindingRecord = read_binding(home_folder(common.as_path()).as_path(), "topic")
        .expect("the stored record reads");
    assert_eq!(stored.clone_guid, record.clone_guid);
    assert_eq!(stored.clone_createtxg, record.clone_createtxg);
    remove(root.as_path());
}
