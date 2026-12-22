//! What:
//!  The entries a removal is about to take from a worktree,
//!  as Git's own ignore rules name them,
//!  written into the repository's log before anything is deleted.
//! Why:
//!  The owner's answer of 2026-11-12T13:04:14 is that everything a person put into the worktree goes
//!  with it and is logged:
//!  ignored files and whole ignored directories among them
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`).
//!  A removal deletes those entries and no command afterwards can say what stood there,
//!  so the record is written first and names each one.
//!  The list comes from Git and never from a second reading of the ignore rules:
//!  `git ls-files --others --ignored --exclude-standard --directory` is the query `git clean -fdX` deletes by,
//!  so what the record names is what a removal takes,
//!  from a `.gitignore` at any depth,
//!  `.git/info/exclude` and `core.excludesFile` alike.
//!  One entry is one line,
//!  and `--directory` makes a whole ignored directory one entry:
//!  a `node_modules` or a `target` holds tens of thousands of files,
//!  a line for each would bury the one file a person wrote beside it,
//!  and the directory's own name is what tells them that its whole content went.
//!  A directory that holds a repository of its own takes one more line per branch it holds:
//!  the branch and the object it names.
//!  Those objects die with the repository,
//!  and no command can find them again afterwards,
//!  so they are named before anything is deleted
//!  (`worktree_removal_nested_repository.rs`).
//!  The line is written before the deletion,
//!  so a command killed between the two leaves a record naming entries that may still stand there,
//!  which a person settles by looking at the worktree;
//!  a record written afterwards would be lost with the files it names.
//!  A removal this wrapper hands to Git records the same entries before Git starts,
//!  because the owner's answer names every deletion and the record is evidence of intent,
//!  not a promise that Git finished or accepted the removal.
//!  A record that cannot be written costs the record and never the removal:
//!  a removal that stopped because its log could not be appended would be a worse state than the
//!  silence this log ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordTheEntriesARemovalTakes(context, commonDir, admin, target);
//! // {"at":"2026-12-02T…","worktree":"/x/wt","takes":"node_modules/"}
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::log_generations_kept_to_a_bound::UNPINNED_LOG;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::append_line;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Module tag for diagnostics.
const TAG: &str = "worktreeRemovalDeletions";

/// What:
///  The name of the log a removal's entries are written to,
///  in the repository's common Git directory beside the audit log.
/// Why:
///   The log belongs to the repository rather than to one worktree,
///  because a removal of any of its worktrees writes it,
///  and it rotates with every other log of the wrapper's
///  (`log_lines_appended_without_a_lock.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DELETIONS_LOG = 'monochromatic-git-policy-cli-worktree-deletions.jsonl';
/// ```
pub(crate) const DELETIONS_LOG: &str = "monochromatic-git-policy-cli-worktree-deletions.jsonl";

/// What:
///  The words that name every entry Git's own ignore rules hide,
///  each whole ignored directory as one name.
/// Why:
///  These are the words `git clean` deletes by,
///  so the record names what a removal takes and not a second reading of the same rules;
///  `--directory` is what makes a directory one entry,
///  and `--no-empty-directory` keeps a directory that would hold nothing out of the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IGNORED_WORDS = ['ls-files','--others','--ignored','--exclude-standard','--directory','--no-empty-directory','-z'];
/// ```
const IGNORED_WORDS: &[&str] = &[
    "ls-files",
    "--others",
    "--ignored",
    "--exclude-standard",
    "--directory",
    "--no-empty-directory",
    "-z",
];

