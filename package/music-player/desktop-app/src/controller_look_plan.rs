//! What a walk changes in the shown list.

/// Import the set the two lists are compared through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::HashSet;
/// Import the path type of a track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///     `plan_of_a_look` compares what a walk found with the list that is shown:
///     which runs of rows leave and which paths join.
///     `&[PathBuf]` lends a read-only view of a list,
///     without copying it.
///     `std::ops::Range<usize>` is the half-open span `[start, end)` of positions.
/// Why:
///     It goes through the whole list,
///     so the look's own thread does it and the controller only applies the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planOfALook(old: readonly string[], fresh: readonly string[], unanswered: readonly string[]): Plan
/// ```
pub(crate) fn plan_of_a_look(
    old: &[PathBuf],
    fresh: &[PathBuf],
    unanswered: &[PathBuf],
) -> crate::change_plan::Plan {
    // The comparison passes over both lists, so a test sees on which thread it happens.
    crate::walked::note(old.len() + fresh.len());
    let old_set: HashSet<&PathBuf> = old.iter().collect();
    let fresh_set: HashSet<&PathBuf> = fresh.iter().collect();
    let mut added: Vec<PathBuf> = Vec::new();
    for path in fresh {
        if !old_set.contains(path) {
            added.push(path.clone());
        }
    }
    let silent = monochromatic_drive_answer::SilentPlaces::among(unanswered);
    let mut removed: Vec<std::ops::Range<usize>> = Vec::new();
    let mut run_start: Option<usize> = None;
    for (index, path) in old.iter().enumerate() {
        // A track leaves only when the walk did not find it and could ask about it.
        let gone: bool = !fresh_set.contains(path)
            && !silent.cover(path);
        match (gone, run_start) {
            (true, None) => run_start = Some(index),
            (false, Some(start)) => {
                removed.push(start..index);
                run_start = None;
            }
            _ => {}
        }
    }
    if let Some(start) = run_start {
        removed.push(start..old.len());
    }
    return crate::change_plan::Plan {
        removed,
        added,
        touched: Vec::new(),
    };
}
