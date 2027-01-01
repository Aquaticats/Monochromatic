//! What:
//! Check the decision to write the sweep nonce after a command has claimed a retry.
//! Why:
//! Receipts and new requests can arrive both before the helper starts and while it reads the device.
//! Only the instant of the decision is simulated.
//! The private files and receipts are real.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const written = retry(claim, () => { publishAnswer(); return write; });
//! assert(!written);
//! ```

use super::{
    answered_receipt, folders, waiting, EntryName, ReceiptsFolder, RequestEntry,
    RequestOutcome, UnansweredRequests,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    mount_request_wait::PROVISIONAL_MOUNT_REQUEST_DEADLINE,
    unanswered_requests_while_the_helper_runs::{NextAction, NudgeResult, retry_a_claim},
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
use std::time::{Duration, SystemTime};

/// A held claim is the helper's input.
/// The command's separate controls cover winning the link.
struct Retry {
    requests: UnansweredRequests,
    receipts: ReceiptsFolder,
    name: EntryName,
    claim: RequestEntry,
    written: SystemTime,
}

fn claimed(test: &str) -> Retry {
    let (requests, receipts, _) = folders(test);
    let claim = RequestEntry {
        outcome: RequestOutcome::Claimed,
        ..waiting()
    };
    let name = requests
        .record_the_request(&claim)
        .expect("the private claim stands");
    let written = instant_of_iso(&claim.written_at).expect("the time of the request");
    return Retry {
        requests,
        receipts,
        name,
        claim,
        written,
    };
}

impl Retry {
    fn run<Write: FnOnce() -> NudgeResult>(
        &self,
        now: SystemTime,
        read: impl FnOnce() -> NextAction<Write>,
    ) {
        retry_a_claim(
            &self.requests,
            &self.receipts,
            self.name,
            &self.claim,
            now,
            read,
        );
    }

    fn assert_outcome(
        &self,
        outcome: RequestOutcome,
    ) {
        let entry = RequestEntry {
            outcome,
            ..self.claim.clone()
        };
        assert_eq!(self.requests.the_entries(), vec![(self.name, entry)]);
    }
}

fn must_not_write() -> NudgeResult {
    panic!("a stale claim must not reach the property write");
}

fn must_not_read() -> NextAction<fn() -> NudgeResult> {
    panic!("a stale claim must not reach the device");
}

#[test]
fn an_answer_between_the_claim_and_the_device_check_saves_the_check() {
    let test = claimed("receipt-precedes-the-helper");
    test.receipts
        .publish(&answered_receipt())
        .expect("the handler answers");
    test.run(test.written, must_not_read);
    assert!(!test.requests.stands());
}

#[test]
fn an_answer_during_the_check_saves_the_write() {
    let test = claimed("receipt-arrives-while-the-helper-reads");
    test.run(test.written, || {
        test.receipts
            .publish(&answered_receipt())
            .expect("the handler answers");
        return NextAction::Write(must_not_write);
    });
    assert!(!test.requests.stands());
}

#[test]
fn a_superseded_helper_neither_opens_the_device_nor_nudges_another_request() {
    let test = claimed("request-replaced-during-the-device-check");
    let next = waiting();
    test.run(test.written, || {
        let _later = test
            .requests
            .record_the_request(&next)
            .expect("a later wait");
        return NextAction::Write(must_not_write);
    });
    test.run(test.written, must_not_read);
    let entries = test.requests.the_entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].1, next);
}

#[test]
fn an_absent_or_superseded_intent_cannot_end_a_wait_during_its_commit_window() {
    let test = claimed("intent-transaction-group-still-pending");
    let deadline = test.written + PROVISIONAL_MOUNT_REQUEST_DEADLINE;
    let tick = Duration::from_nanos(1);
    for now in [test.written - tick, test.written, deadline] {
        test.run(now, || {
            return NextAction::<fn() -> NudgeResult>::NoMatchingIntent;
        });
        test.assert_outcome(RequestOutcome::Claimed);
    }
    test.run(deadline + tick, || {
        return NextAction::<fn() -> NudgeResult>::NoMatchingIntent;
    });
    assert!(!test.requests.stands());
}

#[test]
fn a_device_or_gate_refusal_stays_retryable_for_the_next_gap() {
    for (label, action, expected) in [
        (
            "gate-denied",
            NextAction::<fn() -> NudgeResult>::RefusedGate,
            RequestOutcome::RefusedGate,
        ),
        (
            "device-denied",
            NextAction::RefusedDevice,
            RequestOutcome::RefusedDevice,
        ),
    ] {
        let test = claimed(label);
        test.run(test.written, || return action);
        test.assert_outcome(expected);
    }
}

#[test]
fn only_a_write_that_establishes_the_clone_is_gone_retires_the_attempt() {
    for (label, result, expected) in [
        (
            "nudge-delivered",
            NudgeResult::Written,
            Some(RequestOutcome::Nudged),
        ),
        (
            "nudge-refused",
            NudgeResult::Refused,
            Some(RequestOutcome::RefusedDevice),
        ),
        ("nudge-clone-gone", NudgeResult::CloneGone, None),
    ] {
        let test = claimed(label);
        test.run(test.written, || return NextAction::Write(|| return result));
        if let Some(outcome) = expected {
            test.assert_outcome(outcome);
        } else {
            assert!(!test.requests.stands());
        }
    }
}
