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
//!  A later attempt of one worktree skips the lines an earlier attempt wrote for the same unchanged entries,
//!  and writes them again when a person changed what the removal takes:
//!  a worktree a landed sweep hands over remembers the fingerprint of the lines it wrote beside its registration,
//!  and that file goes with the worktree.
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
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::log_generations_kept_to_a_bound::UNPINNED_LOG;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::append_line;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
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
///  The name of the record beside a worktree's registration that holds the fingerprint of the deletion lines last written for it.
/// Why:
///  A later attempt of the same worktree must not repeat the lines of unchanged entries,
///  and it must write them again when a person changed what the removal takes.
///  The registration is removed with the worktree,
///  so the record needs no cleanup and a new worktree at the same path starts without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORDED_DELETIONS_RECORD_NAME = 'monochromatic-git-policy-cli-removal-recorded-deletions';
/// ```
pub(crate) const RECORDED_DELETIONS_RECORD_NAME: &str =
    "monochromatic-git-policy-cli-removal-recorded-deletions";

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
///  The fields of every deletion line this removal would write,
///  without the timestamp,
///  or nothing when Git cannot name the ignored entries.
/// Why:
///  A later attempt compares these fields with what an earlier attempt of the same worktree recorded,
///  so identical entries are not named twice and changed entries are named again.
///  The timestamp is left out because two attempts run at different times and name the same entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const payloadsOfTheEntriesARemovalTakes = (context, admin, target) => {
///   if (!gitAnswers) return undefined;
///   return entries.flatMap((entry) => [`"worktree":${worktree},"takes":${spelled}}`, ...branches.map(samePayload)]);
/// };
/// ```
fn payloads_of_the_entries_a_removal_takes(
    context: &GitContext,
    admin: &Path,
    target: &Path,
) -> Option<Vec<String>> {
    let request: GitRequest = GitRequest {
        cwd: target.to_path_buf(),
        arguments: IGNORED_WORDS.iter().copied().map(OsString::from).collect(),
        without_prefix: true,
        environment: crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::checkout_environment(admin, target),
        ..GitRequest::default()
    };
    // A Git that cannot answer names nothing, and nothing is what the record then says: a removal is never stopped by this.
    let Ok(output): std::io::Result<GitOutput> = run_git(context, &request) else {
        return None;
    };
    if output.code != Some(0) {
        return None;
    }
    let placeholder_at: String = quote("");
    let prefix: String = format!("{{\"at\":{placeholder_at},");
    let worktree: String = quote(target.to_string_lossy().as_ref());
    // What: `Vec::new()` makes an empty growable list, whose siblings are the fixed-size `[T; N]` and the borrowed `&[T]`.
    // Why: The payloads are collected so the fingerprint and the lines are both built from the same reading of the tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const payloads: string[] = [];
    // ```
    let mut payloads: Vec<String> = Vec::new();
    for entry in output
        .stdout
        .split(crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte)
    {
        if entry.is_empty() {
            continue;
        }
        // What: the entry's path as text; a name that is not UTF-8 is shown with the character the kernel shows a person,
        //       because the record is read by one.
        // Why: the same spelling feeds the line and the Git query of a nested repository below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entryText = String.fromCharCode(...entry); // lossy text for the record
        // ```
        let entry_text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(entry);
        let spelled: String = quote(entry_text.as_ref());
        payloads.push(format!(
            "\"worktree\":{worktree},\"takes\":{spelled}}}"
        ));
        let branch_lines: Vec<String> =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_nested_repository::nested_repository_lines(
                context,
                target,
                placeholder_at.as_str(),
                worktree.as_str(),
                entry_text.as_ref(),
            );
        for branch_line in branch_lines {
            // What: `Some(rest)` is the present variant of an `Option`, holding the line's fields without `at` and its
            //       trailing newline.
            // Why: every branch line of the nested repository carries the same opening fields as the entry line, so the
            //      payload is what follows them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rest = branchLine.slice(prefix.length, -1);
            // ```
            let Some(after_prefix): Option<&str> = branch_line.strip_prefix(prefix.as_str()) else {
                continue;
            };
            let Some(rest): Option<&str> = after_prefix.strip_suffix('\n') else {
                continue;
            };
            payloads.push(rest.to_owned());
        }
    }
    return Some(payloads);
}

/// What:
///  The fingerprint of the ordered deletion payloads of one attempt.
/// Why:
///  The fingerprint is what a later attempt compares with its own reading,
///  so unchanged entries are not named twice and a changed entry changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fingerprint = (payloads) => sha256Hex(payloads.map((payload) => payload + '\n').join(''));
/// ```
fn fingerprint_of_recorded_deletions(payloads: &[String]) -> String {
    // What: `Vec::new()` makes an empty growable byte list, whose siblings are `&[u8]` and `[u8; N]`.
    // Why: SHA-256 takes one contiguous byte slice, and each payload needs its own line separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [];
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    for payload in payloads {
        bytes.extend_from_slice(payload.as_bytes());
        bytes.push(b'\n');
    }
    return hexadecimal_of_bytes(sha256(bytes.as_slice()).as_slice());
}

