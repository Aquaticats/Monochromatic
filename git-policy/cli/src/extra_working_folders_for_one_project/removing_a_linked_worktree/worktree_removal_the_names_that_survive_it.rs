//! What:
//!  The names that outlive a removal of a worktree:
//!  every reference outside the namespaces Git keeps per worktree,
//!  and every object a log under the repository's common Git directory names in an entry Git's own expiry keeps.
//! Why:
//!  Git's collection reads the references and the logs of the repository,
//!  so a commit any of those reaches is kept however many names dying with the worktree also hold it.
//!  The question a removal asks is therefore two-sided,
//!  and this is the side that survives:
//!  without it every object a worktree's own state names would read as stranded,
//!  and every removal of a worktree holding an ordinary commit would be refused.
//!  A reference is given to Git by its name so Git peels a tag itself,
//!  and an entry below `logs` counts only while Git's own expiry keeps it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const surviving: string[] = survivingNames(context, commonDir, root); // throws the reason
//! const logs: OneLog[] = theLogsOfTheCommonDirectory(commonDir); // throws the reason
//! ```

// What:     `use super::worktree_removal_the_entries_gits_own_expiry_keeps::the_entries_git_keeps;` imports the question
//           put to `git reflog expire --dry-run` about the entries of the repository's logs.
// Why:      Which entries outlive the worktree is Git's own setting to apply, so the one question that answers it is asked
//           here rather than a rule about entry ages written in this crate.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theEntriesGitKeeps } from './worktree_removal_the_entries_gits_own_expiry_keeps';
// ```
use super::worktree_removal_the_entries_gits_own_expiry_keeps::the_entries_git_keeps;
// What:     `use super::worktree_removal_the_lines_of_a_reflog::{complete_lines, is_a_reflog_file_name,
//           reflog_line_names, the_message_of_a_reflog_line};` imports the lines of a text Git reads, whether a file name
//           is one Git reads as a reflog, the two object names one line holds, and the message beside them.
// Why:      The repository's logs are read line for line exactly as a worktree's own logs are read, and the message of an
//           entry is what ties Git's answer to the entry it judged.
//
// In TS you'd write (pseudocode):
// ```ts
// import { completeLines, isAReflogFileName, reflogLineNames, theMessageOfAReflogLine } from './worktree_removal_the_lines_of_a_reflog';
// ```
use super::worktree_removal_the_lines_of_a_reflog::{
    complete_lines,
    is_a_reflog_file_name,
    reflog_line_names,
    the_message_of_a_reflog_line,
};
// What:     `use super::worktree_removal_the_names_that_die_with_the_worktree::files_beneath;` imports the walk of every
//           file below a directory, in a stable order.
// Why:      A log may sit at any depth below `logs`, and a directory that is not there is no reason to refuse, which is
//           the same walk the worktree's own records are found by.
//
// In TS you'd write (pseudocode):
// ```ts
// import { filesBeneath } from './worktree_removal_the_names_that_die_with_the_worktree';
// ```
use super::worktree_removal_the_names_that_die_with_the_worktree::files_beneath;
// What:     `use super::worktree_removal_what_a_record_holds::NAME_RECORD_LIMIT;` imports the bound one record is read
//           under.
// Why:      A log is one of those records, so it is read under the same bound rather than a second number.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NAME_RECORD_LIMIT } from './worktree_removal_what_a_record_holds';
// ```
use super::worktree_removal_what_a_record_holds::NAME_RECORD_LIMIT;
// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::{GitContext, GitOutput, GitRequest, run_git};` imports how a Git is started and
//           what it answers.
// Why:      The references of this repository and its reflog entries are named only by Git, so both questions are put to
//           it.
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
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      A Git argument is an `OsString`, because a path may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; a path is bytes that need not be text.
// ```
use std::ffi::OsString;
// What:     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
// Why:      The repository's common Git directory and the worktree are lent to these readings, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// The start of every reference namespace Git keeps in one worktree rather than in the repository.
/// Why:
///  Git's own list (`REFS_PER_WORKTREE` in Git's `refs.c`) is these three namespaces,
///  and a removal deletes all of them with the worktree's own Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PER_WORKTREE_PREFIXES = ['refs/worktree/', 'refs/bisect/', 'refs/rewritten/'];
/// ```
const PER_WORKTREE_PREFIXES: &[&str] = &["refs/worktree/", "refs/bisect/", "refs/rewritten/"];

