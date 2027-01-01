//! What:
//!  Controls of the folder of unanswered requests:
//!  a wait's entry published whole,
//!  the folder that goes with its last entry,
//!  the attempt a reader takes when one above it is empty,
//!  and every file the reader must refuse.
//! Why:
//!  A command reads this folder before it runs,
//!  so a file it believed wrongly is a clone nudged for ever or an entry lost,
//!  and a folder it could not leave would make every command pay a listing
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  "The record:
//! one file per clone").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folder = UnansweredRequests.at(fixture('requests'), process.geteuid());
//! folder.recordTheRequest(entry);
//! ```

use super::{
    REQUESTS_FOLDER_NAME,
    UnansweredRequests,
    this_account,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_names::{
    EntryName,
    fresh_staging_name,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The clone every control writes.
fn guid() -> DatasetGuid {
    return DatasetGuid::parse("1234567890123456789").expect("the control GUID is canonical");
}

/// One waiting entry of this clone.
fn waiting() -> RequestEntry {
    return RequestEntry {
        guid: guid(),
        nonce: RequestNonce::parse("0123456789abcdef".repeat(2).as_str())
            .expect("the control nonce is 32 hexadecimal digits"),
        operation: MountOperation::Mount,
        written_at: String::from("2026-11-27T21:14:14.000Z"),
        outcome: RequestOutcome::Waiting,
        dataset: String::from("zpcachyos/nosnap/clones/one"),
    };
}

/// A fixture folder the folder of unanswered requests lives in.
fn root(name: &str) -> PathBuf {
    return fixture(name);
}

/// The folder object at a fixture root,
/// owned by this account as the live one is.
fn folder_at(root: &Path) -> UnansweredRequests {
    return UnansweredRequests::at(root.join(REQUESTS_FOLDER_NAME), this_account());
}

/// A wait's entry is published whole,
/// the folder is made,
/// and the entry reads back as the attempt the wait took.
#[test]
fn a_wait_s_entry_is_published_whole_and_read_back() {
    let root: PathBuf = root("requests-published");
    let folder: UnansweredRequests = folder_at(root.as_path());
    assert!(
        !folder.stands(),
        "a repository with no request has no folder, which is the one `stat` a command pays"
    );
    let entry: RequestEntry = waiting();
    let name: EntryName = folder
        .record_the_request(&entry)
        .expect("the entry is written");
    assert_eq!(name.attempt, 1);
    assert!(folder.stands());
    let mode: u32 = std::fs::metadata(folder.path())
        .expect("the folder exists")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o700, "the folder is the account's alone");
    let entry_mode: u32 = std::fs::metadata(folder.path().join(name.file_name()))
        .expect("the entry exists")
        .permissions()
        .mode()
        & 0o077;
    assert_eq!(entry_mode, 0, "the entry is the account's alone");
    assert_eq!(
        folder.the_entries(),
        vec![(name, entry)],
        "the entry reads back as the one the wait wrote, and the staging name is gone"
    );
    assert_eq!(
        std::fs::read_dir(folder.path())
            .expect("the folder lists")
            .flatten()
            .count(),
        1,
        "the staging name a finished writer made is removed"
    );
}

/// The folder goes with its last entry,
/// so a repository whose request was answered returns to the one-`stat` case.
#[test]
fn the_folder_goes_with_its_last_entry() {
    let root: PathBuf = root("requests-gone");
    let folder: UnansweredRequests = folder_at(root.as_path());
    let _first: EntryName = folder
        .record_the_request(&waiting())
        .expect("the entry is written");
    let _second: EntryName = folder
        .record_the_request(&waiting())
        .expect("the second attempt is written");
    assert_eq!(folder.the_entries().len(), 1, "one entry per clone is read");
    folder.remove_answered(&waiting());
    assert!(!folder.stands(), "the folder went with its last entry");
    assert!(folder.the_entries().is_empty());
    folder.remove_answered(&waiting());
}

/// An empty attempt above a readable one is skipped,
/// and the number a claim takes is one past the highest name present,
/// so a crash's empty file stops neither the read nor the next claim.
#[test]
fn an_empty_attempt_above_the_readable_one_is_skipped() {
    let root: PathBuf = root("requests-empty-above");
    let folder: UnansweredRequests = folder_at(root.as_path());
    let first: EntryName = folder
        .record_the_request(&waiting())
        .expect("the entry is written");
    let empty: EntryName = EntryName {
        guid: guid(),
        attempt: 2,
    };
    std::fs::write(folder.path().join(empty.file_name()), b"")
        .expect("the control writes an empty claim");
    assert_eq!(
        folder.the_entries(),
        vec![(first, waiting())],
        "the reader takes the highest readable attempt and skips the empty one above it"
    );
    assert_eq!(folder.attempts_of(guid()), vec![1, 2]);
    assert_eq!(
        super::super::unanswered_request_names::one_past_the_highest(
            folder.attempts_of(guid()).as_slice()
        ),
        3,
        "a claim after a crash's empty file takes the number one past the highest name present"
    );
}

/// A staging name a killed writer left blocks no later writer and is read as no entry.
#[test]
fn a_killed_writer_s_staging_name_blocks_nothing() {
    let root: PathBuf = root("requests-staging-left");
    let folder: UnansweredRequests = folder_at(root.as_path());
    let lower: EntryName = folder
        .record_the_request(&waiting())
        .expect("the entry is written");
    let leftover: String = fresh_staging_name().expect("the random source answers");
    std::fs::write(folder.path().join(leftover.as_str()), b"half an entry")
        .expect("the control leaves a killed writer's file");
    let written: EntryName = folder
        .record_the_request(&waiting())
        .expect("a later writer's own name is free");
    assert_eq!(
        written.attempt, 2,
        "the number counts the entries and not a staging name"
    );
    assert_eq!(
        folder.the_entries(),
        vec![(written.clone(), waiting())],
        "the reader takes the highest readable attempt and reads no staging name"
    );
    assert!(
        folder.path().join(leftover.as_str()).exists(),
        "a staging name another writer made is left for `doctor` to remove"
    );
    assert_ne!(lower, written);
}

/// A link in the common directory must never redirect a pending request into another folder.
#[test]
fn a_folder_link_cannot_redirect_a_request_write() {
    let root = root("a-link-in-place-of-the-request-folder");
    let folder = folder_at(&root);
    let other = root.join("another-private-folder");
    std::fs::create_dir(&other).expect("the other directory is available");
    std::fs::set_permissions(&other, std::fs::Permissions::from_mode(0o700))
        .expect("the other directory belongs to this account alone");
    std::os::unix::fs::symlink(&other, folder.path()).expect("the fixture installs the link");
    let result = folder.record_the_request(&waiting());
    assert!(
        std::fs::read_dir(&other)
            .expect("the target still lists")
            .next()
            .is_none(),
        "the request escaped the repository's own folder"
    );
    assert!(result.is_err(), "the wait needs the folder refusal");
}

/// A substitution after publication cannot redirect either the read or the cleanup.
#[test]
fn an_exchanged_request_folder_keeps_its_entries() {
    let root = root("an-exchanged-request-folder");
    let folder = folder_at(&root);
    let attempt = folder
        .record_the_request(&waiting())
        .expect("the wait records its request");
    let other = root.join("now-another-folder");
    std::fs::rename(folder.path(), &other).expect("the fixture moves the folder");
    std::os::unix::fs::symlink(&other, folder.path()).expect("the fixture leaves a link");
    let observed = folder.the_entries();
    folder.remove_answered(&waiting());
    assert!(
        other.join(attempt.file_name()).is_file(),
        "cleanup followed a folder link"
    );
    assert!(observed.is_empty(), "the reader followed a folder link");
}

/// A different account or a writable parent would let someone else replace an entry.
#[test]
fn a_request_folder_must_be_private_to_its_account() {
    let root = root("request-folder-for-another-account");
    let folder = folder_at(&root);
    let _saved = folder
        .record_the_request(&waiting())
        .expect("publish a private request");
    let other = UnansweredRequests::at(folder.path().to_path_buf(), this_account().wrapping_add(1));
    assert!(other.the_entries().is_empty());
    assert!(other.record_the_request(&waiting()).is_err());
    std::fs::set_permissions(folder.path(), std::fs::Permissions::from_mode(0o770))
        .expect("the fixture makes the directory group writable");
    assert!(folder.the_entries().is_empty());
    assert!(folder.record_the_request(&waiting()).is_err());
}

/// A new durable wait takes over the same clone's trigger.
/// Once the new request is answered an older nonce must never reappear.
#[test]
fn answering_a_second_wait_does_not_bring_the_first_nonce_back() {
    let root = root("settled-newer-request");
    let folder = folder_at(&root);
    let old = folder
        .record_the_request(&waiting())
        .expect("the earlier wait is visible");
    let newer = RequestEntry {
        nonce: RequestNonce::fresh().expect("the next request has its own nonce"),
        ..waiting()
    };
    let current = folder
        .record_the_request(&newer)
        .expect("the new intent is published");
    assert!(current.attempt > old.attempt);
    assert_eq!(folder.the_entries(), [(current, newer.clone())]);
    folder.remove_answered(&newer);
    assert!(folder.the_entries().is_empty(), "the first wait reappeared");
    assert!(!folder.stands());
}

/// A crashed claim can leave an empty file above the latest readable one.
/// Once the receipt answers that request a command should pay only for the absent folder.
#[test]
fn an_empty_claim_does_not_keep_an_answered_folder_alive() {
    let root = root("an-answered-wait-under-an-empty-claim");
    let folder = folder_at(&root);
    let saved = folder
        .record_the_request(&waiting())
        .expect("the initial wait is published");
    let empty = EntryName {
        attempt: saved.attempt + 1,
        ..saved
    };
    let path = folder.path().join(empty.file_name());
    std::fs::write(&path, b"").expect("the interrupted claim leaves its name");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
        .expect("the interrupted claim is private");
    assert_eq!(folder.the_entries(), [(saved, waiting())]);
    folder.remove_answered(&waiting());
    assert!(!folder.stands(), "the empty attempt outlived its request");
}

/// A caller that cannot read a later request has no evidence that it was answered.
/// Keep that request even if the older receipt still matches a readable attempt.
#[test]
fn cleanup_of_an_older_receipt_leaves_a_newer_inaccessible_wait_alone() {
    let root = root("an-inaccessible-wait-during-cleanup");
    let folder = folder_at(&root);
    let old = folder
        .record_the_request(&waiting())
        .expect("the first wait is present");
    let later = EntryName {
        attempt: old.attempt + 1,
        ..old
    };
    let other = RequestEntry {
        nonce: RequestNonce::fresh().expect("the later wait has its own nonce"),
        ..waiting()
    };
    let target = folder.path().join(later.file_name());
    std::fs::write(&target, other.text())
        .expect("the other file is visible before its predecessor goes");
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640))
        .expect("the new entry is outside the reader's trust");
    assert_eq!(folder.the_entries(), [(old, waiting())]);
    folder.remove_answered(&waiting());
    assert!(
        target.exists(),
        "the older receipt erased a request it could not verify"
    );
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600))
        .expect("the folder owner repairs its permissions");
    assert_eq!(folder.the_entries(), [(later, other)]);
}

/// A receipt observed by an old command does not settle another wait for the same clone.
#[test]
fn a_receipt_observed_before_a_new_request_cannot_erase_it() {
    let root = root("a-later-request-under-the-same-dataset-number");
    let folder = folder_at(&root);
    let _observed = folder
        .record_the_request(&waiting())
        .expect("the earlier wait is visible");
    let newer = RequestEntry {
        nonce: RequestNonce::fresh().expect("the second wait has another intent"),
        ..waiting()
    };
    let name = folder
        .record_the_request(&newer)
        .expect("the later wait is visible");
    folder.remove_answered(&waiting());
    assert_eq!(folder.the_entries(), [(name, newer)]);
}
