//! What:
//!     Building the error a failed firewall batch returns when taking back its steps also fails.
//! Why:
//!     The caller must keep the first Windows error and hear which rules Windows still holds changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rollbackFailure(first: AccessError, leftAdded: FirewallRule[], leftRemoved: FirewallRule[]): AccessError
//! ```

/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     The first Windows failure stays the returned error when taking back succeeds,
///     and is extended with the leftover rules when it does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::firewall_rule::FirewallRule` is the plain rule Windows stores.
/// Why:
///     Leftover rules are named by their plain rule values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::FirewallRule;

/// What:
///     `rollback_failure` returns the first failure unchanged when nothing stayed changed,
///     or names the added and removed rules Windows still holds changed.
/// Why:
///     A person told nothing was changed must not later find half the batch still applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rollbackFailure(first: AccessError, leftAdded: FirewallRule[], leftRemoved: FirewallRule[]): AccessError
/// ```
pub(crate) fn rollback_failure(
    first: AccessError,
    left_added: &[FirewallRule],
    left_removed: &[FirewallRule],
) -> AccessError {
    if left_added.is_empty() && left_removed.is_empty() {
        return first;
    }
    // `Vec::new()` starts an empty list of written leftover clauses.
    let mut clauses: Vec<String> = Vec::new();
    if !left_added.is_empty() {
        let names: Vec<String> = left_added
            .iter()
            .map(|rule| return rule.name.clone())
            .collect();
        clauses.push(format!("rules left added: {}", names.join(", ")));
    }
    if !left_removed.is_empty() {
        let names: Vec<String> = left_removed
            .iter()
            .map(|rule| return rule.name.clone())
            .collect();
        clauses.push(format!("rules left removed: {}", names.join(", ")));
    }
    // `format!` appends the leftover clauses after Windows' own message.
    let message: String = format!("{}; {}", first.message(), clauses.join("; "));
    let operation: String = first.operation().to_string();
    return match first.code() {
        Some(code) => AccessError::with_code(operation.as_str(), code, message),
        None => AccessError::new(operation.as_str(), message),
    };
}

/// What:
///     `mod tests` declares `src/firewall_rollback_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls check that the first error comes back unchanged without leftovers and that leftovers are named in the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `firewall_rollback_tests.rs` beside `firewall_rollback.rs`.
/// ```
#[cfg(test)]
#[path = "firewall_rollback_tests.rs"]
mod tests;