/// What:
///  The names that outlive a removal of the worktree,
///  from references Git has just listed:
///  every reference outside the namespaces Git keeps per worktree,
///  and every object a reflog under the common Git directory names in an entry Git's own expiry keeps.
/// Why:
///  Git's collection reads the references and the logs of the repository,
///  and a commit any of those reaches is kept however many dying names also hold it.
///  A reference is given by its name,
///  so Git peels a tag itself,
///  and an entry below `logs` counts only while Git's own expiry keeps it,
///  because the collection expires entries before it works out what to keep,
///  so an entry its expiry takes keeps nothing.
///  The caller lists the references so that a failed question can be answered by listing again and comparing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function survivingNames(context, commonDir, references): string[]; // throws the reason
/// ```
pub(super) fn surviving_names(
    context: &GitContext,
    common_dir: &Path,
    references: &[String],
) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = Vec::new();
    for one in references {
        // What:     the references Git keeps per worktree, which die with it.
        // Why:      they live in the worktree's own Git directory, so they name nothing that outlives the removal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (PER_WORKTREE_PREFIXES.some((prefix) => one.startsWith(prefix))) continue;
        // ```
        let mut per_worktree: bool = false;
        for prefix in PER_WORKTREE_PREFIXES.iter() {
            if one.starts_with(prefix) {
                per_worktree = true;
                break;
            }
        }
        if per_worktree {
            continue;
        }
        names.push(one.clone());
    }
    names.append(&mut surviving_log_names(context, common_dir, references)?);
    return Ok(names);
}

