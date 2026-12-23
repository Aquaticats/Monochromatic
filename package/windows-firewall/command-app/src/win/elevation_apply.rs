//! What:
//!     Turning one confirmed change into the service requests it needs and sending them in order.
//! Why:
//!     The raised part and an already raised prompt use this one sender and progress filter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyConfirmedChange(change: ConfirmedChange, onProgress: (found: number) => void): ChangeAnswer
//! ```

/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange }` are the confirmed change to send and
///     the service's answer to it.
/// Why:
///     The sender reads the change request and returns the service answer as these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange } from '../environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `wfwc_service_messages::Request` is one versioned service request value.
///     Its sibling is `Reply`,
///     which carries the service's answer back.
/// Why:
///     The sender turns one confirmed change into the ordered requests the service expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Request } from 'wfwc_service_messages';
/// ```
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
    // What:     `changed` is a mutable borrowed `Vec<Request>`; `.push(...)` appends one
    //           request to the end of that list.
    //           `match` reads the change variant and its fields.
    // Why:      Each change kind maps to one service request,
    //           and an open port over a blocking rule maps to the combined request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (change.kind) {
    //   case 'put-answer': changed.push({ kind: 'put-answer', seen: change.seen, answer: change.answer }); break;
    //   ...
    // }
    // ```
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
        ConfirmedChange::PutAnswerOverRules {
            seen,
            answer,
            blocking_rules,
        } => {
            changed.push(Request::PutAnswerOverRules {
                seen: seen.clone(),
                answer: answer.clone(),
                blocking_rules: blocking_rules.clone(),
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
                // `Request::OpenPortOverRule` opens the port and removes the blocking rule in one undoable change.
                // What:     `Box::new(...)` puts the owned rule on the heap and stores a single owner pointer;
                //           its siblings are `Rc` (shared single-threaded owner) and `Arc` (shared thread-safe owner).
                //           `.as_ref()` borrows the boxed rule and `.clone()` copies the rule it points to.
                // Why:      The request enum stays small because the rule is stored out of line,
                //           and the request owns its own copy of the rule.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // changed.push({ kind: 'open-port-over-rule', seen: seen.clone(), answer: answer.clone(), blockingRule: blocking.clone() });
                // ```
                changed.push(Request::OpenPortOverRule {
                    seen: seen.clone(),
                    answer: answer.clone(),
                    blocking_rule: Box::new(blocking.as_ref().clone()),
                });
            } else {
                changed.push(Request::OpenPort {
                    seen: seen.clone(),
                    answer: answer.clone(),
                });
            }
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
        ConfirmedChange::Undo {
            asked_at_unix_seconds,
            seen_made_at_unix_seconds,
        } => {
            // `Request::Undo` carries the typed moment and the change the person was shown.
            // What:     `*asked_at_unix_seconds` copies the number out of the borrowed field
            //           so the request owns its own value.
            // Why:      An undo request names both the moment it was asked and the shown change's moment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // changed.push({ kind: 'undo', askedAtUnixSeconds: askedAtUnixSeconds, seenMadeAtUnixSeconds: seenMadeAtUnixSeconds });
            // ```
            changed.push(Request::Undo {
                asked_at_unix_seconds: *asked_at_unix_seconds,
                seen_made_at_unix_seconds: *seen_made_at_unix_seconds,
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
    // `Vec::new()` starts the ordered service request list empty;
    // `&mut requests` lends it writable so `confirmed_changes` can fill it.
    let mut requests: Vec<Request> = Vec::new();
    confirmed_changes(change, &mut requests);
    // `Vec::new()` starts the per-request replies empty.
    let mut answers: Vec<ChangeAnswer> = Vec::new();
    // What:     `matches!` with an `if` guard is true only when the change puts a folder answer:
    //           the outer pattern binds `answer`, the inner `matches!` checks its target.
    // Why:      Only a folder change walks a folder and needs progress after a second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderChange: boolean = change.kind === 'put-answer' && change.answer.target.kind === 'folder';
    // ```
    let folder_change: bool = matches!(
        change,
        ConfirmedChange::PutAnswer {
            answer,
            ..
        } if matches!(answer.target, wfwc_rule_core::Target::Folder { .. })
    );
    let started = std::time::Instant::now();
    for request in &requests {
        // `|found: u32| { ... }` is a closure capturing `folder_change`, `started`
        // and `on_progress`; it forwards progress only once a folder walk has run a second.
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
    // `answers.pop()` takes the last reply off the end of the list and returns it as `Option`;
    // `None` becomes the no-answer kind.
    return match answers.pop() {
        Some(answer) => answer,
        None => ChangeAnswer::NoAnswer,
    };
}
