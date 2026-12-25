//! What:
//!  Whether a worktree whose registration cannot say where it is stands inside the one a removal names,
//!  asked of the tree that is to go:
//!  a linked worktree there has a `.git` file that names its registration.
//! Why:
//!  A registration without a readable `gitdir` record keeps no worktree by itself,
//!  because one leftover would then keep every worktree of the repository (issue 7294).
//!  A worktree that really lies inside must still keep the outer one (issue 6428).
//!  The `.git` files come off the walk the removal makes anyway to find volumes,
//!  so a repository without such a registration reads nothing more,
//!  and one with it walks no tree a second time.
//!  A nested folder whose `.git` file is gone as well is named by nothing:
//!  no reading can tell it from any other folder,
//!  and Git calls its registration prunable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const why = anUntoldWorktreeBelow(commonDir, whatStandsBelow(target)); // the sentence, or undefined
//! ```

/// Import the listing of registrations whose folder cannot be told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { registrationsWhoseWorktreeCannotBeTold, type UntoldRegistration } from './worktreeLandedRegistrations';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    UntoldRegistration,
    registrations_whose_worktree_cannot_be_told,
};
/// Import the look below a tree and what it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatStandsBelow, type WhatStandsBelow } from './goesAroundAForeignVolume';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume::{
    WhatStandsBelow,
    what_stands_below,
};
/// Import the reader of a small record that never waits on a named pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRecordHere } from './worktreeRegistrationRecord';
/// ```
use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::read_record_here;
/// Import the reading of the folder a `gitdir: ` line names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theBytesItNames } from './gitDirectoryOfAPointerFile';
/// ```
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_git_directory_a_pointer_file_names::git_directory_of_a_pointer_file::the_bytes_it_names;
/// Import the trait that reads bytes as a path without a text conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer paths
/// ```
use std::os::unix::ffi::OsStrExt as _;
/// Import the borrowed and owned path types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The registrations no record of which says where their worktree is,
///  or the reason they cannot be listed,
///  in the sentence that keeps a worktree.
/// Why:
///  Both questions this file answers start here,
///  and most repositories answer with an empty list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function untold(commonDir: string): UntoldRegistration[]; // throws the sentence
/// ```
fn untold_of(common_dir: &Path) -> Result<Vec<UntoldRegistration>, String> {
    // What:     `map_err` rewrites the error of a `Result` and leaves a success as it is; `|reason|` is its argument.
    // Why:      a listing that fails may hide any registration, so nothing is removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return list(commonDir); } catch (reason) { throw `nothing proves ... ${reason}`; }
    // ```
    return registrations_whose_worktree_cannot_be_told(common_dir).map_err(|reason| {
        return format!(
            "nothing proves no other worktree lies inside this one, so nothing is removed: {reason}"
        );
    });
}

/// What:
///  Whether this `.git` entry names one of these registrations,
///  or may:
///  the registration it names,
///  or the reason the entry cannot be read.
/// Why:
///  A linked worktree's `.git` is a file of one line,
///  `gitdir: <registration>`,
///  relative to its own folder when Git was told to write relative paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedBy(pointer: string, untold: UntoldRegistration[]): UntoldRegistration | undefined; // throws
/// ```
fn named_by<'a>(
    pointer: &Path,
    untold: &'a [UntoldRegistration],
) -> Result<Option<&'a UntoldRegistration>, String> {
    // What:     `match` takes the `Result` apart; `into_words()` turns the refusal into its sentence.
    // Why:      an entry that cannot be read may name any of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readRecordHere(pointer); // throws
    // ```
    let bytes: Vec<u8> = match read_record_here(pointer, "the pointer of a folder inside") {
        Ok(bytes) => bytes,
        Err(refusal) => return Err(refusal.into_words()),
    };
    // What:     `let Some(named) = .. else` takes the bytes after `gitdir: `, or returns when the line is no pointer.
    // Why:      a file named `.git` that is no pointer makes its folder no worktree of anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = theBytesItNames(bytes); if (named === undefined) return undefined;
    // ```
    let Some(named) = the_bytes_it_names(bytes.as_slice()) else {
        return Ok(None);
    };
    // What:     `join` of an absolute path answers that path alone; `unwrap_or` is the fallback of a failed
    //           `Option`, here the folder of the pointer itself.
    // Why:      a relative pointer starts at the folder that holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = path.resolve(path.dirname(pointer), named);
    // ```
    let target: PathBuf = pointer
        .parent()
        .unwrap_or(pointer)
        .join(std::ffi::OsStr::from_bytes(named));
    let resolved: PathBuf = std::fs::canonicalize(target.as_path()).unwrap_or(target);
    // What:     `iter().find(..)` answers the first element the closure accepts, or nothing.
    // Why:      both sides are resolved, so a link on the way does not hide a match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return untold.find((one) => realpath(one.admin) === resolved);
    // ```
    return Ok(untold.iter().find(|one| {
        return std::fs::canonicalize(one.admin.as_path())
            .is_ok_and(|admin| return admin == resolved);
    }));
}

