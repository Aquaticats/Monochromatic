//! What:
//!  The records a `git notes merge` that stopped keeps in a worktree's own Git directory,
//!  and the sentence a person reads about the commit one of them names.
//! Why:
//!  A `git notes merge` that meets conflicting notes for the same object stops rather than guessing,
//!  and keeps three records in the worktree's own Git directory:
//!  `NOTES_MERGE_PARTIAL`,
//!  which names the merged notes commit so far,
//!  `NOTES_MERGE_REF`,
//!  which names the notes reference the merge writes when it is committed,
//!  and `NOTES_MERGE_WORKTREE`,
//!  a directory holding the conflicting notes to resolve.
//!  The worktree is clean while the merge stands,
//!  so the proof of cleanliness does not refuse,
//!  and a removal deletes the record that names the partial commit with the worktree:
//!  one `git gc --prune=now` then takes that commit
//!  (measured with Git 2.56.1 on a rented machine;
//!  issue 6373,
//!  "a stopped `git notes merge` unguarded").
//!  The owner's rule is that no removal destroys a commit no reference holds
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
//!  "How far the protection of a worktree being removed reaches"),
//!  so this reading names the record and the two commands that finish the merge or end it.
//!  Where the records stand is the ref store's to decide:
//!  a repository whose references are files keeps them as two files in the worktree's own Git directory,
//!  and a repository that keeps its state in reftable tables keeps no such file,
//!  so Git alone can name the commit there
//!  (measured with Git 2.56.1 on a rented machine twice,
//!  twice:
//!  the file look answers in a files repository and finds nothing in a reftable one,
//!  while `git rev-parse --verify NOTES_MERGE_PARTIAL` answers the commit in both).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held: [object, holder][] = notesMergeNames(context, root, admin); // throws the reason
//! const said: string | undefined = theSentenceAStoppedNotesMergeReads(root, holder, short);
//! ```

// What:     `use super::worktree_removal_what_a_record_holds::{as_git_prints_an_object_name, is_an_object_name,
//           push_object_names, read_a_record_or_nothing};` imports the two questions an object name is read with, the
//           object names one record's text holds, and the read of one record that may not be there.
// Why:      these records are read the way every other record of the proof is read, so no second reader of a record is
//           written here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asGitPrintsAnObjectName, isAnObjectName, pushObjectNames, readARecordOrNothing } from './worktree_removal_what_a_record_holds';
// ```
use super::worktree_removal_what_a_record_holds::{
    as_git_prints_an_object_name,
    is_an_object_name,
    push_object_names,
    read_a_record_or_nothing,
};
// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::{GitContext, GitOutput, GitRequest, run_git};` imports how a Git is started and
//           what it answers.
// Why:      a reftable repository keeps no file for these records, so the one question Git alone can answer is asked.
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
// What:     `use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::checkout_environment;` imports the two variables that make a Git read one
//           named worktree rather than the one its working directory is in.
// Why:      the records of a stopped notes merge belong to the worktree that holds the merge, and a reftable store keeps
//           them in that worktree's own tables.
//
// In TS you'd write (pseudocode):
// ```ts
// import { checkoutEnvironment } from './worktree_ladder_target';
// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::checkout_environment;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_detached_head::a_linked_worktree_of_a_reftable_repository;` imports the sign that
//           this worktree's own Git directory keeps no file for such a record.
// Why:      that sign is the one this folder's reading of `HEAD` already uses, so no second way of knowing a ref store is
//           written.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aLinkedWorktreeOfAReftableRepository } from './worktree_removal_detached_head';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_detached_head::a_linked_worktree_of_a_reftable_repository;
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      a Git argument is an `OsString`, because a path may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; a path is bytes that need not be text.
// ```
use std::ffi::OsString;
// What:     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
// Why:      the worktree's own Git directory and the worktree itself are lent to this reading, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  The name of the record that holds the merged notes commit so far.
/// Why:
///  This is the one record of the three that names an object,
///  so it is the one a removal would strand a commit by deleting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PARTIAL_RECORD = 'NOTES_MERGE_PARTIAL';
/// ```
const A_PARTIAL_RECORD: &str = "NOTES_MERGE_PARTIAL";

