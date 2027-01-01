//! What:
//! Exercise the receipt wait with the request a removal or its cancellation files.
//! Why:
//! Success must remove just the matching entry.
//! A stale receipt or an interrupted wait must leave recovery possible.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = await waitForRecordedAnswer(receipts, request, deadline, record);
//! assert.equal(entryStillPresent(), result.timedOut);
//! ```

use super::{
    MountOperation,
    MountRequest,
    NONCE,
    OTHER_NONCE,
    folder,
    receipt,
    request,
    runtime,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    clone_mount_intent::MountIntent,
    mount_request_wait::wait_for_recorded_answer,
    the_words_of_a_receipt_wait::WaitRefusal,
    unanswered_requests_during_a_wait::RecordedWait,
    unanswered_requests_folder::UnansweredRequests,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::Path;
use std::time::Duration;

/// Keep one dataset across the unmount and the cancellation.
const CLONE: &str = "zpcachyos/nosnap/clones/one";

fn file(
    common: &Path,
    expected: &MountRequest,
) -> RecordedWait {
    let intent = MountIntent {
        nonce: expected.nonce.clone(),
        operation: expected.operation,
    };
    return RecordedWait::for_intent(common, CLONE, expected.dataset, &intent)
        .expect("the request is readable");
}

#[test]
fn an_unmount_wait_keeps_its_record_after_a_stale_nonce_and_deadline() {
    let common = fixture("an-unmount-waiting-for-root");
    let expected = MountRequest {
        operation: MountOperation::Unmount,
        ..request()
    };
    let pending = file(&common, &expected);
    let receipts = folder("a-stale-answer-to-the-unmount");
    let mut stale = receipt(OTHER_NONCE, MountOperation::Unmount);
    stale.mount = None;
    receipts.publish(&stale).expect("an older answer exists");
    let result = runtime().block_on(wait_for_recorded_answer(
        &receipts,
        &expected,
        Duration::ZERO,
        Some(pending),
    ));
    let refusal = result.expect_err("a different nonce cannot answer the unmount");
    assert!(matches!(refusal, WaitRefusal::TimedOut { .. }));
    let message = refusal.message();
    assert!(
        message.contains("the unmount was not confirmed"),
        "{message}"
    );
    assert!(!message.contains("run the add again"), "{message}");
    #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
    assert!(
        message.contains("the next Git command in this repository"),
        "{message}"
    );
    let records = UnansweredRequests::in_the_common_dir(&common);
    let (_, entry) = records
        .the_entries()
        .pop()
        .expect("a later command can retry");
    assert_eq!(entry.operation, MountOperation::Unmount);
    assert_eq!(entry.dataset, CLONE);
    assert_eq!(entry.nonce, expected.nonce);
    assert_eq!(entry.guid, expected.dataset);
}

#[test]
fn a_matching_unmount_or_reversing_mount_retires_only_its_own_request() {
    for operation in [MountOperation::Unmount, MountOperation::Mount] {
        let common = fixture("the-removal-and-its-reversal");
        let expected = MountRequest {
            operation,
            ..request()
        };
        let pending = file(&common, &expected);
        let records = UnansweredRequests::in_the_common_dir(&common);
        assert!(records.stands());
        let receipts = folder("receipt-of-the-removal-or-reversal");
        let mut answer = receipt(NONCE, operation);
        if operation == MountOperation::Unmount {
            answer.mount = None;
        }
        receipts.publish(&answer).expect("the request is answered");
        let result = runtime().block_on(wait_for_recorded_answer(
            &receipts,
            &expected,
            Duration::ZERO,
            Some(pending),
        ));
        assert_eq!(result, Ok(answer));
        assert!(!records.stands());
    }
}

#[test]
fn an_old_answer_cannot_remove_a_newer_reversal_during_the_wait() {
    let common = fixture("a-reversal-during-the-unmount-wait");
    let expected = MountRequest {
        operation: MountOperation::Unmount,
        ..request()
    };
    let pending = file(&common, &expected);
    let newer = file(&common, &request());
    let receipts = folder("the-old-unmount-receipt");
    let mut answer = receipt(NONCE, MountOperation::Unmount);
    answer.mount = None;
    receipts
        .publish(&answer)
        .expect("the old request was answered");
    let result = runtime().block_on(wait_for_recorded_answer(
        &receipts,
        &expected,
        Duration::ZERO,
        Some(pending),
    ));
    assert_eq!(result, Ok(answer));
    let records = UnansweredRequests::in_the_common_dir(&common);
    let (_, entry) = records
        .the_entries()
        .pop()
        .expect("the reversal still waits");
    assert_eq!(entry.operation, MountOperation::Mount);
    newer.answered();
    assert!(!records.stands());
}

#[test]
fn a_refused_record_does_not_redirect_an_existing_wait() {
    let common = fixture("a-refused-recovery-record");
    let requests = common.join("zfs-unanswered-requests");
    std::fs::write(&requests, b"occupied").expect("a file blocks the folder");
    let expected = request();
    let intent = MountIntent {
        operation: expected.operation,
        nonce: expected.nonce.clone(),
    };
    let pending = RecordedWait::for_intent(&common, CLONE, expected.dataset, &intent);
    assert!(pending.is_none());
    let receipts = folder("answer-after-a-record-refusal");
    let answer = receipt(NONCE, expected.operation);
    receipts
        .publish(&answer)
        .expect("the handler can still answer");
    let result = runtime().block_on(wait_for_recorded_answer(
        &receipts,
        &expected,
        Duration::ZERO,
        pending,
    ));
    assert_eq!(result, Ok(answer));
    assert_eq!(
        std::fs::read(requests).expect("the obstruction remains"),
        b"occupied"
    );
}
