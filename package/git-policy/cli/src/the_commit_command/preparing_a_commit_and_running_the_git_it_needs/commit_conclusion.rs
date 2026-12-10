//! What:
//!  The events of a settled commit with the fix summary the policies' corrections earned.
//! Why:
//!  The summary appears only after some pass changed candidate bytes,
//! and a normalization that removed every change always
//!  reports it.
//! The conclusion that once landed the commit itself (hook dispatcher,
//! native preparation in the shadow,
//! the
//!  landing loop) is gone:
//! the resident service is the only writer of a commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! return withChangedFixSummary({ result: pass, trigger: 'pre-forward', passes, changedPaths });
//! ```

use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;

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
    let mut event_paths: Vec<crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath> = Vec::new();
    for path in &sorted {
        event_paths.push(crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath::from_git_bytes(
            path.as_slice(),
        ));
    }
    events.push(PolicyEvent::FixSummary {
        trigger: crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger::PreForward,
        passes,
        changed_paths: event_paths,
    });
    return events;
}

/// Summary controls stay out of the release executable.
#[cfg(test)]
#[path = "commit_conclusion_tests.rs"]
mod tests;
