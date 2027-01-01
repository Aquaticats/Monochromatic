//! What:
//!  One attempt region of a destruction plan,
//!  read into one line per attempt:
//!  its seven pieces,
//!  the named snapshot,
//!  its declared count,
//!  and the two order rules.
//! Why:
//!  The line is last-named and holds a snapshot name that may carry the space the kernel's charset allows,
//!  so the seventh piece is read to the end of the line and never split again
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The grammar" and "Every transition,
//! and the rule that allows it").
//!  A gap in one name's numbers is not an error:
//!  it is the trace of a write that was lost before it landed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const attempts = parseAttempts(region, count, cloneDataset);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::canonical_decimal::parse_canonical_u64;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_bounds::NUMBER_MAXIMUM_DIGITS;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_lines::take_line;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_name::{
    is_a_snapshot_of,
    is_snapshot_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    PlanAttempt,
    PlanSnapshot,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_refusal::{
    PlanRefusal,
    PlanRefusalCause,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    ATTEMPT_KEY,
    ATTEMPT_NAME_KEY,
    NO_ERRNO,
    SNAPSHOT_KIND,
    SnapshotOutcome,
};

/// What:
///  One attempt line,
///  its seven pieces and its named snapshot.
/// Why:
///  The name is last,
///  so the line is split into seven pieces and the seventh is read to the end of the line,
///  whatever a snapshot's name holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [kind, attempt, outcome, guid, createtxg, errno, name] = line.split(' ', 7);
/// ```
fn parse_attempt(
    line: &str,
    clone_dataset: &str,
) -> Result<PlanAttempt, PlanRefusal> {
    let Some(after_key) = line.strip_prefix(ATTEMPT_KEY) else {
        return Err(PlanRefusal::at(
            PlanRefusalCause::NotCanonical,
            "line",
            line,
        ));
    };
    let Some(words) = after_key.strip_prefix('=') else {
        return Err(PlanRefusal::at(
            PlanRefusalCause::NotCanonical,
            "line",
            line,
        ));
    };
    let mut pieces = words.splitn(7, ' ');
    let Some(kind) = pieces.next() else {
        return Err(PlanRefusal::at(
            PlanRefusalCause::WrongAttemptKind,
            "tuple",
            line,
        ));
    };
    if kind != SNAPSHOT_KIND {
        return Err(PlanRefusal::at(
            PlanRefusalCause::WrongAttemptKind,
            "tuple",
            kind,
        ));
    }
    let attempt_text: &str = a_piece(&mut pieces, "attempt", line)?;
    let outcome_text: &str = a_piece(&mut pieces, "outcome", line)?;
    let guid_text: &str = a_piece(&mut pieces, "guid", line)?;
    let createtxg_text: &str = a_piece(&mut pieces, "createtxg", line)?;
    let errno_text: &str = a_piece(&mut pieces, "errno", line)?;
    let named: &str = a_piece(&mut pieces, ATTEMPT_NAME_KEY, line)?;
    let attempt: u64 = a_plan_number(attempt_text, "attempt")?;
    let outcome: SnapshotOutcome = an_outcome_of(outcome_text)?;
    let guid: DatasetGuid = a_guid_of(guid_text)?;
    let createtxg: u64 = a_plan_number(createtxg_text, "createtxg")?;
    let errno: Option<u32> = match (outcome, errno_text) {
        (SnapshotOutcome::Refused, NO_ERRNO) => {
            return Err(PlanRefusal::at(
                PlanRefusalCause::MissingErrno,
                "errno",
                errno_text,
            ));
        }
        (SnapshotOutcome::Refused, digits) => Some(an_errno_of(digits)?),
        (_, NO_ERRNO) => None,
        (_, digits) => {
            return Err(PlanRefusal::at(
                PlanRefusalCause::ErrnoOnAnotherLine,
                "errno",
                digits,
            ));
        }
    };
    let Some(name) = named
        .strip_prefix(ATTEMPT_NAME_KEY)
        .and_then(after_the_equals)
    else {
        return Err(PlanRefusal::at(
            PlanRefusalCause::NotCanonical,
            ATTEMPT_NAME_KEY,
            named,
        ));
    };
    if !is_snapshot_name(name) || !is_a_snapshot_of(clone_dataset, name) {
        return Err(PlanRefusal::at(
            PlanRefusalCause::ForeignName,
            ATTEMPT_NAME_KEY,
            name,
        ));
    }
    return Ok(PlanAttempt {
        snapshot: PlanSnapshot {
            name: String::from(name),
            guid,
            createtxg,
        },
        attempt,
        outcome,
        errno,
    });
}

