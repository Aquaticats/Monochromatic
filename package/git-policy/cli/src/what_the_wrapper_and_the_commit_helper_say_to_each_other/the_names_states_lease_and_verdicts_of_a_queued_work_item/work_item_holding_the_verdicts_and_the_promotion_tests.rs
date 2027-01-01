//! Controls for the record writer that puts a holding into an item.

use super::with_holding;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    Holding,
    Verdict,
    holding_in,
};
use std::path::PathBuf;

/// One held push record's text,
/// as the queue writes it.
fn record_text() -> String {
    return WorkItem {
        kind: WorkKind::Push,
        repository: PathBuf::from("/repository"),
        git_dir: PathBuf::from("/repository/.git"),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::from("fedcba9876543210fedcba9876543210fedcba98"),
        created: String::from("2026-11-10T17:50:25.196Z"),
        tries: 0,
        transport: false,
    }
    .encode();
}

/// What:
///  A record gains the holding and keeps the item it already stated.
/// Why:
///   The holding is written by replacing the record whole,
/// so a reader that knew the item must find it again beside the new words.
#[test]
fn a_record_keeps_its_item_and_gains_the_holding() {
    let text: String = record_text();
    let before: WorkItem = WorkItem::decode(text.as_str()).expect("the record the queue writes");
    let holding: Holding = Holding {
        holder: String::from("boot/42/linux:99"),
        verdict: Verdict::Blocked,
        reason: String::from("a secret was found"),
    };
    let written: String = with_holding(text.as_str(), &holding).expect("one JSON object");
    let after: WorkItem = WorkItem::decode(written.as_str()).expect("the record with its holding");
    assert_eq!(after, before, "the item is the one the queue wrote");
    assert_eq!(
        holding_in(written.as_str()),
        holding,
        "the holding is what was written"
    );
}

/// What:
///  A text that is not one JSON object gains no holding.
/// Why:
///   A record the queue can still read by name must never be replaced by words this module guessed at.
#[test]
fn a_text_that_is_not_a_record_gains_no_holding() {
    let holding: Holding = Holding {
        holder: String::from("boot/42/linux:99"),
        verdict: Verdict::Passed,
        reason: String::new(),
    };
    assert_eq!(with_holding("not a record", &holding), None);
    assert_eq!(with_holding("[1, 2]", &holding), None);
    assert_eq!(holding_in("not a record"), Holding::undecided());
}
