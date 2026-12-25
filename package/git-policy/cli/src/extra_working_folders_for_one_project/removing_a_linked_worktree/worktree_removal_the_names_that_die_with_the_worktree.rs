//! What:
//!  The names a worktree's own Git directory holds that a removal deletes with it:
//!  the references Git keeps for one worktree,
//!  every object a log below `logs` names,
//!  and every object the records of an operation that stopped name.
//! Why:
//!  A removal deletes the worktree's own Git directory,
//!  and with it every name that can reach an object kept there:
//!  a reference Git keeps per worktree,
//!  the `HEAD` reflog,
//!  which names the commit after every amend,
//!  reset and rebase made in the worktree,
//!  and the records of a rebase,
//!  an `am`,
//!  a cherry-pick and a bisect that stopped.
//!  These names are what the question about the stranded work is asked about,
//!  and they are read together because they are one answer:
//!  every object a removal would leave named by nothing is one of these.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held: [object, holder][] = namesThatDieWithTheWorktree(context, root, admin); // throws the reason
//! const kept: [name, object][] = perWorktreeReferences(context, root, admin); // throws the reason
//! ```

// What:     `use super::worktree_removal_the_lines_of_a_reflog::{complete_lines, is_a_reflog_file_name,
//           reflog_line_names};` imports the lines of a text Git reads, whether a file name is one Git reads as a reflog,
//           and the two object names one line holds.
// Why:      A log below a worktree's own Git directory is read exactly as the repository's logs are read, so no second
//           reading of a reflog line is written here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { completeLines, isAReflogFileName, reflogLineNames } from './worktree_removal_the_lines_of_a_reflog';
// ```
use super::worktree_removal_the_lines_of_a_reflog::{
    complete_lines,
    is_a_reflog_file_name,
    reflog_line_names,
};
// What:     `use super::worktree_removal_what_a_record_holds::{NAME_RECORD_LIMIT, as_git_prints_an_object_name,
//           push_object_names, read_a_record_or_nothing, refusal_words};` imports the bound one record is read under, the
//           case Git prints an object name in, the object names one record's text holds, the read of one record that may
//           not be there, and the words a refused read is said in.
// Why:      The records of an operation that stopped are read the way every other record of this proof is read, so no
//           second reader of a record is written here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NAME_RECORD_LIMIT, asGitPrintsAnObjectName, pushObjectNames, readARecordOrNothing, refusalWords } from './worktree_removal_what_a_record_holds';
// ```
use super::worktree_removal_what_a_record_holds::{
    NAME_RECORD_LIMIT,
    as_git_prints_an_object_name,
    push_object_names,
    read_a_record_or_nothing,
    refusal_words,
};
// What:     `use super::worktree_removal_the_objects_a_fetch_head_names::objects_a_fetch_head_names;`
//           imports the reading of a `FETCH_HEAD` line's object and address.
// Why:      a line fetched from a network remote is no reason to keep a landed worktree, while a local path and an
//           unreadable line still are, and that decision needs the line's address.
//
// In TS you'd write (pseudocode):
// ```ts
// import { objectsAFetchHeadNames } from './worktree_removal_the_objects_a_fetch_head_names';
// ```
use super::worktree_removal_the_objects_a_fetch_head_names::objects_a_fetch_head_names;
// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::{GitContext, GitOutput, GitRequest, run_git};` imports how a Git is started and
//           what it answers.
// Why:      The references Git keeps for one worktree are named only by Git, because it alone knows which namespaces those
//           are, so that one question is put to it.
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
// Why:      The references Git keeps per worktree are read from that worktree's own Git directory, which the caller's
//           directory is not.
//
// In TS you'd write (pseudocode):
// ```ts
// import { checkoutEnvironment } from './worktree_ladder_target';
// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::checkout_environment;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_notes_merge_that_stopped::notes_merge_names;` imports the objects the records
//           of a `git notes merge` that stopped name.
// Why:      Those records sit in the worktree's own Git directory like the others, so they are one more name dying with
//           the worktree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { notesMergeNames } from './worktree_removal_a_notes_merge_that_stopped';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_notes_merge_that_stopped::notes_merge_names;
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      A Git argument is an `OsString`, because a path may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; a path is bytes that need not be text.
// ```
use std::ffi::OsString;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      A worktree's two directories are lent to the reading, and each file found below one is kept as an owned path
//           so the list can be sorted and walked.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path, PathBuf } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// The records a worktree's own Git directory keeps directly that can name an object.
/// Why:
///  Each is Git's own record of an operation,
///  and a removal deletes it with the directory:
///  `ORIG_HEAD` after a reset or a rebase,
///  `MERGE_HEAD` of a merge that stopped,
///  `CHERRY_PICK_HEAD` and `REVERT_HEAD`,
///  `REBASE_HEAD` of a stopped rebase,
///  `MERGE_AUTOSTASH` of a merge whose autostash waits,
///  `BISECT_LOG`,
/// `BISECT_EXPECTED_REV` and `BISECT_START` of a bisect,
///  and `FETCH_HEAD` is read on its own for the address each line came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMING_RECORDS = ['ORIG_HEAD', 'MERGE_HEAD', 'CHERRY_PICK_HEAD', 'REVERT_HEAD', 'REBASE_HEAD', 'MERGE_AUTOSTASH', 'BISECT_LOG', 'BISECT_EXPECTED_REV', 'BISECT_START'];
/// ```
const NAMING_RECORDS: &[&str] = &[
    "ORIG_HEAD",
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "REBASE_HEAD",
    "MERGE_AUTOSTASH",
    "BISECT_LOG",
    "BISECT_EXPECTED_REV",
    "BISECT_START",
];

