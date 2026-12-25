//! What:
//!  Which pairs of records count as the two records of one saved merge.
//! Why:
//!  A record counted as replaced is removed unsettled,
//!  so a pair that differs in anything the save copied must keep both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(replaces(saved, first)).toBe(true); for (const change of changes) expect(replaces(saved, change(first))).toBe(false);
//! ```

use super::replaces;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::TransactionOwner;
use std::path::PathBuf;

/// The record a merge writes before it looks at the index lock.
fn first_record() -> MergeIntent {
    return MergeIntent {
        owner: TransactionOwner {
            transaction_id: String::from("first"),
            owner_pid: 7,
            owner_identity: String::from("identity"),
            created_at: String::from("2026-12-24T00:00:00.000Z"),
            owner_pid_namespace: None,
        },
        repository_root: PathBuf::from("/repo"),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: String::from("old"),
        new_oid: String::from("new"),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
}

/// Only the record the save copied is replaced.
#[test]
fn a_record_that_differs_in_anything_the_save_copied_is_not_replaced() {
    let first: MergeIntent = first_record();
    let mut saved: MergeIntent = first.clone();
    saved.owner.transaction_id = String::from("saved");
    saved.side_ref = Some(String::from("refs/cli-git/kept/1"));
    assert!(replaces(&saved, &first));
    assert!(
        !replaces(&first, &saved),
        "the saved record is never the one that goes"
    );
    let mut others: Vec<MergeIntent> = vec![first.clone(); 7];
    others[0].owner.owner_pid = 8;
    others[1].owner.created_at = String::from("2026-12-24T00:00:01.000Z");
    others[2].repository_root = PathBuf::from("/other");
    others[3].target_ref = None;
    others[4].old_oid = String::from("older");
    others[5].new_oid = String::from("newer");
    others[6].conflict_paths = Some(Vec::new());
    for other in &others {
        assert!(!replaces(&saved, other), "{other:?}");
    }
}
