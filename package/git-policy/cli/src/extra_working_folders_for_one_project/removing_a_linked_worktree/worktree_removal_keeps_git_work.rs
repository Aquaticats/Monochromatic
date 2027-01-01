//! What:
//!  The Git work a removal would leave named by nothing:
//!  an object only the worktree's own state names,
//!  and the worktrees whose own state that removal takes with the worktree it names.
//! Why:
//!  A removal deletes the worktree's own Git directory,
//!  and with it every name that can reach an object there:
//!  a detached `HEAD`,
//!  the references Git keeps per worktree
//!  (`refs/worktree/`,
//!  `refs/bisect/`,
//!  `refs/rewritten/`),
//!  the logs under `logs` (the `HEAD` reflog,
//!  which names the commit after every amend,
//!  reset and rebase made in the worktree),
//!  and the records of an operation that stopped
//!  (`ORIG_HEAD`,
//!  `MERGE_HEAD`,
//!  `CHERRY_PICK_HEAD`,
//!  `REVERT_HEAD`,
//!  `REBASE_HEAD`,
//!  `MERGE_AUTOSTASH`,
//!  `BISECT_LOG`,
//!  `BISECT_EXPECTED_REV`,
//!  `FETCH_HEAD`,
//!  and the files inside `rebase-merge/`,
//!  `rebase-apply/` and `sequencer/`).
//!  The owner's rule is that a removal never destroys Git work:
//!  "a commit that no reference holds" is never destroyed by a removal
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
//!  "How far the protection of a worktree being removed reaches",
//!  2026-11-12T13:04:14-05:00).
//!  A commit no name that survives the removal reaches is one `git gc --prune=now` takes,
//!  so this question answers the reason the caller keeps the worktree,
//!  and nothing here keeps an object or deletes one:
//!  the person gives the commit a name of their own and runs the removal again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const taken = theWorktreesItTakes(target, admin); // [{ root, admin }]
//! const reasons = gitWorkARemovalWouldStrand(context, commonDir, taken); // string[], or the reason nothing was proven
//! ```

// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_detached_head::detached_head;` imports the reading of the commit a worktree's
//           `HEAD` names, which is one of the names this question asks about.
// Why:      That reading is a file of its own, because it is the one shape a record cannot answer without Git and the
//           sentence it refuses with is read on its own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { detachedHead } from './worktree_removal_detached_head';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_detached_head::detached_head;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_sentence_a_person_reads::{Held, sentence};` imports one object a worktree's
//           own state names and the sentence a person reads about it.
// Why:      The words of that sentence are written in the file a stopped notes merge adds its own words to, so they stand
//           together rather than one in each reading.
//
// In TS you'd write (pseudocode):
// ```ts
// import { sentence, type Held } from './worktree_removal_the_sentence_a_person_reads';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_sentence_a_person_reads::{
    Held,
    sentence,
};
// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::GitContext;` imports the context every question about the repository's Git is
//           asked with.
// Why:      The questions this file asks are lent that context and hand it on; no Git is started here any more.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GitContext } from '../transaction/transaction_git';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_lines_of_a_reflog::the_same_object_name;` imports the comparison Git
//           makes of two object names.
// Why:      The reading of a reflog line moved to a file of its own, and this module still compares the names it read
//           with the names Git printed.
//
// In TS you'd write (pseudocode):
// ```ts
// export { theSameObjectName } from './worktree_removal_the_lines_of_a_reflog';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_lines_of_a_reflog::the_same_object_name;
// What:     `is_a_reflog_file_name`, `reflog_line_names` and `the_message_of_a_reflog_line`, which the controls of this
//           module name and no release code calls.
// Why:      A control states which file names Git reads as a reflog, which lines it reads as an entry and what message
//           one line carries, and those readings moved to a file of their own, so each control keeps naming it here.
//           The import is the test build's alone, because a release build calls none of them, and it stays private
//           because a re-export may not reach further than the item it names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isAReflogFileName, reflogLineNames, theMessageOfAReflogLine } from './worktree_removal_the_lines_of_a_reflog';
// ```
#[cfg(test)]
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_lines_of_a_reflog::{
    is_a_reflog_file_name,
    reflog_line_names,
    the_message_of_a_reflog_line,
};
// What:     `the_answers_git_gave`, which the controls of this module name and no release code calls.
// Why:      A control hands the reading of a dry run's answer an answer of its own, and that reading moved to a file of
//           its own, so the control keeps naming it by this module. The import is the test build's alone and stays
//           private, because a re-export may not reach further than the item it names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theAnswersGitGave } from './worktree_removal_the_entries_gits_own_expiry_keeps';
// ```
#[cfg(test)]
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_entries_gits_own_expiry_keeps::the_answers_git_gave;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_names_that_die_with_the_worktree::{names_that_die_with_the_worktree,
//           per_worktree_references};` imports every object a worktree's own Git directory names in a log or a record,
//           and the references Git keeps for that one worktree.
// Why:      Those names die with the worktree, so they moved to a file of their own, and this module keeps naming the two
//           readings it already called.
//
// In TS you'd write (pseudocode):
// ```ts
// export { namesThatDieWithTheWorktree, perWorktreeReferences } from './worktree_removal_the_names_that_die_with_the_worktree';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_names_that_die_with_the_worktree::{
    names_that_die_with_the_worktree,
    per_worktree_references,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_no_surviving_name_reaches::{kinds_of,
//           objects_no_surviving_name_reaches};` imports what Git says each candidate is, and the one walk that answers
//           for all of them at once.
// Why:      The reading of what no surviving name reaches moved to a file of its own, and this module keeps naming the
//           two questions it already asked.
//
// In TS you'd write (pseudocode):
// ```ts
// export { kindsOf, objectsNoSurvivingNameReaches } from './worktree_removal_what_no_surviving_name_reaches';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_no_surviving_name_reaches::{
    kinds_of,
    objects_no_surviving_name_reaches,
};
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      A worktree is lent to the question and each taken worktree's two paths are kept in a list.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path, PathBuf } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// How many objects one answer names before it counts the rest.
/// Why:
///  A person decides about their own commits,
///  and a list longer than a few would bury the sentence the first ones sit in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_OBJECTS = 3;
/// ```
const SHOWN_OBJECTS: usize = 3;

/// What:
///  One worktree a removal takes:
///  the directory the removal deletes,
///  and the Git directory that holds its own state.
/// Why:
///  Every question a removal's guard asks is a question about what that removal takes,
///  and the answer names the worktree the object or the edit is in,
///  so a person looks for it where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Taken = { root: string; admin: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Taken {
    /// The worktree's own directory,
    /// which the removal deletes.
    pub(crate) root: PathBuf,
    /// Its own Git directory,
    /// which the removal deletes with it.
    pub(crate) admin: PathBuf,
}

