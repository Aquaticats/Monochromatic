//! What:
//!  The commit a worktree's `HEAD` names,
//!  when it names one:
//!  read from the record itself where the record names a commit,
//!  and asked of Git where a repository keeping its references in reftable tables
//!  writes a line in that record which names no branch.
//! Why:
//!  A detached `HEAD` is the one record that says which commit the worktree is on,
//!  and a removal deletes that record with the worktree's own Git directory,
//!  so a commit nothing else names goes at the first collection.
//!  Which records name a commit is not one shape:
//!  a repository whose references are files keep the object name or the branch's reference in `HEAD`,
//!  while a reftable repository keeps `ref: refs/heads/.invalid` in a linked worktree's record whatever its state,
//!  because that backend keeps the state in the worktree's own tables.
//!  A reader that takes every `ref: ` line for a branch never asks about the commit of a worktree detached there,
//!  and one that refuses that line keeps every ordinary worktree of such a repository.
//!  Git answers the question in both stores,
//!  so the one shape the record cannot answer is put to Git
//!  (`package/git-policy/cli/doc/object-database-and-a-reftable-ref-store.md`,
//!  which records that line and that a component starting with a dot is not a listable ref name).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held: string | undefined = detachedHead(context, root, admin); // throws the reason nothing may be removed
//! ```

// What:     `use super::worktree_removal_what_a_record_holds::{NAME_RECORD_LIMIT, as_git_prints_an_object_name,
//           is_an_object_name, refusal_words};` imports the bound one record is read under, the case Git prints an object
//           name in, the shape an object name has, and the words a refused read is said in.
// Why:      This reading was one function of `worktree_removal_keeps_git_work.rs`, and the questions a record is read
//           with are asked the same way by both readers, so they stand in one file both use.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NAME_RECORD_LIMIT, asGitPrintsAnObjectName, isAnObjectName, refusalWords } from './worktree_removal_what_a_record_holds';
// ```
/// Import the question whether the environment names another store for references or objects.
/// What:
///  A function of this package;
///  it reads three variables of Git's.
/// Why:
///  The record of a worktree does not name its commit when the ref store is moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { environmentNamesAnotherStore } from './whether-the-refs-or-objects-are-kept-elsewhere';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::environment_names_another_store;
use super::worktree_removal_what_a_record_holds::{
    NAME_RECORD_LIMIT,
    as_git_prints_an_object_name,
    is_an_object_name,
    refusal_words,
};
// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::{GitContext, GitOutput, GitRequest, run_git};` imports how a Git is started and
//           what it answers.
// Why:      One shape of `HEAD` is Git's to read, so this file starts Git for that shape alone.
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
// Why:      The commit is read from the worktree's own Git directory, and the caller's directory is another worktree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { checkoutEnvironment } from './worktree_ladder_target';
// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::checkout_environment;
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      A Git argument is an `OsString`, because a path may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; a path is bytes that need not be text.
// ```
use std::ffi::OsString;
// What:     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
// Why:      The worktree and its Git directory are lent to the question, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  The line a reftable repository keeps in a linked worktree's own `HEAD` file,
///  whatever state that worktree is in.
/// Why:
///  That backend keeps a linked worktree's `HEAD` in the worktree's own reftable tables,
///  so the record holds a reference name no branch can carry instead of the name the worktree is on:
///  a ref name whose component starts with a dot is not a valid name,
///  which is why no branch answers to it.
///  Measured with Git 2.56.1:
///  a worktree added with `--detach` and one added on a branch both keep this line,
///  while `git rev-parse HEAD` names the commit in both,
///  `git symbolic-ref --quiet HEAD` answers the branch in the second and exits 1 in the first,
///  and a files repository keeps the branch's reference or the commit's object name in the record instead.
///  So this line is the one shape the record cannot answer on its own,
///  in either state of the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LINKED_WORKTREES_HEAD_IN_A_REFTABLE_REPOSITORY = 'ref: refs/heads/.invalid';
/// ```
const A_LINKED_WORKTREES_HEAD_IN_A_REFTABLE_REPOSITORY: &str = "ref: refs/heads/.invalid";