/// What:
///  Write one line for each ignored entry this removal is about to take from `target`,
///  one line for each branch held by a nested repository among those entries,
///  and nothing when there is none.
/// Why:
///   A person whose ignored directory went with a worktree needs to know what went,
///  and the entries are named before the deletion so that a kill cannot take the record with them.
///  A nested repository's branches are named right after the entry they belong to,
///  because their objects are what dies with the repository and no later command can name them.
///  `admin` is the worktree's own Git directory,
///  which Git is told about so that the answer comes from this worktree's own rules
///  and never from wherever this command happens to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordTheEntriesARemovalTakes(context, commonDir, admin, target) // appends a line per entry and per branch, never throws
/// ```
pub(crate) fn record_the_entries_a_removal_takes(
    context: &GitContext,
    common_dir: &Path,
    admin: &Path,
    target: &Path,
) {
    // The linked directory and its own index are authoritative. Only settings travel with this query.
    let mut arguments = crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::configuration_for_another_worktree(&context.global_prefix);
    arguments.extend(IGNORED_WORDS.iter().copied().map(OsString::from));
    let request: GitRequest = GitRequest {
        cwd: target.to_path_buf(),
        arguments,
        without_prefix: true,
        environment: crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::checkout_environment(admin, target),
        ..GitRequest::default()
    };
    // A Git that cannot answer names nothing, and nothing is what the record then says: a removal is never stopped by this.
    let Ok(output): std::io::Result<GitOutput> = run_git(context, &request) else {
        return;
    };
    if output.code != Some(0) {
        return;
    }
    let log: PathBuf = common_dir.join(DELETIONS_LOG);
    let at: String = quote(&now_iso());
    let worktree: String = quote(target.to_string_lossy().as_ref());
    for entry in output
        .stdout
        .split(crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte)
    {
        if entry.is_empty() {
            continue;
        }
        // What the line says: when the removal ran, which worktree it is taking entries from, and the entry.
        // A name that is not UTF-8 is shown with the character the kernel shows a person, because the record is read by
        // one.
        let spelled: String = quote(String::from_utf8_lossy(entry).as_ref());
        let line: String = format!("{{\"at\":{at},\"worktree\":{worktree},\"takes\":{spelled}}}\n");
        if let Err(error) = append_line(log.as_path(), line.as_bytes(), &UNPINNED_LOG) {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                TAG,
                format!(
                    "what the removal of {} takes is not recorded in {}: {error}",
                    target.display(),
                    log.display()
                )
                .as_str(),
            );
            return;
        }
        // What:     the entry's own line is written first, and the branches of a repository inside it follow
        //           it, one line each, still before anything is deleted.
        // Why:      a removal killed between the two lines leaves a record that names the directory, which is
        //           the entry a person would find first, and the branches it could not name are then the
        //           only loss rather than the whole entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const branchLine of nestedRepositoryLines({ context, target, at, worktree, entry: spelled })) append(log, branchLine);
        // ```
        let branch_lines: Vec<String> =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_nested_repository::nested_repository_lines(
                context,
                target,
                at.as_str(),
                worktree.as_str(),
                String::from_utf8_lossy(entry).as_ref(),
            );
        for branch_line in branch_lines {
            if let Err(error) = append_line(log.as_path(), branch_line.as_bytes(), &UNPINNED_LOG) {
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                    TAG,
                    format!(
                        "the branches a nested repository of {} holds are not recorded in {}: {error}",
                        target.display(),
                        log.display()
                    )
                    .as_str(),
                );
                return;
            }
        }
    }
}

/// What:
///  Write the deletion record for a worktree whose removal this wrapper hands to Git.
/// Why:
///  A delegated removal deletes the entries Git ignores just as the wrapper's own destroy does,
///  so it writes the same record immediately before Git starts.
///  The administrative directory is resolved from the registration Git will remove,
///  and a path no registration names is left to Git's own refusal without a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordTheEntriesARemovalGitPerformsTakes(context, commonDir, target); // resolve admin, append, never throws
/// ```
pub(crate) fn record_the_entries_a_removal_git_performs_takes(
    context: &GitContext,
    common_dir: &Path,
    target: &Path,
) {
    let Ok(registration) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree(
        common_dir,
        target,
    ) else {
        return;
    };
    record_the_entries_a_removal_takes(context, common_dir, registration.admin.as_path(), target);
}