/// What:
///  The worktrees a removal of `target` takes,
///  `target` first.
/// Why:
///  One list,
///  made once,
///  keeps every question of a removal about the same set:
///  a question that walked its own list would keep or miss a worktree the others do not know about.
///  The outer worktree comes first,
///  so a report about it reads first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWorktreesItTakes(target, admin): Taken[] { return [{ root: target, admin }]; }
/// ```
///
/// # Errors
///
/// The words for a registration this cannot read,
/// which keeps the outer worktree rather than reading as "nothing inside".
pub(crate) fn the_worktrees_it_takes(
    common_dir: &Path,
    target: &Path,
    admin: &Path,
) -> Result<Vec<Taken>, String> {
    let mut taken: Vec<Taken> = vec![Taken {
        root: target.to_path_buf(),
        admin: admin.to_path_buf(),
    }];
    for one in crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::registrations_a_removal_takes(
        common_dir, target,
    )? {
        taken.push(Taken {
            root: one.worktree,
            admin: one.admin,
        });
    }
    // What:     the worktree the person named first, then every worktree this repository registers inside it.
    // Why:      a removal deletes the nested checkouts and their own Git directories too, so their Git work is asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return taken;
    // ```
    return Ok(taken);
}

/// What:
///  Why a removal of these worktrees would leave Git work named by nothing,
///  as the sentences a person reads,
///  or the reason that could not be proven.
/// Why:
///  The one question a removal asks about the Git work its destroy would strand,
///  and the same answer serves the sweep,
///  the service's removal and the person's own command.
///  A reason that could not be proven keeps the worktree:
///  an unreadable log or a Git that answered nothing may name a commit this program cannot see,
///  and reading that as "nothing there" would delete the only thing that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasons = gitWorkARemovalWouldStrand(context, commonDir, places); // string[]; throws the reason
/// ```
///
/// # Errors
///
/// The words for a log,
/// a record or a Git answer this cannot read.
pub(crate) fn git_work_a_removal_would_strand(
    context: &GitContext,
    common_dir: &Path,
    places: &[Taken],
    remote_fetch_is_no_reason: bool,
) -> Result<Vec<String>, String> {
    let mut said: Vec<String> = Vec::new();
    let mut counted: usize = 0;
    for one in places {
        let stranded: Vec<Held> = stranded_objects_in_one(
            context,
            common_dir,
            one.root.as_path(),
            one.admin.as_path(),
            remote_fetch_is_no_reason,
        )?;
        counted += stranded.len();
        for held in stranded {
            if said.len() < SHOWN_OBJECTS {
                said.push(sentence(one.root.as_path(), &held));
            }
        }
    }
    if counted > said.len() {
        said.push(format!(
            "and {} more objects that only a worktree being removed names",
            counted - said.len()
        ));
    }
    // What:     the sentences, one per stranded object, or nothing when none is stranded.
    // Why:      an empty answer is what lets the removal go on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return said;
    // ```
    return Ok(said);
}

