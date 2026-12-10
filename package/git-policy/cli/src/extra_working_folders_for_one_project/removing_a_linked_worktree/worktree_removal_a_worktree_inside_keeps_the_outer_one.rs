//! What:
//!  Whether another worktree this repository registers stands inside the one a removal names,
//!  the reading that finds those registrations,
//!  and the two sentences a person reads when one does.
//! Why:
//!   A removal of an outer worktree takes the checkout and the own Git directory of every worktree this repository
//!  registers inside it,
//!  so a nested worktree's tracked edit and its own record go with the outer one,
//!  and the owner's rule is that no removal destroys Git work
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
//!  "How far the protection of a worktree being removed reaches").
//!  Both landed routes ask this of the registrations they read as the destroy comes
//!  (`worktree_removal_second_look.rs` and `worktree_landed_removal_last_look.rs`),
//!  and a typed unforced removal asks the same list through this file,
//!  so one state has one answer in this crate and no second reading of a registration is written.
//!  The reading is those routes' own:
//!  `registrations_a_removal_takes` for the worktrees inside,
//!  which refuses rather than passing over a registration it cannot read.
//!  The sentences are written here too,
//!  beside the question that decides when one is said,
//!  so the three routes that keep such a worktree say the same words from one file.
//!  It is its own file because the question it answers is one question of its own:
//!  whether another worktree stands inside the one named,
//!  and because the words for that state are its answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const why = aWorktreeInsideKeepsTheOuterOne(commonDir, target); // the sentence, or undefined
//! ```

// What:     `use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{RegisteredWorktree, registrations_a_removal_takes};`
//           imports one registration of the repository and the reading of the registrations that name a worktree
//           inside a directory.
// Why:      the worktrees a removal takes are the repository's own registrations, so this file asks the reader the
//           landed routes already use rather than walking the `worktrees` folder a second way.
//
// In TS you'd write (pseudocode):
// ```ts
// import { registrationsARemovalTakes, type RegisteredWorktree } from './worktree_landed_registrations';
// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredWorktree,
    registrations_a_removal_takes,
};
// What:     `use std::path::Path;` imports the borrowed path type. Its owned sibling is `PathBuf`, which copies the path
//           instead of lending it.
// Why:      the common Git directory and the worktree the removal names are lent to this reading, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// How many worktrees a kept worktree's sentence names before it counts the rest.
/// Why:
///  A person decides about their own worktrees,
///  and a list longer than a few would bury the sentence they are named in.
///  Both sentences this file writes read this count,
///  so it stands once here rather than in either of them,
///  and it stays private because no other file reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_INSIDE = 2;
/// ```
const SHOWN_INSIDE: usize = 2;

/// What:
///  The other worktrees this repository registers whose checkout lies inside `worktree`,
///  which a removal of it would take with them.
/// Why:
///  A worktree can be added from inside another one,
/// and this repository's own agents do it:
///  the nested checkout is a directory of the outer worktree,
///  usually under an ignored name.
///  Removing the outer one took the nested worktree's files,
///  a modified tracked file and an untracked file among them,
///  and left its registration naming a path that is gone,
///  so `git worktree prune` could then delete the nested worktree's own record,
///  its reflog and the commits held in it
///  (a cross-vendor audit of `574063773d`,
///  finding F2).
///  The paths compared are the canonical ones Git's own registration names.
///  The sweep's early reading asks this of the registrations it already holds,
///  which is why it stands beside the sentences rather than inside one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreesInside(worktree, registered) // the registrations whose worktree starts with worktree
/// ```
pub(crate) fn worktrees_inside<'a>(
    worktree: &Path,
    registered: &'a [RegisteredWorktree],
) -> Vec<&'a RegisteredWorktree> {
    let mut inside: Vec<&RegisteredWorktree> = Vec::new();
    for other in registered {
        if other.worktree != worktree && other.worktree.starts_with(worktree) {
            inside.push(other);
        }
    }
    return inside;
}

/// What:
///  The paths of the worktrees found inside,
/// as the person reads them,
///  a few named and the rest counted.
/// Why:
///  A person decides about their own worktrees,
///  so the ones that keep this one are named,
///  and a list longer than a few would bury the sentence it sits in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesOf(inside) // '`a` and 2 more'
/// ```
fn names_of(inside: &[&RegisteredWorktree]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for other in inside.iter().take(SHOWN_INSIDE) {
        parts.push(format!("`{}`", other.worktree.display()));
    }
    let rest: usize = inside.len().saturating_sub(parts.len());
    if rest > 0 {
        parts.push(format!("and {rest} more"));
    }
    return parts.join(", ");
}

