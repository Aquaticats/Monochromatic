//! What:
//!  The object names whose bytes a final-newline pass has already judged canonical,
//!  remembered for the process,
//!  so a later pass over the same objects reads no bytes.
//! Why:
//!  A commit runs one content pass before it lands and one gate pass over the commit it landed
//!  (`policy_trigger.rs`,
//!  `PreForward` and `PostCommit`),
//!  and both judge the same files:
//! the page of 2026-12-03 measured the second pass over 20,000 changed files at 1,155 ms,
//!  where the bytes it read were the ones the first pass had already read.
//!  An object name always denotes the same bytes
//!  (`candidate_reader.rs`),
//!  and whether those bytes end with one LF is a function of the bytes alone,
//!  so a name the first pass judged canonical answers the second pass with no read at all.
//!  Only a verdict of canonical is remembered:
//!  a file the pass found wanting is read again by every pass that judges it,
//!  because a correction between the passes changes which object the commit holds.
//!  The set is bounded,
//!  and a set past its bound is emptied rather than grown,
//!  so a long-lived service process never accumulates the names of every commit it served.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const judged = new Set<ObjectId>(); if (judged.has(oid)) continue; const bytes = await content.bytes(c); if (canonical(bytes)) judged.add(oid);
//! ```

/// The object name whose bytes a pass has already judged canonical.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::ObjectId;
/// `HashSet<T>` answers whether a name was judged before,
/// without keeping an order.
use std::collections::HashSet;
/// `Mutex<T>` is the lock one pass takes while another runs,
/// and `PoisonError::into_inner` reads it after a panicking holder left it;
/// `LazyLock<T>` builds the set on the first pass that asks,
/// which a set of names cannot do in a static's own expression.
use std::sync::{
    LazyLock,
    Mutex,
};

/// The most object names this remembers.
///  It is the count of files the issue's own shape names at twice its size,
///  so a pass of that shape is remembered whole and a longer one starts again;
///  a set that reached the bound is emptied,
///  which costs reads and never an answer.
const MAX_REMEMBERED_OBJECTS: usize = 40_000;

/// What:
///  The empty set of judged names,
///  which the static below builds on the first pass that asks.
/// Why:
///   A set of names cannot be built in a static's own expression,
///  and a named function stands where a closure would otherwise stand.
/// Lock kept:
///  this is the one lock this file holds,
///  through the static below it:
///  one set of object names that a content pass adds to and the gate over a landed commit reads,
///  held for one insert or one lookup and nothing else,
///  and the bytes a name stands for are a function of the name,
///  so no reader can see a half-changed answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const emptyJudged = () => new Set<string>();
/// ```
fn empty_judged() -> Mutex<HashSet<String>> {
    return Mutex::new(HashSet::new());
}

/// The names this process has judged canonical since the set was last emptied,
/// behind the one lock `empty_judged` names.
static JUDGED_CANONICAL: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(empty_judged);

/// What:
///  Whether a pass has already judged this object's bytes canonical.
/// Why:
///  A name that was judged answers for every later pass,
///  and the name denotes the same bytes in every repository the process serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judged = (oid: ObjectId): boolean => JUDGED_CANONICAL.has(oid.asStr());
/// ```
pub(crate) fn is_judged_canonical(object: &ObjectId) -> bool {
    // A poisoned lock still holds a set of names, so the inner value is read rather than the panic retaken.
    let judged: std::sync::MutexGuard<'_, HashSet<String>> = JUDGED_CANONICAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    return judged.contains(object.as_str());
}

/// What:
///  Remember that this object's bytes are canonical.
/// Why:
///  The next pass over the same object then reads nothing,
///  and a set past its bound starts again instead of growing with every commit the process served.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const note = (oid: ObjectId): void => { if (JUDGED_CANONICAL.size >= MAX) JUDGED_CANONICAL.clear(); JUDGED_CANONICAL.add(oid.asStr()); };
/// ```
pub(crate) fn note_a_canonical_object(object: &ObjectId) {
    let mut judged: std::sync::MutexGuard<'_, HashSet<String>> = JUDGED_CANONICAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if judged.len() >= MAX_REMEMBERED_OBJECTS {
        judged.clear();
    }
    judged.insert(String::from(object.as_str()));
}

/// What:
///  Forget every name judged so far.
/// Why:
///  A control that counts two passes starts from an empty set rather than from another control's figure.
#[cfg(test)]
pub(crate) fn forget_every_judged_object() {
    let mut judged: std::sync::MutexGuard<'_, HashSet<String>> = JUDGED_CANONICAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    judged.clear();
}