/// What:
///  Whether this worktree's own Git directory belongs to a repository whose ref store keeps its state in reftable tables,
///  told by the line that worktree keeps in `HEAD`.
/// Why:
///  A repository that keeps its state in those tables writes no file for a record another store keeps as one,
///  and the line is the sign this file's own reading of `HEAD` already uses,
///  so no second way of knowing a ref store is written.
///  Measured with Git 2.56.1:
///  a linked worktree of such a repository keeps `ref: refs/heads/.invalid` in its `HEAD` whatever state it is in,
///  while a files repository keeps the branch's reference or the commit's object name there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const elsewhere: boolean = aLinkedWorktreeOfAReftableRepository(admin); // throws the reason HEAD cannot be read
/// ```
pub(super) fn a_linked_worktree_of_a_reftable_repository(admin: &Path) -> Result<bool, String> {
    // What:     the bytes of this worktree's own `HEAD` record, under the bound every record of a worktree is read under.
    // Why:      the line it holds is the one sign this folder knows a ref store by, and a record that cannot be read proves
    //           nothing about where the state of an operation stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Uint8Array = readRegularFile(join(admin, 'HEAD'), NAME_RECORD_LIMIT);
    // ```
    let bytes: Vec<u8> = match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file(
        admin.join("HEAD").as_path(),
        NAME_RECORD_LIMIT,
    ) {
        Ok(bytes) => bytes,
        Err(refusal) => {
            return Err(format!(
                "the record HEAD at {} cannot be read ({}), so nothing proves where this worktree keeps the records of an operation",
                admin.display(),
                refusal_words(&refusal)
            ));
        }
    };
    // What:     the record's bytes as text, with `?` turning a byte that is no UTF-8 into this reading's refusal.
    // Why:      the line is compared with the one a reftable repository writes, and a record this cannot read may belong to
    //           such a repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text: string = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    // ```
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            return Err(String::from(
                "a HEAD this program cannot read may belong to a repository that keeps its state in reftable tables",
            ));
        }
    };
    // What:     whether the record's one line is the line a reftable repository writes in a linked worktree.
    // Why:      that is the sign, and the line's own end is not part of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.trimEnd() === A_LINKED_WORKTREES_HEAD_IN_A_REFTABLE_REPOSITORY;
    // ```
    return Ok(text.trim_end() == A_LINKED_WORKTREES_HEAD_IN_A_REFTABLE_REPOSITORY);
}