/// The records inside the directories an operation in progress keeps,
/// with the directory each stands in.
/// Why:
///  A rebase,
/// an `am`,
/// a cherry-pick of several commits and a bisect keep their place in a directory,
///  and these are the files there that name a commit;
///  the messages and patch bodies beside them are text a person wrote,
///  and a name read out of those would keep a worktree for a commit nothing names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMING_RECORD_FILES = [['rebase-merge', 'onto'], ['rebase-merge', 'orig-head'], ...];
/// ```
const NAMING_RECORD_FILES: &[(&str, &str)] = &[
    ("rebase-merge", "onto"),
    ("rebase-merge", "orig-head"),
    ("rebase-merge", "stopped-sha"),
    ("rebase-merge", "git-rebase-todo"),
    ("rebase-merge", "git-rebase-todo.backup"),
    ("rebase-merge", "done"),
    ("rebase-merge", "dropped"),
    ("rebase-merge", "rewritten-list"),
    ("rebase-merge", "autostash"),
    ("rebase-apply", "onto"),
    ("rebase-apply", "orig-head"),
    ("rebase-apply", "rewritten"),
    ("rebase-apply", "autostash"),
    ("sequencer", "head"),
    ("sequencer", "todo"),
    ("sequencer", "abort-safety"),
];

