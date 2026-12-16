//! What:
//! Test a waiting command and a forwarded command against the same on-disk request.
//! Why:
//! An early receipt or a claim made by the other command leaves no retry for the waiter to send.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! wait.at(delay); wait.at(delay * 2); assert.equal(messages.length, 1);
//! ```

use super::{
    MountOperation,
    RequestEntry,
    RequestOutcome,
    answered_receipt,
    folders,
    waiting,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    unanswered_requests_during_a_wait::RecordedWait,
    unanswered_requests_nudge::{
        TheGaps,
        claim_and_offer,
    },
};
use std::time::{
    Duration,
    SystemTime,
};

/// A fixture clock keeps the wait delay independent of the command's first gap.
const GAPS: TheGaps = TheGaps {
    wait_delay: Duration::from_millis(1),
    first: Duration::from_secs(1),
    longest: Duration::from_secs(2),
};

#[test]
fn an_early_receipt_prevents_a_wait_from_offering_any_retry() {
    let (requests, receipts, root) = folders("wait-that-is-already-answered");
    let mut wait = RecordedWait::publish(&root.join("git"), waiting()).expect("the request stands");
    receipts
        .publish(&answered_receipt())
        .expect("the receipt answers it");
    wait.when_due(GAPS.wait_delay, &GAPS, &receipts, &mut |_, _| {
        panic!("the receipt already answers this wait")
    });
    assert!(!requests.stands());
}

#[test]
fn a_wait_tries_once_at_its_own_delay_and_uses_the_commands_link() {
    let (requests, receipts, root) = folders("the-wait-wins-once");
    let entry = waiting();
    let mut wait =
        RecordedWait::publish(&root.join("git"), entry.clone()).expect("the request stands");
    let (name, initial) = requests
        .the_entries()
        .pop()
        .expect("the request precedes its intent");
    assert_eq!(initial, entry);
    wait.when_due(Duration::ZERO, &GAPS, &receipts, &mut |_, _| {
        panic!("too early")
    });
    let mut sent = Vec::new();
    wait.when_due(GAPS.wait_delay, &GAPS, &receipts, &mut |attempt, claim| {
        sent.push((attempt, claim))
    });
    let (claimed, current) = requests
        .the_entries()
        .pop()
        .expect("the claim survives a lost message");
    assert_eq!(current.outcome, RequestOutcome::Claimed);
    assert_eq!(sent, vec![(claimed.file_name(), current.text())]);
    wait.when_due(GAPS.longest, &GAPS, &receipts, &mut |_, _| {
        panic!("only once")
    });
    let later = SystemTime::now() + GAPS.longest;
    assert!(
        claim_and_offer(&requests, name, &entry, later, &GAPS, &mut |_, _| panic!(
            "the wait won"
        ))
        .is_none()
    );
    wait.answered();
    assert!(!requests.stands());
}

#[test]
fn a_wait_does_not_follow_a_forwarded_command_into_the_next_attempt() {
    let (requests, receipts, root) = folders("the-forwarded-command-wins");
    let entry = waiting();
    let mut wait =
        RecordedWait::publish(&root.join("git"), entry.clone()).expect("the request stands");
    let (name, _) = requests.the_entries().pop().expect("the attempt stands");
    let later = SystemTime::now() + GAPS.longest;
    let winner = claim_and_offer(&requests, name, &entry, later, &GAPS, &mut |_, _| {})
        .expect("a command won");
    wait.when_due(GAPS.longest, &GAPS, &receipts, &mut |_, _| {
        panic!("a command won already")
    });
    assert_eq!(
        requests.the_entries().pop().expect("the winning attempt").0,
        winner
    );
}

#[test]
fn a_killed_wait_leaves_its_unmount_and_an_old_wait_cannot_remove_the_reversing_mount() {
    let (requests, receipts, root) = folders("unmount-then-remount");
    let entry = RequestEntry {
        operation: MountOperation::Unmount,
        ..waiting()
    };
    let common = root.join("git");
    let interrupted = RecordedWait::publish(&common, entry.clone()).expect("the unmount stands");
    drop(interrupted);
    assert_eq!(
        requests
            .the_entries()
            .pop()
            .expect("the unmount survives")
            .1,
        entry
    );
    let mut old = RecordedWait::publish(&common, entry).expect("another unmount");
    let current = RecordedWait::publish(&common, waiting()).expect("the reversing mount");
    old.when_due(GAPS.longest, &GAPS, &receipts, &mut |_, _| {
        panic!("superseded")
    });
    old.answered();
    assert_eq!(
        requests
            .the_entries()
            .pop()
            .expect("the newer wait stands")
            .1,
        waiting()
    );
    current.answered();
    assert!(!requests.stands());
}
