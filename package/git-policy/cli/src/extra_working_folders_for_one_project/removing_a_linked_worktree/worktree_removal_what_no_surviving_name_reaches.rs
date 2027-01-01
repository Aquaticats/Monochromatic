//! What:
//!  The candidates no name that survives the removal reaches:
//!  what Git says each one is,
//!  the context a question carrying its input in a file needs,
//!  and the two walks that answer for all of them at once.
//! Why:
//!  A record can name an object a collection already took,
//!  and asking a commit question about a missing object proves nothing;
//!  a tree or a blob is no commit,
//!  and reachability answers for a commit alone,
//!  so the kind of each candidate decides which question is asked.
//!  The first walk takes the dying names as its tips and the surviving references as its exclusions,
//!  and only a commit or tag no reference reaches is asked about again.
//!  That second walk takes those still-unreached names as its tips and the surviving log names as its exclusions,
//!  which is the question a removal's guard asks:
//!  an object any name that survives reaches is kept by Git's own collection,
//!  and one only a dying name reaches goes at the first collection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kinds: [object, kind][] = kindsOf(context, commonDir, root, candidates); // throws the reason
//! const stranded: string[] = objectsNoSurvivingNameReaches(context, commonDir, root, candidates); // throws the reason
//! ```

// What:     `use super::worktree_removal_the_names_that_survive_it::{reference_names, surviving_names};` imports the
//           references Git lists and the names that outlive the removal, which are the exclusions of the walk.
// Why:      The walk is only a question about what dies if the names that stay are taken out of it, and a failed
//           question is answered by listing the references again to see whether one of the first list is gone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { referenceNames, survivingNames } from './worktree_removal_the_names_that_survive_it';
// ```
use super::worktree_removal_the_names_that_survive_it::{
    reference_names,
    surviving_log_names,
    surviving_names,
};
// What:     `use super::worktree_removal_what_a_record_holds::as_git_prints_an_object_name;` imports the case Git prints
//           an object name in.
// Why:      A name Git printed and a name read from a record are compared as Git compares them, so every name this file
//           hands back is written the way Git writes it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asGitPrintsAnObjectName } from './worktree_removal_what_a_record_holds';
// ```
use super::worktree_removal_the_lines_of_a_reflog::the_same_object_name;
use super::worktree_removal_what_a_record_holds::as_git_prints_an_object_name;
// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::{GitContext, GitOutput, GitRequest, run_git};` imports how a Git is started and
//           what it answers.
// Why:      What each object is, and what the walk leaves, are Git's own answers, so neither question is worked out here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runGit, type GitContext, type GitOutput, type GitRequest } from '../transaction/transaction_git';
// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_sentence_a_person_reads::Held;` imports one object a worktree's own state
//           names, with its kind and the record that names it.
// Why:      The candidates arrive as that shape, because the sentence a person reads is written from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Held } from './worktree_removal_the_sentence_a_person_reads';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_sentence_a_person_reads::Held;
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      A Git argument is an `OsString`, because a path may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; a path is bytes that need not be text.
// ```
use std::ffi::OsString;
// What:     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
// Why:      The repository's common Git directory and the worktree are lent to these questions, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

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
pub(super) fn kinds_of(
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
    let output: GitOutput = match run_git(&owned, &request) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "nothing proves which of the objects a record names this repository still holds ({error})"
            ));
        }
    };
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
///  How many times the proof lists the references and asks its questions.
/// Why:
///  A branch deleted between the listing and a question is answered by listing again and asking with the new list alone.
///  Two rounds cover that race once,
///  while each longer round costs a whole expiry and reachability pass,
///  and a branch that disappears again is a reason to leave the worktree than to keep asking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFERENCE_LIST_ROUNDS = 2;
/// ```
const REFERENCE_LIST_ROUNDS: usize = 2;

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
///  A reference listed before a question that goes by the time Git is asked makes Git refuse the question.
///  The list is read again,
///  and a name of the first list that is gone proves the race,
///  so the whole proof is asked again from the new list alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function objectsNoSurvivingNameReaches(context, commonDir, candidates): string[]; // throws the reason
/// ```
pub(super) fn objects_no_surviving_name_reaches(
    context: &GitContext,
    common_dir: &Path,
    candidates: &[Held],
) -> Result<Vec<String>, String> {
    let mut tips: String = String::new();
    for one in candidates {
        if one.kind != "commit" && one.kind != "tag" {
            // A tree or a blob is no revision Git's walk can start from, and no walk answers for it.
            continue;
        }
        tips.push_str(one.object.as_str());
        tips.push('\n');
    }
    let mut references: Vec<String> = reference_names(context, common_dir)?;
    let mut round: usize = 0;
    loop {
        round = round.saturating_add(1);
        match one_reference_list_round(
            context,
            common_dir,
            references.as_slice(),
            tips.as_str(),
            candidates,
        ) {
            Ok(reached) => return Ok(reached),
            Err(error) => {
                // What:     the references Git lists now, after the failed question.
                // Why:      a failed second listing proves no name gone, so the refusal of the failed question stands as
                //           it was.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let now: string[];
                // try { now = await referenceNames(context, commonDir); } catch { return error; }
                // ```
                let Ok(now) = reference_names(context, common_dir) else {
                    return Err(error);
                };
                if !a_reference_is_gone(references.as_slice(), now.as_slice()) {
                    return Err(error);
                }
                if round >= REFERENCE_LIST_ROUNDS {
                    // What:     the failure after the last round, which still names a branch that went away.
                    // Why:      the notice tells the person why nothing proved the worktree clear, rather than blaming
                    //           the question whose reference had already gone.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // throw new Error(`branches kept disappearing while it looked, so after ${REFERENCE_LIST_ROUNDS} rounds nothing proved it: ${error}`);
                    // ```
                    return Err(format!(
                        "branches kept disappearing while it looked, so after {REFERENCE_LIST_ROUNDS} rounds nothing proved it: {error}"
                    ));
                }
                // What:     the references just read are the next round's list.
                // Why:      the second round judges from that new list alone and keeps nothing of the failed round.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // references = now;
                // ```
                references = now;
            }
        }
    }
}

