//! What:
//!     Turning one confirmed change into the service requests it needs and sending them in order.
//! Why:
//!     The raised part and an already raised prompt use this one sender and progress filter.

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_service_messages::Request;

/// What:
///     `confirmed_changes` turns one confirmed change into the service requests it needs.
/// Why:
///     The raised part sends exactly the confirmed values,
///     with the open-port blocking rule deleted beside the port answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmedChanges(change: ConfirmedChange): Request[]
/// ```
pub(crate) fn confirmed_changes(
    change: &ConfirmedChange,
    changed: &mut Vec<Request>,
) {
    // `match` builds the ordered request list for each change kind.
    match change {
        ConfirmedChange::PutAnswer {
            seen,
            answer,
        } => {
            changed.push(Request::PutAnswer {
                seen: seen.clone(),
                answer: answer.clone(),
            });
        }
        ConfirmedChange::DeleteAnswer {
            seen,
        } => {
            changed.push(Request::DeleteAnswer {
                seen: seen.clone(),
            });
        }
        ConfirmedChange::ChangeAnswer {
            seen,
            replacement,
        } => {
            changed.push(Request::ChangeAnswer {
                seen: seen.clone(),
                replacement: replacement.clone(),
            });
        }
        ConfirmedChange::OpenPort {
            seen,
            answer,
            blocking_rule,
        } => {
            if let Some(blocking) = blocking_rule {
                changed.push(Request::DeleteOtherRule {
                    seen: Box::new(blocking.as_ref().clone()),
                });
            }
            changed.push(Request::OpenPort {
                seen: seen.clone(),
                answer: answer.clone(),
            });
        }
        ConfirmedChange::DeleteOtherRule {
            seen,
        } => {
            changed.push(Request::DeleteOtherRule {
                seen: Box::new(seen.clone()),
            });
        }
        ConfirmedChange::ChangeOtherRule {
            seen,
            replacement,
        } => {
            changed.push(Request::ChangeOtherRule {
                seen: Box::new(seen.clone()),
                replacement: Box::new(replacement.as_ref().clone()),
            });
        }
        ConfirmedChange::Undo => {
            // Undo now carries the typed moment and the change the person saw;
            // the command-side record for those is not wired in this tree yet.
            let now: i64 = wfwc_windows_access::now_unix_seconds().unwrap_or(0);
            changed.push(Request::Undo {
                asked_at_unix_seconds: now,
                seen_made_at_unix_seconds: 0,
            });
        }
    }
}

/// What:
///     `apply_confirmed_change` sends the confirmed change to the changing pipe in the right order.
/// Why:
///     The raised part and an already raised prompt both use this one request sender.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyConfirmedChange(change: ConfirmedChange): ChangeAnswer
/// ```
pub fn apply_confirmed_change(
    change: &ConfirmedChange,
    on_progress: &mut dyn FnMut(u32),
) -> ChangeAnswer {
    // `Vec::new()` starts the ordered service request list empty.
    let mut requests: Vec<Request> = Vec::new();
    confirmed_changes(change, &mut requests);
    // `Vec::new()` starts the per-request replies empty.
    let mut answers: Vec<ChangeAnswer> = Vec::new();
    let folder_change: bool = matches!(
        change,
        ConfirmedChange::PutAnswer {
            answer,
            ..
        } if matches!(answer.target, wfwc_rule_core::Target::Folder { .. })
    );
    let started = std::time::Instant::now();
    for request in &requests {
        let mut progress = |found: u32| {
            if folder_change && started.elapsed() >= std::time::Duration::from_secs(1) {
                on_progress(found);
            }
        };
        let answer: ChangeAnswer =
            crate::win::pipe_client::send_change_with_progress(request, &mut progress);
        if !matches!(answer, ChangeAnswer::Changed { .. } | ChangeAnswer::Undone) {
            return answer;
        }
        answers.push(answer);
    }
    // `answers.pop()` takes the last reply the service gave, which is the change's own answer.
    return match answers.pop() {
        Some(answer) => answer,
        None => ChangeAnswer::NoAnswer,
    };
}
