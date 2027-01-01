//! What:
//!     Shows which scopes of Google's aggregated list count as read.
//! Why:
//!     A zone that was not read must never be listed as one without machines.

/// Import the JSON literal macro.
/// What:
///     `json!` writes one value as it arrives from Google.
/// Why:
///     The scopes are written as Google sends them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an object literal.
/// ```
use serde_json::json;

/// Import the question under test.
/// What:
///     `is_left_unread` reads one scope's warning.
/// Why:
///     It decides whether each zone is asked instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isLeftUnread } from './gcloud-instances-aggregated.ts';
/// ```
use super::is_left_unread;

/// A scope with machines and a scope Google calls empty are read.
/// What:
///     Neither a list nor the warning `NO_RESULTS_ON_PAGE` leaves a scope unread.
/// Why:
///     Otherwise every listing would ask each zone again.
#[test]
fn a_scope_with_machines_or_called_empty_is_read() {
    assert!(!is_left_unread(
        &json!({"instances": [{"name": "mvm-dev"}]})
    ));
    assert!(!is_left_unread(
        &json!({"warning": {"code": "NO_RESULTS_ON_PAGE", "message": "There are no results"}})
    ));
}

/// A scope with any other warning is not read,
/// also when it lists machines beside it.
/// What:
///     `UNREACHABLE`,
///     a warning nobody knows yet and one without a code all count.
/// Why:
///     The machines missing from it would go on standing unseen.
#[test]
fn a_scope_with_another_warning_is_left_unread() {
    assert!(is_left_unread(&json!({"warning": {"code": "UNREACHABLE"}})));
    assert!(is_left_unread(
        &json!({"instances": [{"name": "mvm-dev"}], "warning": {"code": "PARTIAL_SUCCESS"}})
    ));
    assert!(is_left_unread(&json!({"warning": {"message": "no code"}})));
}
