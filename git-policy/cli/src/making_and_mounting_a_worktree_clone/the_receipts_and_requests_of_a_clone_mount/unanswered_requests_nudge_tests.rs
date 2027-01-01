//! What:
//!  Controls of the nudge:
//!  the gap that doubles and stops,
//!  the link that leaves one owner of one attempt,
//!  the outcome a helper records,
//!  and what a helper killed before it records leaves behind.
//! Why:
//!  The link is what makes a burst one nudge,
//!  and a helper that dies must leave the clone's trigger standing in the attempt under its claim,
//!  or a killed helper would cost the clone its recovery
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  test 16,
//!  and the record's choice 5 on what a killed helper leaves).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(claimTheNextAttempt(folder, entry)).toBeDefined();
//! expect(claimTheNextAttempt(folder, entry)).toBeUndefined(); // one link winner
//! ```

use super::{
    TheGaps,
    ask_for_a_nudge,
    claim_when_due,
    is_due,
    the_gap_before,
    the_gaps,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_names::EntryName;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_folder::{
    UnansweredRequests,
    this_account,
};
use std::path::PathBuf;
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  How long a control waits for a helper of its own it has just killed,
///  as a `Duration` (the sibling a reader might expect is a plain count of seconds,
///  `u64`).
/// Why:
///  The helper is a `sleep` this control started and ended,
///  so the wait presents no risk of its own,
///  and the bound only keeps a helper the kernel holds from holding the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CHILD_ENDS_WITHIN = 30_000; // ms
/// ```
const A_CHILD_ENDS_WITHIN: Duration = Duration::from_secs(30);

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

/// A folder of unanswered requests in a fixture of its own.
fn folder(name: &str) -> UnansweredRequests {
    let root: PathBuf = fixture(name);
    return UnansweredRequests::at(root.join("zfs-unanswered-requests"), this_account());
}

/// A shorter ceiling lets the doubling controls reach the cap in a few attempts.
const STATED: TheGaps = TheGaps {
    first: Duration::from_secs(1),
    longest: Duration::from_secs(8),
    wait_delay: Duration::from_secs(1),
};

/// Advance the test clock beyond the longest gap for the real file's modification time.
fn claim_the_next_attempt(
    folder: &UnansweredRequests,
    name: EntryName,
    entry: &RequestEntry,
) -> Option<EntryName> {
    let now = SystemTime::now() + STATED.longest;
    return claim_when_due(folder, name, entry, now, &STATED);
}

/// The command sees the retry's own clock even where the original intent is much older.
#[test]
fn the_modification_time_of_the_entry_starts_the_gap() {
    let requests = folder("an-old-intent-with-a-recent-retry");
    let entry = waiting();
    let observed = requests
        .record_the_request(&entry)
        .expect("the wait stands");
    let written = std::fs::metadata(requests.path().join(observed.file_name()))
        .expect("the waiting entry exists")
        .modified()
        .expect("the waiting entry records its write time");
    assert_eq!(
        claim_when_due(&requests, observed, &entry, written, &STATED),
        None
    );
    let due = written + STATED.first;
    assert!(claim_when_due(&requests, observed, &entry, due, &STATED).is_some());
}

/// The gap doubles from the first attempt and stops at the longest.
#[test]
fn the_gap_doubles_from_the_first_and_stops_at_the_longest() {
    let expected: Vec<u64> = vec![1, 2, 4, 8, 8, 8];
    let read: Vec<u64> = (1..=expected.len() as u32)
        .map(|attempt| return the_gap_before(attempt, &STATED).as_secs())
        .collect();
    assert_eq!(read, expected);
    assert_eq!(
        the_gap_before(u32::MAX, &STATED).as_secs(),
        8,
        "an attempt number no name reaches still stops at the longest gap"
    );
}

/// An attempt is due once its own gap has passed and not before.
#[test]
fn an_attempt_is_due_once_its_gap_has_passed() {
    let written: SystemTime = SystemTime::UNIX_EPOCH;
    let inside: SystemTime = written + Duration::from_millis(999);
    let at_the_gap: SystemTime = written + Duration::from_secs(1);
    assert!(!is_due(1, written, inside, &STATED));
    assert!(is_due(1, written, at_the_gap, &STATED));
    assert!(
        !is_due(2, written, at_the_gap, &STATED),
        "the second attempt waits twice the first gap"
    );
    assert!(
        is_due(9, written, written + Duration::from_secs(8), &STATED),
        "from the attempt that reaches the longest gap on, one nudge per longest gap"
    );
}

/// What:
/// The first and waiting delays cover the observed prompt replies.
/// The project chose a thirty-second cap on each unanswered request.
/// Why:
/// An absent test override must exercise the same schedule as the release.
/// See `doc/decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md`.
#[test]
fn the_ordinary_schedule_leaves_prompt_waits_alone_and_limits_later_retries() {
    let first = Duration::from_millis(250);
    let longest = Duration::from_secs(30);
    let expected = TheGaps {
        first,
        wait_delay: first,
        longest,
    };
    assert_eq!(the_gaps(), expected);
    let requests = folder("a-due-command-without-an-override");
    let entry = waiting();
    let name = requests
        .record_the_request(&entry)
        .expect("the wait stands");
    let file = std::fs::File::open(requests.path().join(name.file_name()))
        .expect("the waiting entry is readable");
    file.set_modified(SystemTime::UNIX_EPOCH)
        .expect("the first gap has elapsed");
    let mut sent = Vec::new();
    let claimed = ask_for_a_nudge(&requests, name, &entry, &mut |attempt, _claim| {
        sent.push(attempt);
    })
    .expect("an ordinary Git command claims a due request");
    assert_eq!(sent, [claimed.file_name()]);
}

/// The entry's timestamp belongs to the original wait.
/// A retry's own modification time starts the next gap.
#[test]
fn a_claim_preserves_the_age_of_the_original_wait() {
    let requests = folder("the-written-time-survives-a-retry");
    let entry = waiting();
    let observed = requests
        .record_the_request(&entry)
        .expect("the wait is recorded");
    let claim = claim_the_next_attempt(&requests, observed, &entry).expect("one claim wins");
    let (name, saved) = requests.the_entries().pop().expect("the claim is readable");
    assert_eq!(name, claim);
    assert_eq!(saved.outcome, RequestOutcome::Claimed);
    assert_eq!(saved.written_at, entry.written_at);
}

/// Two commands read the same due attempt before either starts writing.
/// One completes the claim before the other lists the names again.
#[test]
fn a_second_reader_of_the_same_due_attempt_cannot_claim_the_following_gap() {
    let requests = folder("one-nudge-for-two-readers");
    let observed = waiting();
    let first = requests
        .record_the_request(&observed)
        .expect("the waiting entry is published");
    let won = claim_the_next_attempt(&requests, first, &observed).expect("one claim wins");
    assert_eq!(claim_the_next_attempt(&requests, first, &observed), None);
    assert_eq!(requests.the_entries()[0].0, won);
}

/// An older reader may still be waiting to claim when a new intent replaces its nonce.
#[test]
fn an_obsolete_claim_cannot_cover_a_newer_waiting_request() {
    let requests = folder("an-obsolete-reader-and-a-new-intent");
    let observed = waiting();
    let first = requests
        .record_the_request(&observed)
        .expect("the waiting entry is published");
    let newer = RequestEntry {
        nonce: RequestNonce::fresh().expect("the next request has a fresh nonce"),
        ..observed.clone()
    };
    let current = requests
        .record_the_request(&newer)
        .expect("the new wait takes its own name");
    assert_eq!(claim_the_next_attempt(&requests, first, &observed), None);
    assert_eq!(requests.the_entries(), [(current, newer)]);
}

/// The first claim takes the number past the waiting entry,
/// and a later claim takes the number past the claim,
/// which is what spaces a clone's attempts by its gaps.
#[test]
fn the_first_claim_takes_the_number_past_the_waiting_entry() {
    let requests: UnansweredRequests = folder("nudge-numbers");
    let original: EntryName = requests
        .record_the_request(&waiting())
        .expect("the control plants the waiting entry");
    let first = claim_the_next_attempt(&requests, original, &waiting());
    let (observed, current) = requests
        .the_entries()
        .pop()
        .expect("the winning claim is readable");
    let second = claim_the_next_attempt(&requests, observed, &current);
    assert_eq!(
        first,
        Some(EntryName {
            guid: guid(),
            attempt: 2
        })
    );
    assert_eq!(
        second,
        Some(EntryName {
            guid: guid(),
            attempt: 3
        }),
        "a claim after a claim takes the number past the highest name present"
    );
}

/// One name has one link winner,
/// which is what makes a burst one nudge:
/// the writer that lost the link writes nothing more and prints nothing.
#[test]
fn one_name_has_one_link_winner() {
    let requests: UnansweredRequests = folder("nudge-one-name");
    let _waiting: EntryName = requests
        .record_the_request(&waiting())
        .expect("the control plants the waiting entry");
    let contested: EntryName = EntryName {
        guid: guid(),
        attempt: 2,
    };
    let claimed: RequestEntry = RequestEntry {
        outcome: RequestOutcome::Claimed,
        ..waiting()
    };
    assert!(
        matches!(
            requests.publish_a_new_attempt(contested, &claimed),
            Ok(true)
        ),
        "the first writer of a burst takes the name"
    );
    assert!(
        matches!(
            requests.publish_a_new_attempt(contested, &claimed),
            Ok(false)
        ),
        "the second writer of the same name lost the link, and a lost link is not a failure"
    );
    assert_eq!(
        requests.attempts_of(guid()),
        vec![1, 2],
        "the burst left one claim beside the attempt under it"
    );
}

/// What:
///  A helper killed before it records its outcome leaves the attempt it claimed
///  and the attempt under it,
///  the reader still takes the readable lower one,
///  and the next claim takes the number past both.
/// Why:
///  This is the record's choice 5 stated as a fact:
///  a killed helper leaves one extra file per gap until the request is answered,
///  and the clone's trigger survives it.
///  The killed process is a `sleep` the control owns,
///  standing in for a commit server that never records its result.
///  what the folder must show is the claim and the attempt under it,
///  whatever process failed to record.
#[test]
fn a_helper_killed_before_it_records_leaves_the_claim_and_the_attempt_under_it() {
    let requests: UnansweredRequests = folder("nudge-killed-helper");
    let under: EntryName = requests
        .record_the_request(&waiting())
        .expect("the control plants the waiting entry");
    let claim: EntryName =
        claim_the_next_attempt(&requests, under, &waiting()).expect("the claim wins");
    let mut helper: std::process::Command = std::process::Command::new("/usr/bin/sleep");
    helper.arg("60");
    let mut child: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut helper)
            .expect("the stand-in helper starts");
    child.kill().expect("the control kills the stand-in helper");
    let ended: std::process::ExitStatus =
        wait_within(child, A_CHILD_ENDS_WITHIN).expect("the stand-in helper ends");
    assert!(!ended.success(), "the stand-in died by a signal: {ended:?}");
    assert_eq!(
        requests.attempts_of(guid()),
        vec![under.attempt, claim.attempt],
        "the claim and the attempt under it stand, which is one extra file per gap"
    );
    let held: Vec<(EntryName, RequestEntry)> = requests.the_entries();
    assert_eq!(held.len(), 1, "one entry per clone is read");
    assert_eq!(
        held[0].0, claim,
        "the claim is readable, so it is the attempt the reader takes, and the clone's trigger survives the kill"
    );
    assert_eq!(held[0].1.outcome, RequestOutcome::Claimed);
    assert_eq!(
        held[0].1.nonce,
        waiting().nonce,
        "the attempt the reader takes names the request that still waits"
    );
    assert_ne!(held[0].0, under);
    let next: EntryName = claim_the_next_attempt(&requests, held[0].0, &held[0].1)
        .expect("the next claim takes a free name");
    assert_eq!(
        next.attempt, 3,
        "the next claim takes the number one past the highest name present"
    );
}

