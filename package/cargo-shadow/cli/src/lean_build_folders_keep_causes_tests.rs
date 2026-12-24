//! What:
//! The control that the table of counted keep causes leaves none out.
//! Why:
//! The run prints a count for each cause in the table,
//! so a cause missing from it would keep folders that no line counts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('the counted keep causes leave none out', () => { ... })
//! ```

/// What:
///     `FolderKeepCause` is why a folder was kept and `FOLDER_KEEP_CAUSES` the table the run counts from.
/// Why:
///     The control walks every cause and compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderKeepCause, FOLDER_KEEP_CAUSES } from './lean_build_folders.ts'
/// ```
use super::{
    FOLDER_KEEP_CAUSES,
    FolderKeepCause,
};

/// What:
///     `fn after(cause) -> Option<FolderKeepCause>` is the cause counted after this one,
///     or nothing for the last.
///     `match` must name every variant,
///     so a new cause does not compile until it has a place here.
/// Why:
///     The table is a list written by hand,
///     which the compiler does not check against the variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const after: Record<FolderKeepCause, FolderKeepCause | undefined> = { ... }
/// ```
fn after(cause: FolderKeepCause) -> Option<FolderKeepCause> {
    return match cause {
        FolderKeepCause::WithinADay => Some(FolderKeepCause::BuildLockHeld),
        FolderKeepCause::BuildLockHeld => Some(FolderKeepCause::RunningProgram),
        FolderKeepCause::RunningProgram => Some(FolderKeepCause::Unreadable),
        FolderKeepCause::Unreadable => Some(FolderKeepCause::GoneBeforeJudged),
        FolderKeepCause::GoneBeforeJudged => Some(FolderKeepCause::ChangedSinceSurveyed),
        FolderKeepCause::ChangedSinceSurveyed => Some(FolderKeepCause::ProcessTableUnread),
        FolderKeepCause::ProcessTableUnread => Some(FolderKeepCause::Other),
        FolderKeepCause::Other => None,
    };
}

/// What:
///     `#[test]` marks a function the test runner calls.
///     Walking from the first cause gives the table,
///     entry for entry.
/// Why:
///     A cause left out,
///     or written twice,
///     differs from the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the counted keep causes leave none out', () => { ... })
/// ```
#[test]
fn the_counted_keep_causes_leave_none_out() {
    // What: `Vec::new()` is an empty growable list, `let mut` lets it change, and `while let Some(cause) = next` loops as long as
    // `next` holds a value, naming it `cause`.
    // Why: the walk ends at the cause with nothing after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let next = first; next !== undefined; next = after[next]) walked.push(next)
    // ```
    let mut walked: Vec<FolderKeepCause> = Vec::new();
    let mut next: Option<FolderKeepCause> = Some(FolderKeepCause::WithinADay);
    while let Some(cause) = next {
        walked.push(cause);
        next = after(cause);
    }
    // `Vec::from` copies the fixed array into a list, so the two compare.
    assert_eq!(walked, Vec::from(FOLDER_KEEP_CAUSES));
}