/// What:
///  The sentence that keeps the worktree when a `.git` entry the walk met names an untold registration,
///  or nothing when none does.
/// Why:
///  A walk that stopped short cannot say that none does,
///  so it keeps the worktree while such a registration stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reasonAmong(untold: UntoldRegistration[], below: WhatStandsBelow): string | undefined;
/// ```
fn reason_among(
    untold: &[UntoldRegistration],
    below: &WhatStandsBelow,
) -> Option<String> {
    // What:     `as_ref()` looks inside the `Option` without taking the text out of it.
    // Why:      an unfinished walk proves nothing about what it did not reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (below.unread !== undefined) return `nothing proves ... ${below.unread}`;
    // ```
    if let Some(unread) = below.unread.as_ref() {
        return Some(format!(
            "nothing proves no other worktree lies inside this one, so nothing is removed: {unread}, and the registration {} names no worktree",
            untold.first()?.admin.display()
        ));
    }
    for pointer in &below.git_pointers {
        match named_by(pointer.as_path(), untold) {
            Ok(None) => {}
            Ok(Some(one)) => {
                return Some(format!(
                    "another worktree this repository registers is inside it (`{}`, whose registration {} {}), and a removal of this one would take that worktree's files and its own record with it",
                    pointer.parent().unwrap_or(pointer).display(),
                    one.admin.display(),
                    one.cause
                ));
            }
            Err(reason) => {
                return Some(format!(
                    "nothing proves no other worktree lies inside this one, so nothing is removed: {reason}"
                ));
            }
        }
    }
    return None;
}

/// What:
///  Why a removal may not go on,
///  asked of a walk the removal already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anUntoldWorktreeBelow(commonDir: string, below: WhatStandsBelow): string | undefined;
/// ```
pub(crate) fn an_untold_worktree_below(
    common_dir: &Path,
    below: &WhatStandsBelow,
) -> Option<String> {
    return match untold_of(common_dir) {
        Ok(untold) if untold.is_empty() => None,
        Ok(untold) => reason_among(untold.as_slice(), below),
        Err(reason) => Some(reason),
    };
}

/// What:
///  The same answer for a removal that hands the tree to real Git without having walked it.
/// Why:
///  Git's own removal deletes a nested worktree's files with the outer one and asks nothing,
///  so this route walks the tree itself,
///  and only while an untold registration stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anUntoldWorktreeBelowATreeNotYetWalked(commonDir: string, target: string): string | undefined;
/// ```
pub(crate) fn an_untold_worktree_below_a_tree_not_yet_walked(
    common_dir: &Path,
    target: &Path,
) -> Option<String> {
    // What:     a `.git` directory is a main checkout's own repository.
    // Why:      Git refuses to remove a main checkout, so its whole tree is never walked for this.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isDirectory(path.join(target, '.git'))) return undefined;
    // ```
    if target.join(".git").is_dir() {
        return None;
    }
    return match untold_of(common_dir) {
        Ok(untold) if untold.is_empty() => None,
        // What:     `&what_stands_below(target)` makes the walk and lends its answer for this one call.
        // Why:      nothing walked this tree yet.
        Ok(untold) => reason_among(untold.as_slice(), &what_stands_below(target)),
        Err(reason) => Some(reason),
    };
}

/// The controls of this question stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_an_untold_registration_a_pointer_below_names_tests.rs"]
mod tests;