/// A killed helper may leave both a readable claim and an empty attempt.
/// The next result must be readable before either lower name goes.
#[test]
fn a_recorded_nudge_leaves_one_durable_result_with_the_original_request_time() {
    let requests = folder("record-a-nudge-after-an-empty-attempt");
    let original = waiting();
    let first = requests
        .record_the_request(&original)
        .expect("waiting request");
    let empty = EntryName {
        guid: first.guid,
        attempt: first.attempt + 1,
    };
    let held =
        std::fs::File::create_new(requests.path().join(empty.file_name())).expect("empty claim");
    held.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))
        .expect("private claim");
    let claim = claim_the_next_attempt(&requests, first, &original)
        .expect("claim beyond the empty attempt");
    let claimed = RequestEntry {
        outcome: RequestOutcome::Claimed,
        ..original.clone()
    };
    assert_eq!(
        requests.attempts_of(guid()),
        [first.attempt, empty.attempt, claim.attempt]
    );
    assert!(requests.record_the_nudge_result(claim, &claimed, RequestOutcome::Nudged));
    assert_eq!(requests.attempts_of(guid()), [claim.attempt]);
    let result = RequestEntry {
        outcome: RequestOutcome::Nudged,
        ..original
    };
    assert_eq!(requests.the_entries(), [(claim, result.clone())]);
    assert!(!requests.record_the_nudge_result(claim, &claimed, RequestOutcome::RefusedGate));
    assert_eq!(requests.the_entries(), [(claim, result)]);
}

