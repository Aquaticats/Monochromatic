//! What:
//!  The candidates no name that survives the removal reaches:
//!  what Git says each one is,
//!  the context a question carrying its input in a file needs,
//!  and the one walk that answers for all of them at once.
//! Why:
//!  A record can name an object a collection already took,
//!  and asking a commit question about a missing object proves nothing;
//!  a tree or a blob is no commit,
//!  and reachability answers for a commit alone,
//!  so the kind of each candidate decides which question is asked.
//!  The walk then takes the dying names as its tips and the surviving names as its exclusions,
//!  which is the question a removal's guard asks:
//!  an object any name that survives reaches is kept by Git's own collection,
//!  and one only a dying name reaches goes at the first collection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kinds: [object, kind][] = kindsOf(context, commonDir, root, candidates); // throws the reason
//! const stranded: string[] = objectsNoSurvivingNameReaches(context, commonDir, root, candidates); // throws the reason
//! ```

// What:     `use super::worktree_removal_the_names_that_survive_it::surviving_names;` imports the names that outlive the
//           removal, which are the exclusions of the walk.
// Why:      The walk is only a question about what dies if the names that stay are taken out of it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { survivingNames } from './worktree_removal_the_names_that_survive_it';
// ```
use super::worktree_removal_the_names_that_survive_it::surviving_names;
// What:     `use super::worktree_removal_what_a_record_holds::as_git_prints_an_object_name;` imports the case Git prints
//           an object name in.
// Why:      A name Git printed and a name read from a record are compared as Git compares them, so every name this file
//           hands back is written the way Git writes it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asGitPrintsAnObjectName } from './worktree_removal_what_a_record_holds';
// ```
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
/// function objectsNoSurvivingNameReaches(context, commonDir, candidates): string[]; // throws the reason
/// ```
pub(super) fn objects_no_surviving_name_reaches(
    context: &GitContext,
    common_dir: &Path,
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
    let surviving: Vec<String> = surviving_names(context, common_dir)?;
    for name in surviving {
        input.push('^');
        input.push_str(name.as_str());
        input.push('\n');
    }
    let mut reached: Vec<String> = Vec::new();
    if tips > 0 {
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