/// What:
///  The names of every reference Git lists for the common Git directory,
///  the ones it keeps per worktree among them.
/// Why:
///  The names that outlive a removal are the references outside the per-worktree namespaces,
///  and Git's own expiry is asked about one reference at a time,
///  so a log is asked about only where the reference it belongs to is one Git names.
///  The common Git directory is named explicitly,
///  so a worktree whose `.git` is a whole copied repository still asks the repository it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function referenceNames(context, commonDir): string[]; // throws the reason
/// ```
pub(super) fn reference_names(
    context: &GitContext,
    common_dir: &Path,
) -> Result<Vec<String>, String> {
    let arguments: Vec<OsString> = [
        OsString::from("--git-dir"),
        common_dir.as_os_str().to_os_string(),
        OsString::from("for-each-ref"),
        OsString::from("--format=%(refname)"),
    ]
    .to_vec();
    let request: GitRequest = GitRequest {
        cwd: common_dir.to_path_buf(),
        arguments,
        without_prefix: true,
        ..GitRequest::default()
    };
    let output: GitOutput = match run_git(context, &request) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "nothing proves which references this repository names ({error})"
            ));
        }
    };
    if output.code != Some(0) {
        return Err(format!(
            "nothing proves which references this repository names ({})",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut names: Vec<String> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let name: &str = line.trim();
        if name.is_empty() {
            continue;
        }
        names.push(name.to_owned());
    }
    return Ok(names);
}

/// What:
///  The objects the common Git directory's reflogs name in the entries Git's own expiry keeps.
/// Why:
///  Git's collection keeps what a reflog names,
///  and the reflog of a branch is where the commits an amend or a rebase took off it stay named.
///  An entry's own time decides that,
///  not the shape of its line:
///  the collection takes every entry older than the repository's `gc.reflogExpire`,
///  and every entry older than its `gc.reflogExpireUnreachable` whose object nothing reaches,
///  so such an entry is no name a collection keeps however plainly it names an object.
///  Git answers that question itself,
///  entry by entry,
///  so neither of those settings and no default of Git is typed here,
///  and a value the repository gives one reference by a pattern is Git's to apply.
///  The worktree's own logs are not read here:
///  they are in its own Git directory and die with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function survivingLogNames(context, commonDir, references): string[]; // throws the reason
/// ```
fn surviving_log_names(
    context: &GitContext,
    common_dir: &Path,
    references: &[String],
) -> Result<Vec<String>, String> {
    let logs: Vec<OneLog> = the_logs_of_the_common_directory(common_dir)?;
    let mut asked: Vec<&str> = Vec::new();
    let mut messages_per_reference: Vec<usize> = Vec::new();
    let mut messages: Vec<&str> = Vec::new();
    let mut askable: Vec<bool> = Vec::new();
    let mut read_whole: bool = true;
    for one in logs.iter() {
        // What:     whether Git can be asked about this log.
        // Why:      `reflog expire` is asked by reference name, and a log whose reference is gone is no name to ask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const askableHere = gitNamesThisReference(one.reference, references);
        // ```
        let askable_here: bool = git_names_this_reference(one.reference.as_str(), references);
        askable.push(askable_here);
        if !askable_here {
            continue;
        }
        asked.push(one.reference.as_str());
        let mut entries_of_this_reference: usize = 0;
        for entry in one.entries.iter() {
            messages.push(entry.message.as_str());
            entries_of_this_reference = entries_of_this_reference.saturating_add(1);
        }
        messages_per_reference.push(entries_of_this_reference);
        read_whole = read_whole && !one.holds_a_line_this_program_does_not_read;
    }
    // What:     whether every complete line of every log Git is asked about is one this program read.
    // Why:      Git reads no more entries of a log than its lines,
    //           so an answer about as many entries as this program read over logs it read whole is about these very
    //           entries, one log at a time;
    //           a log holding a line this program skipped could hide the entry an answer belongs to, and no log entry
    //           then counts, so the worktree stays for anything only a log names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!readWhole) return [];
    // ```
    if !read_whole {
        return Ok(Vec::new());
    }
    let answers: Option<Vec<bool>> = if asked.is_empty() {
        Some(Vec::new())
    } else {
        the_entries_git_keeps(
            context,
            common_dir,
            asked.as_slice(),
            messages_per_reference.as_slice(),
            messages.as_slice(),
        )?
    };
    let Some(kept) = answers else {
        // What:     no entry of a log counts, because Git answered about other lines than this program read.
        // Why:      which entry an answer belongs to is then not proven, and counting an entry Git did not read would
        //           delete the only name of an object, so the worktree stays for anything only a log names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Ok(Vec::new());
    };
    // What:     the same logs read again once Git has answered,
    //           which have to be the logs this program read before it asked.
    // Why:      a log a concurrent writer rewrote between the two reads would otherwise pair Git's answer with an entry
    //           it never judged, and that could count a name the collection keeps nothing for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theLogsOfTheCommonDirectory(commonDir) !== logs) return [];
    // ```
    let again: Vec<OneLog> = the_logs_of_the_common_directory(common_dir)?;
    if again != logs {
        return Ok(Vec::new());
    }
    let mut decisions: std::vec::IntoIter<bool> = kept.into_iter();
    let mut names: Vec<String> = Vec::new();
    for (one, askable_here) in logs.iter().zip(askable) {
        for entry in one.entries.iter() {
            // What:     a log Git was not asked about names nothing a collection is proven to keep.
            // Why:      dropping a name Git does keep costs the worktree a removal,
            //           while counting one it does not keep would delete the only name of an object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!askableHere) continue;
            // ```
            if !askable_here {
                continue;
            }
            let Some(git_keeps_it) = decisions.next() else {
                return Err(String::from(
                    "nothing proves which of this repository's reflog entries outlive the worktree",
                ));
            };
            if !git_keeps_it {
                continue;
            }
            for object in [entry.old.as_str(), entry.new.as_str()] {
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
                names.push(object.to_owned());
            }
        }
    }
    return Ok(names);
}

/// What:
///  The common Git directory's reflogs,
///  each with the reference Git knows it by and the entries Git reads in it.
/// Why:
///  Git's own expiry answers about one reference at a time and in a log's own order,
///  and a line says which two objects it named and what message it carries,
///  so the entries are kept beside their reference and in the order Git prints its answer in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLogsOfTheCommonDirectory(commonDir): OneLog[]; // throws the reason
/// ```
fn the_logs_of_the_common_directory(common_dir: &Path) -> Result<Vec<OneLog>, String> {
    let mut logs: Vec<OneLog> = Vec::new();
    let paths = match files_beneath(common_dir.join("logs").as_path()) {
        Ok(paths) => paths,
        Err(error) => {
            return Err(format!(
                "nothing proves which logs outlive the worktree ({error})"
            ));
        }
    };
    for path in paths {
        let Some(name) = path.file_name() else {
            continue;
        };
        // A file Git does not read as a reflog names nothing, and a killed Git leaves its lock behind.
        if !is_a_reflog_file_name(name.as_encoded_bytes()) {
            continue;
        }
        let Some(reference) = the_reference_a_log_belongs_to(common_dir, path.as_path()) else {
            continue;
        };
        let Ok(text) =
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file(
                path.as_path(),
                NAME_RECORD_LIMIT,
            )
        else {
            // A log this cannot read proves nothing, and the caller keeps the worktree: the answer below names none of
            // its objects, which would read as "nothing there".
            return Err(String::from(
                "a log of this repository cannot be read, so nothing proves which objects outlive the worktree",
            ));
        };
        let mut entries: Vec<OneLogEntry> = Vec::new();
        // What:     whether this log holds a complete line this program does not read as an entry.
        // Why:      Git reads no such line as an entry either, or reads it as one this program cannot name,
        //           so the count of entries this program read says nothing about the entries Git read there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let skipped = false;
        // ```
        let mut holds_a_line_this_program_does_not_read: bool = false;
        for line in complete_lines(text.as_slice()) {
            let Some((old, new)) = reflog_line_names(line) else {
                holds_a_line_this_program_does_not_read = true;
                continue;
            };
            entries.push(OneLogEntry {
                old,
                new,
                message: the_message_of_a_reflog_line(line),
            });
        }
        logs.push(OneLog {
            reference,
            entries,
            holds_a_line_this_program_does_not_read,
        });
    }
    return Ok(logs);
}

/// What:
///  The reference whose log the file at `path` is:
///  `HEAD` for `<common>/logs/HEAD`,
///  and `refs/heads/topic` for `<common>/logs/refs/heads/topic`.
/// Why:
///  Git is asked about a reference by its name,
///  and the name is the path below `logs` with the separator Git writes in a reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theReferenceALogBelongsTo(commonDir, '<common>/logs/refs/heads/topic') // 'refs/heads/topic'
/// ```
fn the_reference_a_log_belongs_to(
    common_dir: &Path,
    path: &Path,
) -> Option<String> {
    let Ok(relative) = path.strip_prefix(common_dir.join("logs")) else {
        return None;
    };
    let mut reference: String = String::new();
    for part in relative.components() {
        if !reference.is_empty() {
            reference.push('/');
        }
        reference.push_str(part.as_os_str().to_string_lossy().as_ref());
    }
    if reference.is_empty() {
        return None;
    }
    return Some(reference);
}

/// What:
///  Whether Git names the reference a log belongs to,
///  which is what lets its own expiry be asked about that log.
/// Why:
///  `git reflog expire` is asked by reference name and refuses one it cannot find,
///  while `HEAD` is no reference `for-each-ref` lists and is always there beside the references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitNamesThisReference('HEAD', references) // true
/// ```
fn git_names_this_reference(
    reference: &str,
    references: &[String],
) -> bool {
    if reference == "HEAD" {
        return true;
    }
    for one in references.iter() {
        if one.as_str() == reference {
            return true;
        }
    }
    return false;
}

/// What:
///  One entry of a reflog below the common Git directory:
///  the object its line leaves,
///  the object it moves to,
///  and the message Git reads in it.
/// Why:
///  The two objects are the names an entry holds,
///  and the message is what says which entry one of Git's answers is about,
///  because Git prints each answer beside the message of the entry it judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneLogEntry = { old: string; new: string; message: string };
/// ```
#[derive(PartialEq)]
struct OneLogEntry {
    /// The object the entry's line leaves.
    old: String,
    /// The object the entry's line moves to.
    new: String,
    /// Every byte after the line's first tab,
    /// without the line's newline.
    message: String,
}

/// What:
///  One reflog below the common Git directory:
///  the reference Git knows it by,
///  and the entries Git reads in it.
/// Why:
///  Git's own expiry answers about one reference at a time,
///  so an entry is kept beside the reference it belongs to and its answer is read against it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneLog = { reference: string; entries: OneLogEntry[]; holdsALineThisProgramDoesNotRead: boolean };
/// ```
#[derive(PartialEq)]
struct OneLog {
    /// The name Git knows the reference by:
    /// `HEAD`,
    /// or `refs/heads/topic`.
    reference: String,
    /// The entries of its log,
    /// in the file's own order.
    entries: Vec<OneLogEntry>,
    /// Whether a complete line of it is one this program does not read as an entry.
    holds_a_line_this_program_does_not_read: bool,
}