/// The helper's promise covers its own attempt only.
/// A later retry wins even if the earlier helper finishes first.
#[test]
fn a_late_helper_leaves_a_new_claim_and_all_of_its_lower_attempts_untouched() {
    let requests = folder("an-older-helper-cannot-compete-with-a-newer-claim");
    let original = waiting();
    let first = requests
        .record_the_request(&original)
        .expect("waiting request");
    let old = claim_the_next_attempt(&requests, first, &original).expect("first helper");
    let claimed = RequestEntry {
        outcome: RequestOutcome::Claimed,
        ..original.clone()
    };
    let new = claim_the_next_attempt(&requests, old, &claimed).expect("later helper");
    assert!(!requests.record_the_nudge_result(old, &claimed, RequestOutcome::Nudged));
    assert_eq!(
        requests.attempts_of(guid()),
        [first.attempt, old.attempt, new.attempt]
    );
    assert_eq!(requests.the_entries(), [(new, claimed.clone())]);
    assert!(requests.record_the_nudge_result(new, &claimed, RequestOutcome::RefusedDevice));
    assert_eq!(requests.attempts_of(guid()), [new.attempt]);
    let refused = RequestEntry {
        outcome: RequestOutcome::RefusedDevice,
        ..original
    };
    assert_eq!(requests.the_entries(), [(new, refused)]);
}