/// What:
///  Why a worktree that holds another registered worktree stays,
///  for the registrations a sweep read at its start,
///  named by their paths alone.
/// Why:
///  The sweep's early reading answers a person before the proof of cleanliness starts,
///  so a worktree that must be kept is named there in the same words the removal prints,
///  and a worktree whose `HEAD` says nothing of a branch is read the same way as one whose `HEAD` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nestedWorktreeReason(inside) // the sentence a kept parent prints
/// ```
pub(crate) fn nested_worktree_reason(inside: &[&RegisteredWorktree]) -> String {
    return format!(
        "another worktree this repository registers is inside it ({}), and a removal of this one would take that worktree's files and its own record with it",
        names_of(inside)
    );
}

/// What:
///  The same sentence for the registrations a removal read itself,
///  each named with the branch its `HEAD` has or saying that it has none.
/// Why:
///  A detached `HEAD` is a worktree state like any other,
///  and a person who reads which worktree stands in the way has to know that nothing there says which branch its
///  commits belong to:
///  the sweep's early reading names only the paths,
///  and the reading made inside the removal is the one that answers for the worktree a destroy would take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nestedWorktreeReasonOfEveryRegistration(inside) // 'another worktree ..., (`/a/b`, whose HEAD is on no branch)'
/// ```
pub(crate) fn nested_worktree_reason_of_every_registration(
    inside: &[&RegisteredWorktree]
) -> String {
    let mut parts: Vec<String> = Vec::new();
    for other in inside.iter().take(SHOWN_INSIDE) {
        parts.push(match other.branch.as_ref() {
            Some(branch) => format!("`{}`, on {branch}", other.worktree.display()),
            None => format!("`{}`, whose HEAD is on no branch", other.worktree.display()),
        });
    }
    let rest: usize = inside.len().saturating_sub(parts.len());
    if rest > 0 {
        parts.push(format!("and {rest} more"));
    }
    return format!(
        "another worktree this repository registers is inside it ({}), and a removal of this one would take that worktree's files and its own record with it",
        parts.join(", ")
    );
}

/// What:
///  Why a removal of `target` may not go on now,
///  or nothing when no worktree this repository registers stands inside it.
/// Why:
///   The registrations are the only list of worktrees a repository owns,
///  and the destroy deletes a nested worktree's files and its registration with the outer worktree:
///  a nested worktree's tracked edit,
///  and the record that names it,
///  are then gone with nothing to find them by.
///  A registration whose record cannot be read is the reason nothing is removed,
///  because it may name a worktree inside the one this removal takes,
///  and an answer of "nothing inside" would destroy it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWorktreeInsideKeepsTheOuterOne(commonDir: string, target: string): string | undefined;
/// ```
pub(crate) fn a_worktree_inside_keeps_the_outer_one(
    common_dir: &Path,
    target: &Path,
) -> Option<String> {
    // What:     the registrations whose worktree lies inside `target`, read once, or the reason they cannot be read.
    //           `match` takes a `Result` apart: the `Ok` arm is the list this call answered with, and the `Err` arm is
    //           the words a refused read is said in.
    // Why:      every registration inside the worktree is a worktree the destroy takes with it, and a read that failed
    //           may hide one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inside: RegisteredWorktree[];
    // try { inside = registrationsARemovalTakes(commonDir, target); } catch (reason) { return `... ${reason}`; }
    // ```
    let inside: Vec<RegisteredWorktree> = match registrations_a_removal_takes(common_dir, target) {
        Ok(found) => found,
        Err(reason) => {
            // What:     the sentence a person reads when the registrations cannot be read, with Git's or the file
            //           system's own words at its end. `Some(...)` is the "there is a reason" variant of `Option`,
            //           and `format!` builds the text with `reason` inside it.
            // Why:      an unreadable registration may name a worktree inside this one, so nothing may be removed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `nothing proves no other worktree lies inside this one, so nothing is removed: ${reason}`;
            // ```
            return Some(format!(
                "nothing proves no other worktree lies inside this one, so nothing is removed: {reason}"
            ));
        }
    };
    if inside.is_empty() {
        // What:     `None`, the "no reason" variant of `Option`, which lets the removal go on to its other questions.
        // Why:      the ordinary worktree holds no other registration inside it, and it must be removed as before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     the same registrations as a borrowed list. `iter()` walks the vector without taking it, and `collect()`
    //           gathers what the walk yields into the vector this call names. The `&` says the sentence only reads them.
    // Why:      the sentence takes a slice, and nothing here may move the registrations out of the list they came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named: RegisteredWorktree[] = inside.slice();
    // ```
    let named: Vec<&RegisteredWorktree> = inside.iter().collect();
    // What:     the sentence a person reads, with each worktree inside named by its path and its branch.
    //           `as_slice()` lends the vector as a shared list, and `Some(...)` marks it as the reason nothing is removed.
    // Why:      the removal is refused in the words the two landed routes print for the same state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return nestedWorktreeReasonOfEveryRegistration(named);
    // ```
    return Some(nested_worktree_reason_of_every_registration(
        named.as_slice(),
    ));
}

/// The controls of this reading stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs"]
mod tests;
