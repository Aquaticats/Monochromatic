//! What:
//!  The branches a nested repository holds,
//!  as its own Git directory names them,
//!  read before the removal that takes the repository deletes it.
//! Why:
//!  The owner's answer of 2026-11-12 is that a nested repository that goes with the worktree is
//!  logged with its path and the tips of its branches
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`).
//!  Those tips are the one part of such a repository that no later command can find again,
//!  because the objects die with the repository every other file of it dies with.
//!  The path is what the record's own line for the directory entry already holds,
//!  so this file answers the tips,
//!  and the one fact that must never be silent,
//!  which is that they could not be read.
//!  It asks Git with the nested repository's own Git directory named,
//!  because a run that asked by directory alone would climb out of a folder that holds no repository,
//!  and answer with the worktree's own branches.
//!  Reading a nested repository is a fact of its working copy,
//!  so it is asked of the working copy's `.git`:
//!  a directory,
//!  or the file that points at one.
//!  Git reads both as the repository's own Git directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The references of the nested repository in one entry, or the reason they could not be read,
//! // and nothing at all for a folder that holds no repository of its own.
//! const refs = branchesOfTheNestedRepository(context, target, entry);
//! ```

// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::{GitContext, GitOutput, GitRequest, run_git};` imports
//           the real Git this crate starts every child through, the answer it gives, the request
//           that names one start, and the call that makes it.
// Why:      The nested repository's branches are read by the same Git the listing before them was
//           read by, started the same way.
//           A removal that cannot start Git names nothing here exactly as it names nothing there.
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
// What:     `use std::borrow::Cow;` imports "a string that may own its bytes or lend them".
// Why:      Git's answer is bytes, and `String::from_utf8_lossy` hands back either the text itself or
//           a converted copy.
//           `Cow<str>` is the one type that holds both, where a `String` would copy every answer and a
//           `&str` cannot hold the converted one at all.
//
// In TS you'd write (pseudocode):
// ```ts
// type Cow<Text> = Text | string;
// ```
use std::borrow::Cow;
// What:     `use std::ffi::OsString;` imports the owned form of an operating-system string, whose
//           borrowed sibling is `&OsStr`, and whose UTF-8-only siblings are `String` and `&str`.
// Why:      `GitRequest.arguments` holds owned words, and the Git directory is spelled into one of
//           them, so the type that can hold any path is the one this file must use.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { OsString } from '../os-string';
// ```
use std::ffi::OsString;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed filesystem path and its owned
//           sibling.
// Why:      The worktree being removed is borrowed from the caller, and the nested repository's own
//           Git directory is a path this file builds and owns.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The name of the file or directory that makes a working copy a repository of its own.
/// Why:
///  Git reads `.git` as a directory,
///  or as a file holding one `gitdir:` line.
///  A working copy whose own Git directory has gone keeps that file and that name,
///  which is the state a person leaves one in by deleting the repository it was made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_POINTER = '.git';
/// ```
const GIT_POINTER: &str = ".git";

/// What:
///  The words that list every reference a repository holds with the object each names,
///  one tab apart.
/// Why:
///  `for-each-ref` is Git's own listing of every reference below `refs/`,
///  so it answers the tips of the branches without this file knowing which of them is a branch.
///  The tab keeps a reference's name and its object apart in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REF_WORDS = ['for-each-ref', '--format=%(refname)%09%(objectname)'];
/// ```
const REF_WORDS: &[&str] = &["for-each-ref", "--format=%(refname)%09%(objectname)"];

/// What:
///  The variables that name a repository,
///  a work tree or a common directory from the environment.
/// Why:
///  The nested repository is named by `--git-dir`,
///  and a caller's own variables must not decide any part of what Git reads there,
///  because the record's whole value is that it names the repository the removal takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPOSITORY_VARIABLES = ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_COMMON_DIR'];
/// ```
const REPOSITORY_VARIABLES: &[&str] = &["GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR"];