/// What:
///  The name of the record that holds the notes reference the merge writes when it is committed.
/// Why:
///  It is read beside the partial record,
///  so a merge whose reference record cannot be read keeps the worktree,
///  rather than reading as one that names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_REFERENCE_RECORD = 'NOTES_MERGE_REF';
/// ```
const A_REFERENCE_RECORD: &str = "NOTES_MERGE_REF";

/// What:
///  The two records of a stopped notes merge that a reading of records takes:
///  the partial commit and the reference the merge writes.
/// Why:
///  `NOTES_MERGE_WORKTREE` is a directory of notes rather than a record naming an object,
///  and the merge that writes it writes these two before it,
///  so a worktree whose directory holds conflicting notes is kept by the record beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TWO_RECORDS = [A_PARTIAL_RECORD, A_REFERENCE_RECORD];
/// ```
const THE_TWO_RECORDS: &[&str] = &[A_PARTIAL_RECORD, A_REFERENCE_RECORD];

/// What:
///  What names one of these records in a sentence a person reads.
/// Why:
///  The sentence has to say what stands in the way,
///  and a person reading `NOTES_MERGE_PARTIAL` alone has to know it is Git's own record of a merge that stopped
///  rather than a file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whatNamesTheRecord = (name) => `the record \`${name}\` of a \`git notes merge\` that stopped`;
/// ```
fn what_names_the_record(name: &str) -> String {
    // What:     the words a person reads, with the record's own name in them.
    // Why:      the sentence and the reason a refused read is said in then name the same record the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the record \`${name}\` of a \`git notes merge\` that stopped`;
    // ```
    return format!("the record `{name}` of a `git notes merge` that stopped");
}

/// What:
///  Every object the two records of a stopped notes merge name here,
///  with the record that names it.
/// Why:
///  The partial commit is the merge's own work so far,
///  and it is named by nothing else:
///  a removal deletes the record with the worktree,
///  and one collection then takes the commit.
///  The reference record holds the notes reference (`ref: refs/notes/commits`),
///  which is no object name,
///  so it contributes no object and is read so that one that cannot be read is a reason to keep the worktree.
///  A worktree whose own Git directory holds neither as a file is one whose ref store keeps them elsewhere:
///  there Git is asked for the partial record alone:
///  the merge writes both in the same moment,
///  and only the partial one names a commit,
///  and the answer costs that one Git start and no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notesMergeNames(context, root, admin): [object, holder][]; // throws the reason
/// ```
pub(super) fn notes_merge_names(
    context: &GitContext,
    root: &Path,
    admin: &Path,
) -> Result<Vec<(String, String)>, String> {
    // What:     the objects these records name, each with what names it.
    // Why:      the caller reads one list of names whatever record of the worktree named each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held: [string, string][] = [];
    // ```
    let mut held: Vec<(String, String)> = Vec::new();
    for name in THE_TWO_RECORDS {
        // What:     what names this record in a sentence, which is also the reason a refused read is said in.
        // Why:      a record that cannot be read stops the removal with words that name the record itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holder = whatNamesTheRecord(name);
        // ```
        let holder: String = what_names_the_record(name);
        // What:     the record's bytes, or nothing when the worktree holds no such record as a file.
        // Why:      `?` hands a record this cannot read back to the caller as the reason the removal keeps the worktree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text: Uint8Array = readARecordOrNothing(join(admin, name), holder);
        // ```
        let text: Vec<u8> = read_a_record_or_nothing(admin.join(name).as_path(), holder.as_str())?;
        // What:     how many objects these records had named before this one was read.
        // Why:      what this record's own file named is what the difference says, and a reftable store keeps no file at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = held.length;
        // ```
        let before: usize = held.len();
        // What:     every object name in the record's text, pushed with this record as what names it.
        // Why:      the partial record holds one object name, and a file Git tore may hold a line of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pushObjectNames(held, text, holder.clone());
        // ```
        push_object_names(&mut held, text.as_slice(), holder.clone());
        // What:     whether this record's own file named an object.
        // Why:      a repository that keeps its state in reftable tables keeps no such file, so the answer there is Git's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const namedHere: boolean = held.length > before;
        // ```
        let named_here: bool = held.len() > before;
        // What:     whether this record is the partial one, its own file named nothing, and the worktree's HEAD is the
        //           line a reftable repository keeps, with the object Git names there bound to `object`.
        // Why:      a store that keeps its state in reftable tables keeps no file for this record, and Git alone can name
        //           the commit it holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name === A_PARTIAL_RECORD && !namedHere && isReftable(admin)) {
        //   const object = thePartialRecordGitNames(context, root, admin);
        //   if (object !== undefined) held.push([object, holder]);
        // }
        // ```
        if *name == A_PARTIAL_RECORD
            && !named_here
            && a_linked_worktree_of_a_reftable_repository(admin)?
            && let Some(object) = the_partial_record_git_names(context, root, admin)?
        {
            // What:     the commit Git names for the partial record, with that record as what names it.
            // Why:      this repository keeps the record in its own tables, and the record is the only name of the commit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // held.push([object, holder]);
            // ```
            held.push((object, holder));
        }
    }
    // What:     the names these two records hold, which is empty for a worktree with no notes merge record.
    // Why:      an empty answer is what lets the removal go on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return held;
    // ```
    return Ok(held);
}

