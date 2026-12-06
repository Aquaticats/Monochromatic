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
//!  reset and rebase made in
//!  the worktree),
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

// What:     `use crate::worktree_removal_detached_head::detached_head;` imports the reading of the commit a worktree's
//           `HEAD` names, which is one of the names this question asks about.
// Why:      That reading is a file of its own, because it is the one shape a record cannot answer without Git and the
//           sentence it refuses with is read on its own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { detachedHead } from './worktree_removal_detached_head';
// ```
use crate::worktree_removal_detached_head::detached_head;
// What:     `use crate::worktree_removal_what_a_record_holds::as_git_prints_an_object_name;` imports the case Git prints
//           an object name in.
// Why:      The readings of a record are files of this folder, and this question is the same in each, so it stands in one
//           file rather than in every reader.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asGitPrintsAnObjectName } from './worktree_removal_what_a_record_holds';
// ```
use crate::worktree_removal_what_a_record_holds::as_git_prints_an_object_name;
// What:     `use crate::worktree_removal_the_sentence_a_person_reads::{Held, sentence};` imports one object a worktree's
//           own state names and the sentence a person reads about it.
// Why:      The words of that sentence are written in the file a stopped notes merge adds its own words to, so they stand
//           together rather than one in each reading.
//
// In TS you'd write (pseudocode):
// ```ts
// import { sentence, type Held } from './worktree_removal_the_sentence_a_person_reads';
// ```
use crate::worktree_removal_the_sentence_a_person_reads::{
    Held,
    sentence,
};
// What:     `use crate::transaction_git::{GitContext, GitOutput, GitRequest, run_git};`
//           imports how a Git is started and what it answers.
// Why:      The question is Git's own reachability reading, so it asks Git rather than walking objects itself.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runGit, type GitContext, type GitRequest } from '../transaction/transaction_git';
// ```
use crate::transaction_git::{
    GitContext,
    GitOutput,
    GitRequest,
    run_git,
};
// What:     `use crate::worktree_removal_the_lines_of_a_reflog::the_same_object_name;` imports the comparison Git
//           makes of two object names.
// Why:      The reading of a reflog line moved to a file of its own, and this module still compares the names it read
//           with the names Git printed.
//
// In TS you'd write (pseudocode):
// ```ts
// export { theSameObjectName } from './worktree_removal_the_lines_of_a_reflog';
// ```
use crate::worktree_removal_the_lines_of_a_reflog::the_same_object_name;
// What:     `is_a_reflog_file_name`, `reflog_line_names` and `the_message_of_a_reflog_line`, which the controls of this
//           module read through it.
// Why:      A control states which file names Git reads as a reflog, which lines it reads as an entry and what message
//           one line carries, and those readings moved to a file of their own, so each control keeps naming it here.
//
// In TS you'd write (pseudocode):
// ```ts
// export { isAReflogFileName, reflogLineNames, theMessageOfAReflogLine } from './worktree_removal_the_lines_of_a_reflog';
// ```
#[cfg(test)]
pub(crate) use crate::worktree_removal_the_lines_of_a_reflog::{
    is_a_reflog_file_name,
    reflog_line_names,
    the_message_of_a_reflog_line,
};
// What:     `the_answers_git_gave`, which the controls of this module read through it.
// Why:      A control hands the reading of a dry run's answer an answer of its own, and that reading moved to a file of
//           its own, so the control keeps naming it by this module.
//
// In TS you'd write (pseudocode):
// ```ts
// export { theAnswersGitGave } from './worktree_removal_the_entries_gits_own_expiry_keeps';
// ```
#[cfg(test)]
pub(crate) use crate::worktree_removal_the_entries_gits_own_expiry_keeps::the_answers_git_gave;
// What:     `use crate::worktree_removal_the_names_that_die_with_the_worktree::{names_that_die_with_the_worktree,
//           per_worktree_references};` imports every object a worktree's own Git directory names in a log or a record,
//           and the references Git keeps for that one worktree.
// Why:      Those names die with the worktree, so they moved to a file of their own, and this module keeps naming the two
//           readings it already called.
//
// In TS you'd write (pseudocode):
// ```ts
// export { namesThatDieWithTheWorktree, perWorktreeReferences } from './worktree_removal_the_names_that_die_with_the_worktree';
// ```
use crate::worktree_removal_the_names_that_die_with_the_worktree::{
    names_that_die_with_the_worktree,
    per_worktree_references,
};
// What:     `use crate::worktree_removal_the_names_that_survive_it::surviving_names;` imports the names that outlive the
//           removal, which are the exclusions of Git's own reachability walk.
// Why:      What dies is only a question with the names that stay taken out of it, and that reading moved to a file of
//           its own.
//
// In TS you'd write (pseudocode):
// ```ts
// export { survivingNames } from './worktree_removal_the_names_that_survive_it';
// ```
use crate::worktree_removal_the_names_that_survive_it::surviving_names;
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      A Git argument is an `OsString`, because a path may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; a path is bytes that need not be text.
// ```
use std::ffi::OsString;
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
    for one in
        crate::worktree_landed_registrations::registrations_a_removal_takes(common_dir, target)?
    {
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
) -> Result<Vec<String>, String> {
    let mut said: Vec<String> = Vec::new();
    let mut counted: usize = 0;
    for one in places {
        let stranded: Vec<Held> =
            stranded_objects_in_one(context, common_dir, one.root.as_path(), one.admin.as_path())?;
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
    for (object, holder) in names_that_die_with_the_worktree(context, root, admin)? {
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
    let kinds: Vec<(String, String)> = kinds_of(
        context,
        common_dir,
        root,
        named
            .iter()
            .map(|one| return one.object.clone())
            .collect::<Vec<String>>()
            .as_slice(),
    )?;
    let mut candidates: Vec<Held> = Vec::new();
    for one in named {
        let Some((_, kind)) = kinds
            .iter()
            .find(|(object, _)| return the_same_object_name(object.as_str(), one.object.as_str()))
        else {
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
        objects_no_surviving_name_reaches(context, common_dir, root, candidates.as_slice())?;
    // What:     those candidates no name that survives the removal reaches.
    // Why:      a commit an amend took off a branch is still named by that branch's reflog,
    //           and one a reset left in a detached worktree is named by nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return candidates.filter((one) => reachable.includes(one.object));
    // ```
    return Ok(candidates
        .into_iter()
        .filter(|one| {
            return reachable
                .iter()
                .any(|object| return the_same_object_name(object.as_str(), one.object.as_str()));
        })
        .collect());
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
        let seen: bool = named
            .iter()
            .any(|other| return the_same_object_name(other.object.as_str(), one.object.as_str()));
        if !seen {
            named.push(one);
        }
    }
    return named;
}

/// What:
///  What Git says each of these objects is,
///  for those this repository still holds.
/// Why:
///  A record can name an object a collection already took,
///  and asking a commit question about a missing object proves nothing;
///  a tree or a blob is no commit,
///  and reachability answers for a commit alone,
///  so the kind decides which question is asked.
///  One `cat-file --batch-check` answers every candidate at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindsOf(context, commonDir, root, candidates): [object, kind][]; // throws the reason
/// ```
fn kinds_of(
    context: &GitContext,
    common_dir: &Path,
    root: &Path,
    candidates: &[String],
) -> Result<Vec<(String, String)>, String> {
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let mut input: String = String::new();
    for object in candidates {
        input.push_str(object);
        input.push('\n');
    }
    let arguments: Vec<OsString> =
        [OsString::from("cat-file"), OsString::from("--batch-check")].to_vec();
    let request: GitRequest = GitRequest {
        cwd: root.to_path_buf(),
        arguments,
        without_prefix: true,
        input: Some(input.into_bytes()),
        ..GitRequest::default()
    };
    let owned: GitContext = with_the_repository(context, common_dir);
    let output: GitOutput = run_git(&owned, &request).map_err(|error| {
        return format!(
            "nothing proves which of the objects a record names this repository still holds ({error})"
        );
    })?;
    if output.code != Some(0) {
        return Err(format!(
            "nothing proves which of the objects a record names this repository still holds ({})",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut kinds: Vec<(String, String)> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        // `<name> <type> <size>`, and `<name> missing` for one that is gone.
        let fields: Vec<&str> = line.split_ascii_whitespace().collect();
        let [name, kind, ..] = fields.as_slice() else {
            continue;
        };
        if *kind == "missing" {
            continue;
        }
        kinds.push((as_git_prints_an_object_name(name), (*kind).to_owned()));
    }
    return Ok(kinds);
}

/// What:
///  The context a question that carries its input in a file needs:
///  the repository's own common Git directory.
/// Why:
///  A request with input is fed from a private file under the repository's scratch directory,
///  and a context without a common directory ends in a defect rather than an answer,
///  which a guard would read as a refusal of every worktree it was asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withTheRepository(context, commonDir): GitContext { return { ...context, commonDir }; }
/// ```
fn with_the_repository(
    context: &GitContext,
    common_dir: &Path,
) -> GitContext {
    let mut owned: GitContext = context.clone();
    owned.common_dir = Some(common_dir.to_path_buf());
    return owned;
}

/// What:
///  Those of the candidates that no name surviving the removal reaches,
///  and so no ancestor of one either.
/// Why:
///  Git's own collection keeps what any reference or log it reads reaches,
///  and every ancestor of what those name,
///  so the question is reachability and not the bytes of a record.
///  One `rev-list --objects` with the dying names as tips and the surviving names as exclusions answers it for
///  all of them at once,
///  and its walk is bounded by the dying names rather than by the repository's history.
///  A commit is asked with `--objects`,
///  because a tag tip is peeled by Git and the objects below a tip are what dies with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function objectsNoSurvivingNameReaches(context, commonDir, root, candidates): string[]; // throws the reason
/// ```
fn objects_no_surviving_name_reaches(
    context: &GitContext,
    common_dir: &Path,
    root: &Path,
    candidates: &[Held],
) -> Result<Vec<String>, String> {
    let mut input: String = String::new();
    let mut tips: usize = 0;
    for one in candidates {
        if one.kind != "commit" && one.kind != "tag" {
            // A tree or a blob is no revision Git's walk can start from, and no walk answers for it.
            continue;
        }
        input.push_str(one.object.as_str());
        input.push('\n');
        tips += 1;
    }
    let surviving: Vec<String> = surviving_names(context, common_dir, root)?;
    for name in surviving {
        input.push('^');
        input.push_str(name.as_str());
        input.push('\n');
    }
    let mut reached: Vec<String> = Vec::new();
    if tips > 0 {
        let arguments: Vec<OsString> = [
            OsString::from("rev-list"),
            OsString::from("--objects"),
            OsString::from("--no-object-names"),
            OsString::from("--stdin"),
        ]
        .to_vec();
        let request: GitRequest = GitRequest {
            cwd: root.to_path_buf(),
            arguments,
            without_prefix: true,
            input: Some(input.into_bytes()),
            ..GitRequest::default()
        };
        let owned: GitContext = with_the_repository(context, common_dir);
        let output: GitOutput = run_git(&owned, &request).map_err(|error| {
            return format!("nothing proves which objects no surviving name reaches ({error})");
        })?;
        if output.code != Some(0) {
            return Err(format!(
                "nothing proves which objects no surviving name reaches ({})",
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            ));
        }
        for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
            let object: String = as_git_prints_an_object_name(line.trim());
            if !object.is_empty() {
                reached.push(object);
            }
        }
    }
    // What:     the objects the walk left, plus every candidate that is no commit and no tag.
    // Why:      no walk answers for a tree or a blob, and keeping it names it rather than deleting the only thing
    //           that holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const one of candidates) if (one.kind !== 'commit' && one.kind !== 'tag') reached.push(one.object);
    // ```
    for one in candidates {
        if one.kind != "commit" && one.kind != "tag" {
            reached.push(one.object.clone());
        }
    }
    return Ok(reached);
}

/// The controls of this question stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_keeps_git_work_tests.rs"]
mod tests;