/// What:
///  What one nested repository's branches are:
///  the references it holds with their objects,
///  or the reason Git gave nothing.
/// Why:
///  A repository that was read and one that could not be read are two answers a reader of the record
///  must be able to tell apart,
///  and neither of them is silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NestedRefs = { kind: 'refs'; refs: [string, string][] } | { kind: 'unreadable'; why: string };
/// ```
pub(crate) enum NestedRefs {
    /// What:
    ///  The references the nested repository holds,
    ///  each with the object it names,
    ///  in Git's own order.
    ///  `Vec<(String, String)>` is a growable list of pairs of owned text,
    ///  where `[(String, String)]` cannot grow and `&str` cannot own.
    /// Why:
    ///  The record names one line per reference,
    ///  in the order Git lists them,
    ///  so a person reads the branches in the order Git's own listing gives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [['refs/heads/topic', '1a2b3c']]
    /// ```
    Refs(Vec<(String, String)>),
    /// What:
    ///  The reason the nested repository's references could not be read,
    ///  as one sentence.
    /// Why:
    ///  A person reading the record meets a line that says the tips were not read,
    ///  and this is the part that says why Git gave nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'unreadable', why: 'the directory holds no .git' }
    /// ```
    Unreadable(String),
}

/// What:
///  The `.git` a directory entry of the listing would hold if that directory were a working copy with
///  a repository of its own.
/// Why:
///  The listing names a directory with a trailing slash,
///  so the repository's pointer is that entry with `.git` after it,
///  and an entry that is not a directory has no such pointer at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownGit = entry.endsWith('/') ? `${entry}.git` : undefined;
/// ```
fn own_git_pointer(entry: &str) -> Option<String> {
    let directory: &str = entry.strip_suffix('/')?;
    // What:     `format!("{directory}/{GIT_POINTER}")` builds owned text by filling the two names into
    //           a template.
    // Why:      the pointer's path is the directory's own name and `.git` below it, and it is kept as
    //           owned text because the entry is only borrowed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${directory}/.git`;
    // ```
    return Some(format!("{directory}/{GIT_POINTER}"));
}