/// What:
///  The commit a worktree's `HEAD` names when it names a commit,
///  nothing when it names a branch,
///  and the reason nothing may be removed when it names neither.
/// Why:
///  A detached `HEAD` is the one record that says which commit the worktree is on,
///  and Git's own removal deletes that record with the directory.
///  A `HEAD` that names neither a branch nor an object name is a record a killed writer can leave torn,
///  and it may name a commit this program cannot see,
///  so it is the reason the removal keeps the worktree rather than an answer of "not detached".
///  What a reftable repository writes costs one Git start and nothing else in this reading:
///  in a files repository a record that names a branch,
///  a commit,
///  or neither is answered from the one file look,
///  and in a reftable repository every linked worktree keeps the line Git alone can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detachedHead(context, root, admin): string | undefined; // throws the reason
/// ```
pub(crate) fn detached_head(
    context: &GitContext,
    root: &Path,
    admin: &Path,
) -> Result<Option<String>, String> {
    let bytes: Vec<u8> = match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file(
        admin.join("HEAD").as_path(),
        NAME_RECORD_LIMIT,
    ) {
        Ok(bytes) => bytes,
        Err(refusal) => {
            return Err(format!(
                "the record that names the worktree's branch cannot be read ({}), so nothing proves which commit it holds",
                refusal_words(&refusal)
            ));
        }
    };
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            return Err(String::from(
                "a HEAD this program cannot read may name a commit of its own",
            ));
        }
    };
    let line: &str = text.trim_end();
    // Under a variable that moves the ref store the record is not the `HEAD` Git reads, so Git is asked then too.
    if line == A_LINKED_WORKTREES_HEAD_IN_A_REFTABLE_REPOSITORY || environment_names_another_store()
    {
        // What:     the line a reftable repository writes in a linked worktree's record, in either state of that worktree.
        // Why:      that backend keeps the state in the worktree's own tables, so the commit this worktree is on is Git's to
        //           answer, and a removal would otherwise read the line as a branch that outlives it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return theCommitGitSaysTheWorktreeIsOn(context, root, admin);
        // ```
        return Ok(Some(the_commit_git_says_the_worktree_is_on(
            context, root, admin,
        )?));
    }
    if line.starts_with("ref: ") {
        // What:     a `HEAD` that names a branch, which outlives the worktree.
        // Why:      the commits of that branch are kept by the branch, whatever this worktree holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Ok(None);
    }
    if is_an_object_name(line) {
        // What:     a `HEAD` that names an object directly, which is what "detached" means.
        // Why:      no branch holds that commit, so this record is the only name of it here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return line.toLowerCase();
        // ```
        return Ok(Some(as_git_prints_an_object_name(line)));
    }
    return Err(format!(
        "the record HEAD at {} names neither a branch nor a commit, so nothing proves which commit it holds and a removal could delete the only name of one",
        admin.display()
    ));
}

/// What:
///  The commit Git says the worktree's `HEAD` is on,
///  asked in the worktree's own Git directory.
/// Why:
///  `rev-parse HEAD` answers in both stores,
///  and it reads the worktree the two variables name rather than the directory this process runs in.
///  `symbolic-ref --quiet HEAD` would answer which branch the worktree is on rather than which commit,
///  with one more Git start,
///  and the commit alone decides whether anything dies with the removal,
///  so it is not asked.
///  A Git that exits nonzero,
///  or names something that is no object name,
///  is the reason the removal keeps the worktree:
///  its answer may be a commit this program cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCommitGitSaysTheWorktreeIsOn(context, root, admin): string; // throws the reason
/// ```
fn the_commit_git_says_the_worktree_is_on(
    context: &GitContext,
    root: &Path,
    admin: &Path,
) -> Result<String, String> {
    // What:     the two words this Git run is given, as owned `OsString`s: the subcommand and its operand.
    // Why:      a request takes its arguments after the global prefix, so the subcommand is an argument here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments: string[] = ['rev-parse', 'HEAD'];
    // ```
    let arguments: Vec<OsString> = [OsString::from("rev-parse"), OsString::from("HEAD")].to_vec();
    // What:     one Git start: where it runs, its arguments, no global prefix, and the two variables that name the
    //           worktree and its own Git directory.
    // Why:      `rev-parse HEAD` reads the worktree those variables name, whatever directory this process is in.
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
    // What:     the start itself, with `?` handing a start that could not run back to the caller as this reading's
    //           refusal: a Git nobody could ask may be a commit nothing here has seen.
    // Why:      the answer is the one record of that commit, and a refusal keeps the worktree rather than losing it.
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
                "the commit the worktree's HEAD names cannot be asked of Git ({error})"
            ));
        }
    };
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
    if output.code == Some(0) && is_an_object_name(named.as_str()) {
        // What:     the object name Git printed for `HEAD`.
        // Why:      this is the commit the worktree's own record stands for, and the removal must ask whether any name
        //           that outlives the worktree reaches it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return named.toLowerCase();
        // ```
        return Ok(as_git_prints_an_object_name(named.as_str()));
    }
    return Err(format!(
        "the record HEAD at {} holds the line a reftable repository writes in a linked worktree, and Git could not name the commit it stands for, so nothing proves which commit the worktree holds",
        admin.display()
    ));
}

/// The controls of this reading stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_detached_head_tests.rs"]
mod tests;
