//! What:
//!  Whether another worktree this repository registers stands inside the one a removal names,
//!  and the sentence a person reads when one does.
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
//!  which refuses rather than passing over a registration it cannot read,
//!  and `nested_worktree_reason_of_every_registration` for the sentence.
//!  It is its own file because the question it answers is one question of its own:
//!  whether another worktree stands inside the one named.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const why = aWorktreeInsideKeepsTheOuterOne(commonDir, target); // the sentence, or undefined
//! ```

// What:     `use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_registrations::{RegisteredWorktree, registrations_a_removal_takes};`
//           imports one registration of the repository and the reading of the registrations that name a worktree
//           inside a directory.
// Why:      the worktrees a removal takes are the repository's own registrations, so this file asks the reader the
//           landed routes already use rather than walking the `worktrees` folder a second way.
//
// In TS you'd write (pseudocode):
// ```ts
// import { registrationsARemovalTakes, type RegisteredWorktree } from './worktree_landed_registrations';
// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_registrations::{
    RegisteredWorktree,
    registrations_a_removal_takes,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_second_look::nested_worktree_reason_of_every_registration;` imports the
//           sentence a person reads about the worktrees found inside.
// Why:      the sweep, the service and the person's own command answer a person in the same words, so the sentence is
//           written once and this file only decides when to say it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { nestedWorktreeReasonOfEveryRegistration } from './worktree_removal_second_look';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_second_look::nested_worktree_reason_of_every_registration;
// What:     `use std::path::Path;` imports the borrowed path type. Its owned sibling is `PathBuf`, which copies the path
//           instead of lending it.
// Why:      the common Git directory and the worktree the removal names are lent to this reading, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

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