/// What:
///  The objects of one worktree that only names dying with it reach.
/// Why:
///  A `HEAD` that names a branch survives the removal and one that names a commit does not;
///  a reference Git keeps in the worktree dies with it,
///  and so does every log and record under the worktree's own Git directory.
///  An object any name that survives the removal reaches is not stranded however many dying names hold it,
///  because Git's own collection keeps it.
///  The walk is bounded by the dying names,
///  and it starts with two file looks,
///  so a worktree that has neither a log nor a record costs no Git start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stranded = strandedObjectsInOne(context, common, root, admin); // Held[]; throws the reason
/// ```
fn stranded_objects_in_one(
    context: &GitContext,
    common_dir: &Path,
    root: &Path,
    admin: &Path,
    remote_fetch_is_no_reason: bool,
) -> Result<Vec<Held>, String> {
    let mut held: Vec<Held> = Vec::new();
    let detached: Option<String> = detached_head(context, root, admin)?;
    if let Some(object) = detached {
        held.push(Held {
            object,
            kind: String::from("commit"),
            holder: String::from("its detached HEAD"),
        });
    }
    for (name, object) in per_worktree_references(context, root, admin)? {
        held.push(Held {
            object,
            kind: String::new(),
            holder: format!("the reference `{name}`"),
        });
    }
    for (object, holder) in
        names_that_die_with_the_worktree(context, root, admin, remote_fetch_is_no_reason)?
    {
        held.push(Held {
            object,
            kind: String::new(),
            holder,
        });
    }
    if held.is_empty() {
        return Ok(Vec::new());
    }
    let named: Vec<Held> = one_holder_per_object(held);
    let mut objects: Vec<String> = Vec::new();
    for one in named.iter() {
        objects.push(one.object.clone());
    }
    let kinds: Vec<(String, String)> = kinds_of(context, common_dir, root, objects.as_slice())?;
    let mut candidates: Vec<Held> = Vec::new();
    for one in named {
        let mut found: Option<&String> = None;
        for (object, kind) in kinds.iter() {
            if the_same_object_name(object.as_str(), one.object.as_str()) {
                found = Some(kind);
                break;
            }
        }
        let Some(kind) = found else {
            // A name this repository no longer holds has nothing left to lose.
            continue;
        };
        candidates.push(Held {
            object: one.object,
            kind: kind.clone(),
            holder: one.holder,
        });
    }
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let reachable: Vec<String> =
        objects_no_surviving_name_reaches(context, common_dir, candidates.as_slice())?;
    // What:     those candidates no name that survives the removal reaches.
    // Why:      a commit an amend took off a branch is still named by that branch's reflog,
    //           and one a reset left in a detached worktree is named by nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return candidates.filter((one) => reachable.includes(one.object));
    // ```
    let mut kept: Vec<Held> = Vec::new();
    for one in candidates.into_iter() {
        for object in reachable.iter() {
            if the_same_object_name(object.as_str(), one.object.as_str()) {
                kept.push(one);
                break;
            }
        }
    }
    return Ok(kept);
}

/// What:
///  One entry per object,
///  keeping the first name it has here.
/// Why:
///  Two records can name the same object,
///  and the sentence a person reads is written once for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unique = []; for (const one of held) if (!unique.some((u) => theSameObjectName(u.object, one.object))) unique.push(one);
/// ```
fn one_holder_per_object(held: Vec<Held>) -> Vec<Held> {
    let mut named: Vec<Held> = Vec::new();
    for one in held {
        let mut seen: bool = false;
        for other in named.iter() {
            if the_same_object_name(other.object.as_str(), one.object.as_str()) {
                seen = true;
                break;
            }
        }
        if !seen {
            named.push(one);
        }
    }
    return named;
}

/// The controls of this question stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_keeps_git_work_tests.rs"]
mod tests;
