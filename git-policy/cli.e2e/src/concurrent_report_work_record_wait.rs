//! What:
//!  Bounded waiting for push work records and branch movement.
//! Why:
//!  Scenario observations wait for a landing or a live service claim without waiting forever,
//!  and captured cases pin the return order and values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { waitForBranchMove, waitForPushRecord } from './work-record-fixture.ts';
//! ```

/// Import the record listing and branch-tip readers these waits poll.
/// What:
///     `push_record_names`,
/// `read_branch_tip`,
/// the repository paths and the timeout and poll constants are shared with the synchronous readers.
/// Why:
///     Both pushes and branch moves observe the same disposable repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushRecordNames, readBranchTip, RECORD_TIMEOUT_MS } from './work-record-fixture.ts';
/// ```
use crate::concurrent_report_work_record::{
    POLL_MILLISECONDS,
    RECORD_TIMEOUT_MS,
    STATES,
    WorkRecordRepository,
    push_record_names,
    read_branch_tip,
};

/// Import the standard bounded-wait clock and sleep primitives.
/// What:
///     `Duration`,
/// `Instant` and `std::thread::sleep` measure the deadline
///     and pause between polls.
/// Why:
///     Every wait has a deadline and never blocks indefinitely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now(); await setTimeout(POLL_MILLISECONDS);
/// ```
use std::{
    io,
    thread,
    time::{
        Duration,
        Instant,
    },
};

/// What:
///  How a push record wait observes settlement.
/// Why:
///  A client kill observes either a wrapper process or a live service claim,
///  while a commit landing waits for the client process alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { repository, running: { isSettled } } | { repository, until: 'claimed' }
/// ```
pub enum PushRecordObservation<'a> {
    /// A wrapper process whose settlement ends the wait.
    Running {
        /// Callback reporting whether that process settled.
        is_settled: &'a dyn Fn() -> bool,
    },
    /// A live service claim that ends when terminal work or a claim exists.
    UntilClaimed,
}

/// What:
///  Outcome of waiting for a push record or a settled observation.
/// Why:
///  Observation reports whether the record appeared,
///  the watched state settled first,
///  or the deadline passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'record' | 'settled' | 'timeout'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PushRecordWait {
    /// A matching push record or claim appeared.
    Record,
    /// The watched process or terminal service work settled first.
    Settled,
    /// The deadline passed before either outcome.
    Timeout,
}

/// Methods for reading a push wait's captured word.
impl PushRecordWait {
    /// What:
    ///  Return the lowercase word the TypeScript wait resolves with.
    /// Why:
    ///  Captured case outputs store `record`,
    ///  `settled` and `timeout`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome // 'record' | 'settled' | 'timeout'
    /// ```
    pub fn as_str(&self) -> &'static str {
        return match self {
            Self::Record => "record",
            Self::Settled => "settled",
            Self::Timeout => "timeout",
        };
    }
}

/// What:
///  Outcome of waiting for a branch to move off its starting commit.
/// Why:
///  A commit landing reports whether the branch moved,
///  the wrapper settled first,
///  or the deadline passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'moved' | 'settled' | 'timeout'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BranchMoveWait {
    /// The branch tip changed from its starting commit.
    Moved,
    /// The wrapper process settled before the tip changed.
    Settled,
    /// The deadline passed before either outcome.
    Timeout,
}

/// Methods for reading a branch-move wait's captured word.
impl BranchMoveWait {
    /// What:
    ///  Return the lowercase word the TypeScript wait resolves with.
    /// Why:
    ///  Captured case outputs store `moved`,
    ///  `settled` and `timeout`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome // 'moved' | 'settled' | 'timeout'
    /// ```
    pub fn as_str(&self) -> &'static str {
        return match self {
            Self::Moved => "moved",
            Self::Settled => "settled",
            Self::Timeout => "timeout",
        };
    }
}