/// What:
///  The object Git names for the partial record of a stopped notes merge in this worktree,
///  nothing when Git holds no such name,
///  and the reason nothing may be removed when Git cannot answer.
/// Why:
///  A repository whose ref store keeps its state in reftable tables keeps no file for that record,
///  and Git answers for it in the worktree whose own tables hold it.
///  `--verify --quiet` answers status 1 for a name this worktree does not hold,
///  which is the state of a worktree with no notes merge,
///  and every other refusal is a Git this program could not ask.
///  A Git nobody could ask may name a commit nothing here has seen,
///  so its silence keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePartialRecordGitNames(context, root, admin): string | undefined; // throws the reason
/// ```
fn the_partial_record_git_names(
    context: &GitContext,
    root: &Path,
    admin: &Path,
) -> Result<Option<String>, String> {
    // What:     the words this Git run is given: the command and its three options and the record's name.
    // Why:      `--quiet` keeps the absence of the name an answer of status 1 rather than a fatal message on standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments: string[] = ['rev-parse', '--verify', '--quiet', 'NOTES_MERGE_PARTIAL'];
    // ```
    let arguments: Vec<OsString> = [
        OsString::from("rev-parse"),
        OsString::from("--verify"),
        OsString::from("--quiet"),
        OsString::from(A_PARTIAL_RECORD),
    ]
    .to_vec();
    // What:     one Git start: where it runs, its arguments, no global prefix, and the two variables that name the
    //           worktree and its own Git directory.
    // Why:      the record belongs to this worktree, and its own tables are what GIT_DIR names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { cwd: root, args: arguments, env: { GIT_DIR: admin, GIT_WORK_TREE: root } };
    // ```
    let request: GitRequest = GitRequest {
        cwd: root.to_path_buf(),
        arguments,
        without_prefix: true,
        environment: checkout_environment(admin, root),
        ..GitRequest::default()
    };
    // What:     the start itself, with `?` turning a Git that could not run into this reading's refusal.
    // Why:      a Git nobody could ask may name the only name of a commit, so its silence keeps the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output: { code: number | undefined; stdout: Uint8Array; stderr: Uint8Array };
    // try { output = await runGit(context, request); } catch (error) { throw new Error(`... (${error})`); }
    // ```
    let output: GitOutput = match run_git(context, &request) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "the record `{A_PARTIAL_RECORD}` cannot be asked of Git in {} ({error}), so nothing proves which commit it holds",
                root.display()
            ));
        }
    };
    if output.code == Some(1) && output.stdout.is_empty() && output.stderr.is_empty() {
        // What:     no such name in this worktree, which is a worktree with no notes merge standing in it.
        // Why:      `--quiet` answers status 1 alone for a name Git does not hold, and nothing then dies with the worktree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Ok(None);
    }
    if output.code != Some(0) {
        // What:     a refusal that is not "this worktree holds no such name".
        // Why:      it may be a name this program cannot see, so the removal keeps the worktree rather than reading it as clear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the record ... Git answered ...`);
        // ```
        return Err(format!(
            "the record `{A_PARTIAL_RECORD}` cannot be asked of Git in {} ({}), so nothing proves which commit it holds",
            root.display(),
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    // What:     the object name Git printed, read as text even where a byte is no UTF-8, with the line's end trimmed and
    //           the result copied into an owned `String` (its sibling `&str` would borrow these bytes).
    // Why:      the answer is compared by shape, and a trimmed object name is what `is_an_object_name` reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named: string = new TextDecoder().decode(output.stdout).trim();
    // ```
    let named: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    if !is_an_object_name(named.as_str()) {
        // What:     a status of zero whose text is no object name.
        // Why:      this program cannot read the answer, and an unread answer may name a commit, so the worktree stays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the record ... Git named something that is no object name ...`);
        // ```
        return Err(format!(
            "the record `{A_PARTIAL_RECORD}` cannot be read of Git in {} (it answered something that is no object name), so nothing proves which commit it holds",
            root.display()
        ));
    }
    // What:     the object name Git printed, in the case Git prints object names in.
    // Why:      every comparison of object names in this folder is made in that case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return asGitPrintsAnObjectName(named);
    // ```
    return Ok(Some(as_git_prints_an_object_name(named.as_str())));
}

/// What:
///  The sentence a person reads about a commit a stopped notes merge holds,
///  or nothing when `holder` names no such record.
/// Why:
///  A branch is not what keeps this commit:
///  the merge is either committed,
///  which writes the notes reference and leaves the commit nameable,
///  or aborted,
///  which ends the merge.
///  Both commands run in the worktree the merge stands in,
///  so the sentence names it and the record the commit would go with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSentenceAStoppedNotesMergeReads(root, holder, short): string | undefined;
/// ```
pub(super) fn the_sentence_a_stopped_notes_merge_reads(
    root: &Path,
    holder: &str,
    short: &str,
) -> Option<String> {
    // What:     whether the object this sentence is asked about is the one the partial record names.
    // Why:      the other record holds a reference rather than an object, and a sentence about it would name no commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holder !== whatNamesTheRecord(A_PARTIAL_RECORD)) return undefined;
    // ```
    if holder != what_names_the_record(A_PARTIAL_RECORD) {
        // What:     no sentence of this reading, because the object is held by another record.
        // Why:      the caller then writes the sentence for the record that does name it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     the worktree's path, quoted for the shell the person copies the command into.
    // Why:      a path with a space, a quote, a dollar sign or a line break otherwise turns that command into another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted: string = shellQuote(root);
    // ```
    let quoted: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(root.as_os_str().as_encoded_bytes());
    // What:     the sentence: what names the commit, what a removal would lose, and the two commands that end the state.
    // Why:      the person has to finish or end their own merge before the worktree may go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${holder} names the commit ${short}, ...`;
    // ```
    return Some(format!(
        "{holder} names the commit {short}, and no name that outlives the worktree reaches it, so a removal would \
         delete the only name it has and `git gc --prune=now` would take it. Finish the merge with `git notes merge \
         --commit`, or end it with `git notes merge --abort`, in {quoted}, then remove the worktree again"
    ));
}

/// The controls of this reading stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_a_notes_merge_that_stopped_tests.rs"]
mod tests;