/// What:
///  Whether the fingerprint beside this worktree's registration matches `fingerprint`,
///  and separately whether any such record stands there at all.
/// Why:
///  A missing or unreadable record is no proof the entries were recorded,
///  so the removal writes the lines it took,
///  and a record that does not exist is never created by an ordinary removal
///  so that an older queued record keeps the registration's change time its name was keyed by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = (admin) => readText(join(admin, RECORDED_DELETIONS_RECORD_NAME));
/// const alreadyRecorded = (admin, fingerprint) => standing(admin)?.trimEnd() === fingerprint;
/// ```
fn the_recorded_deletions_already_match(
    admin: &Path,
    fingerprint: &str,
) -> bool {
    let Ok(standing): std::io::Result<String> =
        read_plain_text(admin.join(RECORDED_DELETIONS_RECORD_NAME).as_path())
    else {
        return false;
    };
    return standing.trim_end() == fingerprint;
}

/// What:
///  Whether a deletion fingerprint record already stands beside this worktree's registration.
/// Why:
///  Only a worktree a landed sweep handed over has one,
///  and only that one is updated when a later attempt writes changed entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasFingerprint = (admin) => readText(join(admin, RECORDED_DELETIONS_RECORD_NAME)) !== undefined;
/// ```
fn a_recorded_deletions_record_stands(admin: &Path) -> bool {
    return read_plain_text(admin.join(RECORDED_DELETIONS_RECORD_NAME).as_path()).is_ok();
}

/// What:
///  Record `fingerprint` beside the worktree's registration,
///  replacing an earlier one unless it already matches,
///  and log a write that fails.
/// Why:
///  A failed write costs only the duplicate skip of a later attempt and never the removal,
///  as the deletion record itself never blocks a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!alreadyRecorded(admin, fingerprint)) replacePrivateFile(join(admin, RECORDED_DELETIONS_RECORD_NAME), fingerprint + '\n');
/// ```
pub(crate) fn remember_the_recorded_deletions(
    admin: &Path,
    fingerprint: &str,
) {
    if the_recorded_deletions_already_match(admin, fingerprint) {
        return;
    }
    let path: PathBuf = admin.join(RECORDED_DELETIONS_RECORD_NAME);
    let text: String = format!("{fingerprint}\n");
    if let Err(error) = replace_private_file_unsynced(path.as_path(), text.as_bytes()) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            TAG,
            format!(
                "the deletion record written for {} cannot be remembered in {}: {error}",
                admin.display(),
                path.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  Remember the written fingerprint when a landed hand-over may ask the service to remove the same worktree later.
/// Why:
///  The service later writes the deletion record for the worktree the landed sweep handed over,
///  and only that continuation has the last look set and a written fingerprint to remember.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (forLandedHandOver && fingerprint !== undefined) remember(admin, fingerprint);
/// ```
pub(crate) fn remember_the_recorded_deletions_when_handed_over(
    for_a_landed_hand_over: bool,
    admin: &Path,
    fingerprint: Option<&str>,
) {
    if !for_a_landed_hand_over {
        return;
    }
    let Some(recorded): Option<&str> = fingerprint else {
        return;
    };
    remember_the_recorded_deletions(admin, recorded);
}

/// What:
///  Write one line for each ignored entry this removal is about to take from `target`,
///  one line for each branch held by a nested repository among those entries,
///  and nothing when there is none or when the same entries were already recorded for this worktree.
/// Why:
///   A person whose ignored directory went with a worktree needs to know what went,
///  and the entries are named before the deletion so that a kill cannot take the record with them.
///  A nested repository's branches are named right after the entry they belong to,
///  because their objects are what dies with the repository and no later command can name them.
///  `admin` is the worktree's own Git directory,
///  which Git is told about so that the answer comes from this worktree's own rules
///  and never from wherever this command happens to run.
///  A later attempt whose entries did not change skips lines an earlier attempt of this worktree already wrote,
///  and one whose entries changed writes them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordTheEntriesARemovalTakes(context, commonDir, admin, target) // appends a line per entry and per branch, never throws, returns the fingerprint recorded
/// ```
pub(crate) fn record_the_entries_a_removal_takes(
    context: &GitContext,
    common_dir: &Path,
    admin: &Path,
    target: &Path,
) -> Option<String> {
    let payloads: Vec<String> = payloads_of_the_entries_a_removal_takes(context, admin, target)?;
    let fingerprint: String = fingerprint_of_recorded_deletions(payloads.as_slice());
    if the_recorded_deletions_already_match(admin, fingerprint.as_str()) {
        return Some(fingerprint);
    }
    let log: PathBuf = common_dir.join(DELETIONS_LOG);
    let at: String = quote(&now_iso());
    for payload in payloads.iter() {
        let line: String = format!("{{\"at\":{at},{payload}}}\n");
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
            return None;
        }
    }
    if a_recorded_deletions_record_stands(admin) {
        remember_the_recorded_deletions(admin, fingerprint.as_str());
    }
    return Some(fingerprint);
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
    let _fingerprint: Option<String> =
        record_the_entries_a_removal_takes(context, common_dir, registration.admin.as_path(), target);
}
