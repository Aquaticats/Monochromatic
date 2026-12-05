//! What:
//! The copies a walk over the toolchain root judges and keeps because none of them carries the completion marker an
//! install writes last,
//! and the one line this command says about each of them.
//! Why:
//! Such a copy is one an earlier release installed before that marker existed,
//! or one whose install was killed in the instant between its last step and the marker,
//! and it is kept for ever without a word unless this line names it;
//! naming it changes no decision,
//! because everything here is already kept,
//! and the line is the only thing that tells a person the folder is theirs to remove.
//! It sits in a file of its own because the walk next to it is longer than a person reads at once.
//! A caller imports from `the_version_directories_under_the_toolchain_root` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-copies-kept-for-want-of-a-marker.ts
//! export function theCopiesKeptForWantOfAMarker(copies: ACopyTheWalkJudges[]): string[];
//! export function theKeptCopyLine(path: string): string;
//! ```

/// Imports the copies the walk judges,
/// which is the list both this file's answers walk.
use super::ACopyTheWalkJudges;
/// Imports the borrowed path a line is written about,
/// and the owned paths this file answers with.
use std::path::{
    Path,
    PathBuf,
};

/// Imports what one version directory shows about its own finish now,
/// the question whether the copy finished,
/// and the shape both are read into.
use super::{
    WhatTheCopyShows,
    the_copy_finished,
    what_the_copy_shows,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The copies this walk judges and keeps because none of them carries the completion marker the `archive`,
/// `cargo-git` and `android-sdk` routes write last,
/// in name order.
/// Why:
/// Such a copy is one an earlier release installed before that marker existed,
/// or one whose install was killed in the instant between its last step and the marker,
/// and this command keeps it for ever without a word,
/// so a person never learns that the folder is theirs to remove;
/// naming it changes no decision,
/// because everything here is already kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCopiesKeptForWantOfAMarker(copies: ACopyTheWalkJudges[]): string[]
/// ```
pub(crate) fn the_copies_kept_for_want_of_a_marker(copies: &[ACopyTheWalkJudges]) -> Vec<PathBuf> {
    // What: the copies to name, one per version directory kept for want of a marker.
    // Why: the caller prints one line for each of them before it deletes anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string[] = [];
    // ```
    let mut kept: Vec<PathBuf> = Vec::new();
    for copy in copies {
        // What: whether the marker the three routes write last was there when this run listed the copy.
        // Why: a copy that carries it is either deleted below or kept for a reason of its own, and a marked copy
        //  is no copy this line is about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (copy.finish.hasCompletionMarker) continue;
        // ```
        if copy.finish.has_completion_marker {
            continue;
        }
        // What: whether the copy is the shape a `go-install` leaves, its `bin` directory and nothing else.
        // Why: that route writes no marker at all, so the missing marker says nothing about it, and its own
        //  finish question below is the one that decides it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (copy.finish.holdsOnlyTheGoBin) continue;
        // ```
        if copy.finish.holds_only_the_go_bin {
            continue;
        }
        // What: whether the copy showed no completion marker when this run read it the second time, which is now.
        // Why: another install can finish the copy between the listing and this line, and the marker it writes is
        //  the one thing this line's reason would then be false about; the finish question below reads the marker
        //  only through the program a lock declares, and a lock from another repository need not declare the same
        //  programs, so a marked copy that lacks this lock's program would fall past it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const showedNow = whatTheCopyShows(copy.path);
        // if (showedNow.hasCompletionMarker) continue;
        // ```
        let showed_now: WhatTheCopyShows = what_the_copy_shows(&copy.path);
        if showed_now.has_completion_marker {
            continue;
        }
        // What: whether the copy's finish shows now, read the way the removal reads it.
        // Why: a copy an install finished after the listing is one that install published, and this command
        //  promises never to judge it, so no line may claim it is kept for want of a marker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (theCopyFinished(copy.path, showedNow, copy.bins)) continue;
        // ```
        if the_copy_finished(&copy.path, &showed_now, &copy.bins) {
            continue;
        }
        kept.push(copy.path.clone());
    }
    // What: the copies in name order, which is the order a person reads a list of folders in.
    // Why: the walk's own order is newest version first, which puts a numbered list backwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kept.sort();
    // ```
    kept.sort();
    // What: the copies this run keeps and names, which is what this function answers with.
    // Why: the caller says one line per copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept;
    // ```
    return kept;
}

/// What:
/// The one line this command says about a copy it keeps because the copy carries no completion marker,
/// in the words a person reads before the deletion rather than after it.
/// Why:
/// It says the copy is kept,
/// that the missing marker is the reason,
/// and that removing the folder is a person's to do once no lock of theirs wants it,
/// which is the only thing that removes such a copy:
/// no install re-installs one unasked,
/// because the observer near the install reads the copy as installed and the install leaves it alone.
/// A real run and a dry run say the same words,
/// because the state they report is the same one,
/// and a dry run's own `would delete` lines are what says nothing went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theKeptCopyLine(path: string): string {
///   return `mpm-shadow: kept ${path}: it carries no completion marker, so nothing shows an install of it finished, and no lock this run reads names it at that version; delete the directory by hand if no lock of yours wants it`;
/// }
/// ```
pub(crate) fn the_kept_copy_line(copy: &Path) -> String {
    return format!(
        "mpm-shadow: kept {}: it carries no completion marker, so nothing shows an install of it finished, and \
         no lock this run reads names it at that version; delete the directory by hand if no lock of yours wants it",
        shown_in_a_sentence(copy)
    );
}