/// What:
///  Wait for a current branch push record or landing with the shipped bounds.
/// Why:
///  Scenario runners use the recorded sixty-second timeout and one-millisecond poll pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForPushRecord(observation): Promise<'record' | 'settled' | 'timeout'>
/// ```
pub fn wait_for_push_record(
    repository: &WorkRecordRepository,
    observation: &PushRecordObservation,
) -> io::Result<PushRecordWait> {
    return wait_for_push_record_with(
        repository,
        observation,
        Duration::from_millis(RECORD_TIMEOUT_MS),
        Duration::from_millis(POLL_MILLISECONDS),
    );
}

/// What:
///  Wait for a push record with explicit timeout and poll bounds.
/// Why:
///  Tests exercise timeout without waiting sixty seconds and callers can supply the recorded bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForPushRecord with injected timeout and poll pause
/// ```
pub fn wait_for_push_record_with(
    repository: &WorkRecordRepository,
    observation: &PushRecordObservation,
    timeout: Duration,
    poll: Duration,
) -> io::Result<PushRecordWait> {
    let deadline: Instant = Instant::now() + timeout;
    let record_states: &[&str] = match observation {
        PushRecordObservation::Running {
            ..
        } => &STATES,
        PushRecordObservation::UntilClaimed => &["claimed"],
    };
    loop {
        let settled: bool = match observation {
            PushRecordObservation::Running {
                is_settled,
            } => is_settled(),
            PushRecordObservation::UntilClaimed => {
                let finished: Vec<String> =
                    push_record_names(repository, Some(&["done", "failed"]))?;
                !finished.is_empty()
            }
        };
        let found: Vec<String> = push_record_names(repository, Some(record_states))?;
        if !found.is_empty() {
            return Ok(PushRecordWait::Record);
        }
        if settled {
            return Ok(PushRecordWait::Settled);
        }
        let now: Instant = Instant::now();
        if now >= deadline {
            return Ok(PushRecordWait::Timeout);
        }
        let remaining: Duration = deadline.saturating_duration_since(now);
        thread::sleep(poll.min(remaining));
    }
}

/// What:
///  Wait for a branch tip to change off one commit with the shipped bounds.
/// Why:
///  Scenario runners use the recorded sixty-second timeout and one-millisecond poll pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForBranchMove({ repository, from, running }): Promise<'moved' | 'settled' | 'timeout'>
/// ```
pub fn wait_for_branch_move(
    repository: &WorkRecordRepository,
    from: &str,
    is_settled: &dyn Fn() -> bool,
) -> io::Result<BranchMoveWait> {
    return wait_for_branch_move_with(
        repository,
        from,
        is_settled,
        Duration::from_millis(RECORD_TIMEOUT_MS),
        Duration::from_millis(POLL_MILLISECONDS),
    );
}

/// What:
///  Wait for a branch tip to change with explicit timeout and poll bounds.
/// Why:
///  Tests exercise timeout without waiting sixty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForBranchMove with injected timeout and poll pause
/// ```
pub fn wait_for_branch_move_with(
    repository: &WorkRecordRepository,
    from: &str,
    is_settled: &dyn Fn() -> bool,
    timeout: Duration,
    poll: Duration,
) -> io::Result<BranchMoveWait> {
    let deadline: Instant = Instant::now() + timeout;
    loop {
        if read_branch_tip(repository)?.as_str() != from {
            return Ok(BranchMoveWait::Moved);
        }
        if is_settled() {
            return Ok(BranchMoveWait::Settled);
        }
        let now: Instant = Instant::now();
        if now >= deadline {
            return Ok(BranchMoveWait::Timeout);
        }
        let remaining: Duration = deadline.saturating_duration_since(now);
        thread::sleep(poll.min(remaining));
    }
}

/// What:
///  Unit controls for bounded push-record and branch-move waits.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_report_work_record_wait_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_report_work_record_wait_tests.rs"]
mod tests;
