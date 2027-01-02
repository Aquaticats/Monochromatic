//! What:
//!  The events of a settled commit with the fix summary the policies' corrections earned.
//! Why:
//!  The summary appears only after some pass changed candidate bytes,
//! and a normalization that removed every change always reports it.
//! The conclusion that once landed the commit itself (hook dispatcher,
//! native preparation in the shadow,
//! the landing loop) is gone:
//! the resident service is the only writer of a commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! return withChangedFixSummary({ result: pass, trigger: 'pre-forward', passes, changedPaths });
//! ```

use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
/// What:
///  The conclusion a commit command makes,
///  which says whether a merge or cherry-pick stays open.
/// Why:
///  The preparation asks this one rule what state the landing must remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Conclusion } from './transaction_journal.ts';
/// ```
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::Conclusion;

/// What:
///  The conclusion state a commit of named paths leaves for the landing to remove,
///  or nothing.
/// Why:
///  Only a named commit over a merge or cherry-pick leaves that operation in progress.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leavesOpen = (named: boolean, conclusion: Conclusion) => named && (conclusion === 'merge' || conclusion === 'cherry-pick') ? conclusion : undefined;
/// ```
pub(crate) fn leaves_open_for(
    named: bool,
    conclusion: Conclusion,
) -> Option<Conclusion> {
    if named && matches!(conclusion, Conclusion::Merge | Conclusion::CherryPick) {
        return Some(conclusion);
    }
    return None;
}

/// What:
///  The settled pass's events with the fix summary the corrections earned.
/// Why:
///   The summary appears only after some pass changed candidate bytes,
/// naming each changed path once in byte order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withChangedFixSummary({ result: pass, trigger: 'pre-forward', passes, changedPaths });
/// ```
pub fn events_with_changed_summary(
    events: Vec<PolicyEvent>,
    passes: u64,
    changed_paths: &[Vec<u8>],
) -> Vec<PolicyEvent> {
    if passes == 0 {
        return events;
    }
    return events_with_summary(events, passes, changed_paths);
}

/// What:
///  The events with a fix summary appended whatever the pass count.
/// Why:
///   A normalization that removed every change always reports its summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withFixSummary({ result, trigger: 'pre-forward', passes, changedPaths });
/// ```
pub fn events_with_summary(
    mut events: Vec<PolicyEvent>,
    passes: u64,
    changed_paths: &[Vec<u8>],
) -> Vec<PolicyEvent> {
    let mut sorted: Vec<Vec<u8>> = changed_paths.to_vec();
    sorted.sort();
    let mut event_paths: Vec<crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath> = Vec::new();
    for path in &sorted {
        event_paths.push(crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath::from_git_bytes(
            path.as_slice(),
        ));
    }
    events.push(PolicyEvent::FixSummary {
        trigger: monochromatic_waits_logs_and_checksums::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger::PreForward,
        passes,
        changed_paths: event_paths,
    });
    return events;
}

/// Summary controls stay out of the release executable.
#[cfg(test)]
#[path = "commit_conclusion_tests.rs"]
mod tests;