/// What:
///  Every attempt line of one region,
///  in the grammar's order and with its declared count.
/// Why:
///  The declared count is what refuses a record that ends early,
///  and the order rules are what let a later reader act on the highest line per name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempts = parseAttempts(bytes, count, cloneDataset);
/// ```
type TheAttemptPieces<'a> = std::str::SplitN<'a, char>;

fn a_piece<'a>(
    pieces: &mut TheAttemptPieces<'a>,
    field: &str,
    line: &str,
) -> Result<&'a str, PlanRefusal> {
    return match pieces.next() {
        Some(piece) => Ok(piece),
        None => Err(PlanRefusal::at(PlanRefusalCause::NotCanonical, field, line)),
    };
}

fn a_plan_number(
    text: &str,
    field: &str,
) -> Result<u64, PlanRefusal> {
    return match parse_canonical_u64(text, NUMBER_MAXIMUM_DIGITS) {
        Some(number) => Ok(number),
        None => Err(PlanRefusal::at(PlanRefusalCause::NotCanonical, field, text)),
    };
}

fn an_outcome_of(text: &str) -> Result<SnapshotOutcome, PlanRefusal> {
    return match SnapshotOutcome::parse(text) {
        Some(outcome) => Ok(outcome),
        None => Err(PlanRefusal::at(
            PlanRefusalCause::UnknownOutcome,
            "outcome",
            text,
        )),
    };
}

fn a_guid_of(text: &str) -> Result<DatasetGuid, PlanRefusal> {
    return match DatasetGuid::parse(text) {
        Ok(guid) => Ok(guid),
        Err(_) => Err(PlanRefusal::at(
            PlanRefusalCause::NotCanonical,
            "guid",
            text,
        )),
    };
}

fn an_errno_of(text: &str) -> Result<u32, PlanRefusal> {
    let number: u64 = a_plan_number(text, "errno")?;
    return match u32::try_from(number) {
        Ok(errno) => Ok(errno),
        Err(_) => Err(PlanRefusal::at(
            PlanRefusalCause::NotCanonical,
            "errno",
            text,
        )),
    };
}

fn after_the_equals(text: &str) -> Option<&str> {
    return text.strip_prefix('=');
}

fn the_attempt_lines_text(region: &[u8]) -> Result<&str, PlanRefusal> {
    return match std::str::from_utf8(region) {
        Ok(text) => Ok(text),
        Err(_) => Err(PlanRefusal::at(
            PlanRefusalCause::NotCanonical,
            "attempt line",
            "bytes that are not text",
        )),
    };
}

pub fn parse_attempts(
    region: &[u8],
    count: u64,
    clone_dataset: &str,
) -> Result<Vec<PlanAttempt>, PlanRefusal> {
    let text: &str = the_attempt_lines_text(region)?;
    let mut left: &str = text;
    let mut attempts: Vec<PlanAttempt> = Vec::new();
    while !left.is_empty() {
        let line: &str = take_line(&mut left, PlanRefusalCause::MissingAttemptLines)?;
        let parsed: PlanAttempt = parse_attempt(line, clone_dataset)?;
        refuse_a_broken_order(&attempts, &parsed)?;
        attempts.push(parsed);
    }
    if attempts.len() as u64 != count {
        return Err(PlanRefusal::at(
            PlanRefusalCause::CountDisagrees,
            "attempts",
            count.to_string(),
        ));
    }
    return Ok(attempts);
}

/// Whether one new line keeps the order and the merge rule the earlier lines established.
fn refuse_a_broken_order(
    earlier: &[PlanAttempt],
    next: &PlanAttempt,
) -> Result<(), PlanRefusal> {
    let Some(last) = earlier.last() else {
        return Ok(());
    };
    let order = last
        .snapshot
        .name
        .cmp(&next.snapshot.name)
        .then(last.attempt.cmp(&next.attempt));
    if order == std::cmp::Ordering::Greater {
        return Err(PlanRefusal::at(
            PlanRefusalCause::AttemptsOutOfOrder,
            ATTEMPT_NAME_KEY,
            next.snapshot.name.clone(),
        ));
    }
    if order == std::cmp::Ordering::Equal {
        return Err(PlanRefusal::at(
            PlanRefusalCause::DuplicateAttempt,
            ATTEMPT_NAME_KEY,
            next.snapshot.name.clone(),
        ));
    }
    let mut closed: bool = false;
    for line in earlier {
        if line.snapshot.name == next.snapshot.name && line.outcome == SnapshotOutcome::Destroyed {
            closed = true;
        }
    }
    if closed {
        return Err(PlanRefusal::at(
            PlanRefusalCause::DestroyedHistoryReopened,
            ATTEMPT_NAME_KEY,
            next.snapshot.name.clone(),
        ));
    }
    return Ok(());
}