/// What:
///  Whether a name of `before` is gone from `now`.
/// Why:
///  Whether a failed question may be asked again rests on this fact and never on the words of Git's error,
///  which are translated and change.
///  A reference that moved or was packed is still listed by its name,
///  so its answer stays as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aReferenceIsGone(before, now): boolean;
/// ```
fn a_reference_is_gone(
    before: &[String],
    now: &[String],
) -> bool {
    let listed: std::collections::HashSet<&str> =
        now.iter().map(|name| return name.as_str()).collect();
    return before
        .iter()
        .any(|name| return !listed.contains(name.as_str()));
}

/// What:
///  One round of the reachability proof from the references just listed:
///  surviving names from those references and the objects the dying tips reach that none of those excludes.
/// Why:
///  A failed round is answered by repeating this whole round with a fresh list,
///  never by keeping any answer of the failed round,
///  because a deleted branch may itself have been the only name of a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneReferenceListRound(context, commonDir, references, tips, candidates): string[]; // throws the reason
/// ```
fn one_reference_list_round(
    context: &GitContext,
    common_dir: &Path,
    references: &[String],
    tips: &str,
    candidates: &[Held],
) -> Result<Vec<String>, String> {
    let surviving: Vec<String> = surviving_names(references)?;
    let after_references: Vec<String> =
        rev_list_unreached(context, common_dir, tips, surviving.as_slice())?;
    let mut reached: Vec<String> = Vec::new();
    for one in candidates {
        if one.kind != "commit" && one.kind != "tag" {
            reached.push(one.object.clone());
        }
    }
    let mut stranded_tips: String = String::new();
    for one in candidates {
        if one.kind != "commit" && one.kind != "tag" {
            continue;
        }
        if after_references
            .iter()
            .any(|object| return the_same_object_name(object.as_str(), one.object.as_str()))
        {
            stranded_tips.push_str(one.object.as_str());
            stranded_tips.push('\n');
        }
    }
    if stranded_tips.is_empty() {
        return Ok(reached);
    }
    let log_names: Vec<String> = surviving_log_names(context, common_dir, references)?;
    if log_names.is_empty() {
        for one in candidates {
            if one.kind == "commit" || one.kind == "tag" {
                if after_references
                    .iter()
                    .any(|object| return the_same_object_name(object.as_str(), one.object.as_str()))
                {
                    reached.push(one.object.clone());
                }
            }
        }
        return Ok(reached);
    }
    let after_logs: Vec<String> = rev_list_unreached(
        context,
        common_dir,
        stranded_tips.as_str(),
        log_names.as_slice(),
    )?;
    for one in candidates {
        if one.kind != "commit" && one.kind != "tag" {
            continue;
        }
        if !after_logs
            .iter()
            .any(|object| return the_same_object_name(object.as_str(), one.object.as_str()))
        {
            continue;
        }
        reached.push(one.object.clone());
    }
    return Ok(reached);
}

/// What:
///  Every object the tips reach that none of the exclusions reaches.
/// Why:
///  Git's revision walk answers both the reference stage and the reflog stage the same way,
///  and an object absent from the answer is one an exclusion already keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function revListUnreached(context, commonDir, tips, exclusions): string[]; // throws the reason
/// ```
fn rev_list_unreached(
    context: &GitContext,
    common_dir: &Path,
    tips: &str,
    exclusions: &[String],
) -> Result<Vec<String>, String> {
    let mut reached: Vec<String> = Vec::new();
    if tips.is_empty() {
        return Ok(reached);
    }
    let mut input: String = tips.to_owned();
    for name in exclusions {
        input.push('^');
        input.push_str(name.as_str());
        input.push('\n');
    }
    let arguments: Vec<OsString> = [
        OsString::from("--git-dir"),
        common_dir.as_os_str().to_os_string(),
        OsString::from("rev-list"),
        OsString::from("--objects"),
        OsString::from("--no-object-names"),
        OsString::from("--stdin"),
    ]
    .to_vec();
    let request: GitRequest = GitRequest {
        cwd: common_dir.to_path_buf(),
        arguments,
        without_prefix: true,
        input: Some(input.into_bytes()),
        ..GitRequest::default()
    };
    let owned: GitContext = with_the_repository(context, common_dir);
    let output: GitOutput = match run_git(&owned, &request) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "nothing proves which objects no surviving name reaches ({error})"
            ));
        }
    };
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
    return Ok(reached);
}