/// What:
///  The references Git keeps in one worktree,
///  with the object each names.
/// Why:
///  Those references live in the worktree's own Git directory and the removal deletes them,
///  so an object they alone name dies with it,
///  and a person's `refs/worktree/person-keep` is the ordinary way to be in that state.
///  A directory holding no reference has none,
///  and asking Git there would cost a process for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function perWorktreeReferences(context, root, admin): [name, object][]; // throws the reason
/// ```
pub(super) fn per_worktree_references(
    context: &GitContext,
    root: &Path,
    admin: &Path,
) -> Result<Vec<(String, String)>, String> {
    if !admin.join("refs").is_dir() && !admin.join("packed-refs").exists() {
        return Ok(Vec::new());
    }
    let arguments: Vec<OsString> = [
        OsString::from("for-each-ref"),
        OsString::from("--format=%(refname)%09%(objectname)"),
        OsString::from("refs/worktree"),
        OsString::from("refs/bisect"),
        OsString::from("refs/rewritten"),
    ]
    .to_vec();
    let request: GitRequest = GitRequest {
        cwd: root.to_path_buf(),
        arguments,
        without_prefix: true,
        environment: checkout_environment(admin, root),
        ..GitRequest::default()
    };
    let output: GitOutput = match run_git(context, &request) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "the references this worktree keeps cannot be listed ({error})"
            ));
        }
    };
    if output.code != Some(0) {
        return Err(format!(
            "the references this worktree keeps cannot be listed ({})",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut found: Vec<(String, String)> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let Some((name, object)) = line.split_once('\t') else {
            continue;
        };
        if object.is_empty() {
            continue;
        }
        found.push((name.to_owned(), as_git_prints_an_object_name(object)));
    }
    return Ok(found);
}

/// What:
///  Every object a worktree's own Git directory names in a log or a record that a removal deletes with it,
///  with the record that names it.
/// Why:
///  These are the names a reflog is:
///  the `HEAD` reflog after an amend,
///  a reset or a rebase in the worktree,
///  a reference's own log,
///  and the records of an operation that stopped.
///  A log line Git would not read as a reflog entry names nothing,
///  so a file whose lines Git cannot read is no proof that nothing is lost there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesThatDieWithTheWorktree(context, root, admin): [object, holder][]; // throws the reason
/// ```
pub(super) fn names_that_die_with_the_worktree(
    context: &GitContext,
    root: &Path,
    admin: &Path,
    remote_fetch_is_no_reason: bool,
) -> Result<Vec<(String, String)>, String> {
    let mut held: Vec<(String, String)> = Vec::new();
    let logs = match files_beneath(admin.join("logs").as_path()) {
        Ok(logs) => logs,
        Err(error) => {
            return Err(format!(
                "nothing proves which logs of the worktree would go with it ({error})"
            ));
        }
    };
    for path in logs {
        let Some(name) = path.file_name() else {
            continue;
        };
        if !is_a_reflog_file_name(name.as_encoded_bytes()) {
            continue;
        }
        let holder: String = log_holder(admin, path.as_path());
        let text: Vec<u8> =
            match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file(
                path.as_path(),
                NAME_RECORD_LIMIT,
            ) {
                Ok(text) => text,
                Err(refusal) => {
                    return Err(format!(
                        "{holder} cannot be read ({}), so nothing proves which commit it holds",
                        refusal_words(&refusal)
                    ));
                }
            };
        for line in complete_lines(text.as_slice()) {
            let Some((old, new)) = reflog_line_names(line) else {
                continue;
            };
            for object in [old, new] {
                let mut all_zero: bool = true;
                for byte in object.bytes() {
                    if byte != b'0' {
                        all_zero = false;
                        break;
                    }
                }
                if all_zero {
                    continue;
                }
                held.push((object, holder.clone()));
            }
        }
    }
    for name in NAMING_RECORDS {
        let holder: String = format!("the record `{name}`");
        let text: Vec<u8> = read_a_record_or_nothing(admin.join(name).as_path(), holder.as_str())?;
        push_object_names(&mut held, text.as_slice(), holder);
    }
    // What:     the objects the understood lines of `FETCH_HEAD` name, in the order Git wrote them.
    // Why:      a line from a path on this computer keeps the worktree, a network line does not for a landed one, and an
    //           unreadable line keeps it as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fetchHolder = 'the record `FETCH_HEAD`';
    // const fetchText = readARecordOrNothing(admin.join('FETCH_HEAD'), fetchHolder);
    // for (const object of objectsAFetchHeadNames(fetchText, remoteFetchIsNoReason)) held.push([object, fetchHolder]);
    // ```
    let fetch_holder: String = String::from("the record `FETCH_HEAD`");
    let fetch_text: Vec<u8> = read_a_record_or_nothing(
        admin.join("FETCH_HEAD").as_path(),
        fetch_holder.as_str(),
    )?;
    let fetch_objects: Vec<String> =
        objects_a_fetch_head_names(fetch_text.as_slice(), remote_fetch_is_no_reason)
            .map_err(|reason| return format!("{fetch_holder} {reason}"))?;
    for object in fetch_objects {
        held.push((object, fetch_holder.clone()));
    }
    for &(directory, name) in NAMING_RECORD_FILES {
        let holder: String = format!("the record `{directory}/{name}`");
        let text: Vec<u8> =
            read_a_record_or_nothing(admin.join(directory).join(name).as_path(), holder.as_str())?;
        push_object_names(&mut held, text.as_slice(), holder);
    }
    // What:     the objects the records of a `git notes merge` that stopped name, which is the merged notes commit so far.
    // Why:      a worktree in that state is clean, so nothing else of the proof refuses, and the record that names the
    //           commit goes with the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // held.push(...notesMergeNames(admin));
    // ```
    held.append(&mut notes_merge_names(context, root, admin)?);
    return Ok(held);
}

/// What:
///  The words for the log at `path`,
///  as the person reads them in a sentence.
/// Why:
///  The `HEAD` reflog is the one whose loss a person understands at once,
///  and every other log is named by the reference it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logHolder(admin, path): string;
/// ```
fn log_holder(
    admin: &Path,
    path: &Path,
) -> String {
    let shown: &Path = path.strip_prefix(admin).unwrap_or(path);
    let text: String = shown.display().to_string();
    return match text.as_str() {
        "logs/HEAD" => String::from("its HEAD reflog"),
        _ => format!("the log `{text}`"),
    };
}

/// What:
///  Every file below `directory`,
///  in a stable order,
///  or nothing when the directory is not there.
/// Why:
///  The logs and the records of an operation sit at a depth Git chose,
///  and a worktree that never made one has no directory at all,
///  which is no reason to refuse anything.
///  Any other failure of the look may hide a log that names a commit,
///  so it is the reason the removal stops rather than a name quietly passed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesBeneath(directory): string[]; // throws the reason a directory could not be read
/// ```
pub(super) fn files_beneath(directory: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found: Vec<PathBuf> = Vec::new();
    let listing = match std::fs::read_dir(directory) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(found),
        // A path that is no directory holds no file, and is no reason to refuse.
        Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => return Ok(found),
        Err(error) => return Err(error),
    };
    let mut entries: Vec<(OsString, PathBuf)> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = listed?;
        let path: PathBuf = entry.path();
        entries.push((entry.file_name(), path));
    }
    // A stable order, so one record's sentence comes before another's however the directory is listed.
    entries.sort();
    for (_, path) in entries {
        match std::fs::symlink_metadata(path.as_path()) {
            Ok(metadata) if metadata.is_dir() => found.append(&mut files_beneath(path.as_path())?),
            Ok(_) => found.push(path),
            // A name that went between the listing and this look names no file, and any other failure may hide a log
            // that names a commit.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
    }
    return Ok(found);
}