/// What:
///  What the nested repository inside `target`'s directory `entry` holds,
///  or nothing when that directory is no working copy with a repository of its own.
/// Why:
///  The record says one thing per nested repository,
///  and a directory of the person's holds no such repository,
///  so the line that entry takes already names it.
///  Asking Git there would cost a process and say nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function branchesOfTheNestedRepository(context, target, entry): NestedRefs | undefined
/// ```
pub(crate) fn branches_of_the_nested_repository(
    context: &GitContext,
    target: &Path,
    entry: &str,
) -> Option<NestedRefs> {
    // What:     `own_git_pointer(entry)?` answers the pointer's path, and the `?` returns `None` from
    //           this function when the entry is no directory.
    // Why:      a file of the listing holds no repository, so nothing is asked about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pointer = ownGitPointer(entry); if (pointer === undefined) return undefined;
    // ```
    let pointer: String = own_git_pointer(entry)?;
    let inside: PathBuf = target.join(pointer.as_str());
    // What:     `Path::exists()` asks the filesystem whether the name is there, following a symbolic
    //           link to whatever it names.
    // Why:      a directory that holds no `.git` is no repository, and a `.git` that is there is one
    //           whether it is a directory or the file that points at one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!fs.existsSync(inside)) return undefined;
    // ```
    if !inside.exists() {
        // What:     `None` is the absent variant of `Option`, Rust's "a value or nothing" type.
        //           `None` is its siblings' absent form too (`Result` refuses with a reason, a
        //           nullable reference has no name here).
        // Why:      nothing is recorded for a directory that holds no repository of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     `OsString::from(format!(..))` builds owned operating-system text out of a `String`,
    //           and `Path::display()` writes a path as text for a person, even one that is not UTF-8.
    // Why:      `--git-dir=<path>` is one argument of the request, and Git's own spelling of that
    //           option is the only way to name another repository's Git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitDirectory = `--git-dir=${target}/${pointer}`;
    // ```
    let git_directory: OsString = OsString::from(format!(
        "--git-dir={}",
        target.join(pointer.as_str()).display()
    ));
    let mut arguments: Vec<OsString> = Vec::with_capacity(REF_WORDS.len() + 1);
    arguments.push(git_directory);
    for word in REF_WORDS {
        // What:     `OsString::from(*word)` copies borrowed operating-system text into an owned one,
        //           and `*word` reads the `&&str` a slice of `&str` hands a `for` loop as a `&str`.
        // Why:      the request's arguments are owned, and each word is a literal here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push(word);
        // ```
        arguments.push(OsString::from(*word));
    }
    // What:     the three variables that would name another repository's Git directory, its work tree
    //           or its common directory, removed from the child's environment.
    // Why:      `--git-dir` names the nested repository, and a variable the caller exported would
    //           otherwise decide part of what Git reads there, so a record could name another
    //           repository's references.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_COMMON_DIR']) delete env[name];
    // ```
    let mut unset: Vec<OsString> = Vec::new();
    for name in REPOSITORY_VARIABLES {
        unset.push(OsString::from(*name));
    }
    let request: GitRequest = GitRequest {
        cwd: target.to_path_buf(),
        arguments,
        without_prefix: true,
        unset,
        ..GitRequest::default()
    };
    // What:     `let Ok(output) = run_git(..) else { .. }` unpacks the success variant of a `Result`
    //           and leaves the function when the call failed.
    //           `run_git` starts the real Git and answers `Result<GitOutput, std::io::Error>`.
    // Why:      a Git that cannot be started names the reason instead of the branches, and the removal
    //           goes on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output; try { output = runGit(context, request); } catch { return { kind: 'unreadable', why: '…' }; }
    // ```
    let Ok(output): std::io::Result<GitOutput> = run_git(context, &request) else {
        // What:     `Some(NestedRefs::Unreadable(String::from("…")))` wraps the failure variant of the
        //           answer, with the reason as owned text.
        // Why:      the record must say the tips were not read, and a silent removal would be the state
        //           this file ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'unreadable', why: 'the Git that would list them could not be started' };
        // ```
        return Some(NestedRefs::Unreadable(String::from(
            "the Git that would list them could not be started",
        )));
    };
    // What:     `output.code` is the status Git ended with, or nothing where a signal ended it, and
    //           `Some(0)` is the one status that means it answered.
    // Why:      every other ending is "could not be read", and Git's own words are the reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (output.code !== 0) return { kind: 'unreadable', why: output.stderr };
    // ```
    if output.code != Some(0) {
        // What:     `String::from_utf8_lossy(..).trim().to_string()` reads Git's error bytes as text,
        //           drops the spaces and newlines at both ends, and copies what is left into an owned
        //           `String`.
        // Why:      Git's own reason is what a person reading the record needs, and its last newline is
        //           no part of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const said = new TextDecoder().decode(output.stderr).trim();
        // ```
        let said: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_string();
        if said.is_empty() {
            return Some(NestedRefs::Unreadable(String::from(
                "the Git that would list them answered no reason",
            )));
        }
        return Some(NestedRefs::Unreadable(said));
    }
    let text: Cow<'_, str> = String::from_utf8_lossy(output.stdout.as_slice());
    let mut refs: Vec<(String, String)> = Vec::new();
    // What:     `for line in text.lines()` walks the answer one line at a time, and `lines()` splits
    //           on a newline and leaves the newest line's terminator out.
    // Why:      one line of Git's answer is one reference with its object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) { ... }
    // ```
    for line in text.lines() {
        // What:     `line.split_once('\t')` answers the text before the first tab and the text after
        //           it, or nothing when there is no tab.
        // Why:      a line Git wrote another shape is no reference, and skipping it keeps the record to
        //           what the listing really said.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = line.indexOf('\t'); if (at < 0) continue;
        // const name = line.slice(0, at); const object = line.slice(at + 1);
        // ```
        let Some((name, object)): Option<(&str, &str)> = line.split_once('\t') else {
            continue;
        };
        if name.is_empty() || object.is_empty() {
            continue;
        }
        // What:     `.to_string()` copies borrowed text into an owned `String`, whose borrowed sibling
        //           is `&str` and whose byte sibling is `Vec<u8>`.
        // Why:      the answer this text points into is dropped when this function returns, so the
        //           record's own copy is what is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // refs.push([name, object]);
        // ```
        refs.push((name.to_string(), object.to_string()));
    }
    // What:     `Some(NestedRefs::Refs(refs))` is "there is a repository here, and these are its
    //           references", as the function's tail expression.
    // Why:      the caller writes one line per reference and nothing where the list is empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'refs', refs };
    // ```
    return Some(NestedRefs::Refs(refs));
}

/// What:
///  One line of the record for each reference the nested repository holds,
///  or the one line that says its references could not be read.
/// Why:
///  The record is one line per fact,
///  so a person meets a reference and its object on the same line,
///  and a repository Git would not answer for is a line of its own rather than a gap.
///  The first three fields are the ones every line of this record writes,
///  `at`,
///  `worktree` and `takes`,
///  spelled as the lines for other entries spell them,
///  and the reference and its object follow them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesForTheNestedRepository({ at, worktree, entry, refs }): string[]
/// ```
pub(crate) fn lines_for_the_nested_repository(
    at: &str,
    worktree: &str,
    entry: &str,
    refs: &NestedRefs,
) -> Vec<String> {
    let spelled: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(entry);
    return match refs {
        NestedRefs::Refs(held) => {
            let mut lines: Vec<String> = Vec::new();
            for (name, object) in held.iter() {
                let quoted_ref: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(name.as_str());
                let quoted_object: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(object.as_str());
                // What:     the five fields of a reference's line, filled in one template, with the
                //           newline this record ends every line with.
                // Why:      `at`, `worktree` and `takes` are the record's own opening fields, and a
                //           reader who has one of its lines can read this one the same way.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return `{"at":${at},"worktree":${worktree},"takes":${spelled},"ref":${quotedRef},"object":${quotedObject}}\n`;
                // ```
                lines.push(format!(
                    "{{\"at\":{at},\"worktree\":{worktree},\"takes\":{spelled},\"ref\":{quoted_ref},\"object\":{quoted_object}}}\n"
                ));
            }
            lines
        }
        NestedRefs::Unreadable(why) => {
            let quoted_why: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(why.as_str());
            // What:     the one line that says the references could not be read, with Git's reason in
            //           its own field.
            // Why:      a reader must be able to tell this state from a repository that holds no
            //           reference, and the reason is what says which of the two happened.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [`{"at":${at},"worktree":${worktree},"takes":${spelled},"refs":"cannot be read","why":${quotedWhy}}\n`];
            // ```
            vec![format!(
                "{{\"at\":{at},\"worktree\":{worktree},\"takes\":{spelled},\"refs\":\"cannot be read\",\"why\":{quoted_why}}}\n"
            )]
        }
    };
}

/// What:
///  Every line the nested repository inside one directory entry of the listing takes into the record.
/// Why:
///  The caller walks the listing one entry at a time,
///  writes the entry's own line as it always has,
///  so the one call it makes for the tips,
///  and for the reason they were not read,
///  is here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = nestedRepositoryLines({ context, target, at, worktree, entry });
/// ```
pub(crate) fn nested_repository_lines(
    context: &GitContext,
    target: &Path,
    at: &str,
    worktree: &str,
    entry: &str,
) -> Vec<String> {
    // What:     `let Some(found) = .. else { .. }` unpacks the present variant of an `Option` and
    //           leaves the function when there is none.
    // Why:      a directory that holds no repository of its own writes no line here, because the
    //           entry's own line already names it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = branchesOfTheNestedRepository(context, target, entry);
    // if (found === undefined) return [];
    // ```
    let Some(found): Option<NestedRefs> = branches_of_the_nested_repository(context, target, entry)
    else {
        return Vec::new();
    };
    return lines_for_the_nested_repository(at, worktree, entry, &found);
}

/// Controls of the words this file writes stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_nested_repository_tests.rs"]
mod tests;