/// Replacing a request can reuse every number in a folder that was removed and made again.
/// The nonce is part of the claim even when both helpers have the same name.
#[test]
fn a_late_helper_cannot_replace_the_same_attempt_number_of_another_request() {
    let requests = folder("a-nudge-under-another-waits-number");
    let original = waiting();
    let first = requests
        .record_the_request(&original)
        .expect("waiting request");
    let old = claim_the_next_attempt(&requests, first, &original).expect("first helper");
    let stale = RequestEntry {
        outcome: RequestOutcome::Claimed,
        ..original.clone()
    };
    requests.remove_answered(&original);
    assert!(!requests.record_the_nudge_result(old, &stale, RequestOutcome::Nudged));
    assert!(!requests.stands());
    let later = RequestEntry {
        nonce: RequestNonce::fresh().expect("fresh request"),
        ..original
    };
    let start = requests.record_the_request(&later).expect("new wait");
    let new = claim_the_next_attempt(&requests, start, &later).expect("new helper");
    assert_eq!(old, new);
    assert!(!requests.record_the_nudge_result(old, &stale, RequestOutcome::RefusedDevice));
    assert_eq!(requests.attempts_of(guid()), [start.attempt, new.attempt]);
    let current = RequestEntry {
        outcome: RequestOutcome::Claimed,
        ..later
    };
    assert_eq!(requests.the_entries(), [(new, current)]);
}

/// A common directory the wrapper cannot write in stops the command there:
/// no staging write,
/// no link,
/// no claim,
/// and no line.
#[test]
fn a_common_directory_the_command_cannot_write_in_claims_nothing() {
    let requests: UnansweredRequests = folder("nudge-read-only");
    let observed = requests
        .record_the_request(&waiting())
        .expect("the control records the wait");
    let _closed = std::fs::set_permissions(
        requests.path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o500),
    );
    assert_eq!(
        claim_the_next_attempt(&requests, observed, &waiting()),
        None,
        "a claim that cannot be written is no claim and no line"
    );
    std::fs::set_permissions(
        requests.path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("the control opens the folder again for the fixture's removal");
}

#[test]
fn the_command_offers_the_published_claim_once_and_a_lost_handoff_is_retryable() {
    let requests = folder("the-command-hands-a-claim-to-the-server");
    let entry = waiting();
    let name = requests
        .record_the_request(&entry)
        .expect("the wait stands");
    let now = SystemTime::now() + STATED.longest;
    let mut messages = Vec::new();
    let winner = super::claim_and_offer(
        &requests,
        name,
        &entry,
        now,
        &STATED,
        &mut |attempt, claim| {
            let (held, current) = requests
                .the_entries()
                .pop()
                .expect("the claim must precede the message");
            assert_eq!(current.outcome, RequestOutcome::Claimed);
            assert_eq!(held.file_name(), attempt);
            assert_eq!(current.text(), claim);
            messages.push((attempt, claim));
        },
    )
    .expect("a due request wins one link");
    assert_eq!(messages.len(), 1);
    assert!(
        super::claim_and_offer(&requests, name, &entry, now, &STATED, &mut |_, _| panic!(
            "a lost link cannot send"
        ))
        .is_none()
    );
    let (latest, claim) = requests
        .the_entries()
        .pop()
        .expect("a lost message keeps its retry");
    assert_eq!(latest, winner);
    assert!(
        super::claim_and_offer(
            &requests,
            latest,
            &claim,
            now + STATED.longest,
            &STATED,
            &mut |attempt, text| messages.push((attempt, text))
        )
        .is_some()
    );
    assert_eq!(messages.len(), 2);
    assert_ne!(messages[0].0, messages[1].0);
    assert_eq!(messages[0].1, messages[1].1);
}
