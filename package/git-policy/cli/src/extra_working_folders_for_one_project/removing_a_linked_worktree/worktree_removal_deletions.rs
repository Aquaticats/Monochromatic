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
//!  A retry of one service work item skips the lines that work already wrote for the same unchanged entries,
//!  and writes them again when a person changed what the removal takes:
//!  the fingerprint is kept beside the repository's work queue under that item's own id and creation time,
//!  so an ordinary typed removal or a new hand-over logs its own intent even when the names are the same.
//!  A record that cannot be written costs the record and never the removal:
//!  a removal that stopped because its log could not be appended would be a worse state than the
//!  silence this log ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordTheEntriesARemovalTakes(context, commonDir, admin, target);
//! // {"at":"2026-12-02T…","worktree":"/x/wt","takes":"node_modules/"}
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::log_generations_kept_to_a_bound::UNPINNED_LOG;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::append_line;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions_for_service_work::{
    recorded_deletions_for_work_item,
    remember_recorded_deletions_for_work_item,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use sha2::Digest as _;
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
///  Git's answer naming the ignored entries below one worktree,
///  or nothing when Git cannot answer.
/// Why:
///  One query feeds every line and every fingerprint of this removal,
///  and a Git that cannot answer names nothing and never stops a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignoredOutput = (context, admin, target) => runGit(context, { cwd: target, args: IGNORED_WORDS, env: checkoutEnvironment(admin, target) });
/// ```
fn ignored_output(
    context: &GitContext,
    admin: &Path,
    target: &Path,
) -> Option<GitOutput> {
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
    let Ok(output): std::io::Result<GitOutput> = run_git(context, &request) else {
        return None;
    };
    return (output.code == Some(0)).then_some(output);
}

/// What:
///  The fields of one entry line after `at`,
///  closing the JSON object with its own brace.
/// Why:
///  The line is spelled once,
///  so what is appended and what is fingerprinted cannot disagree,
///  and the closing brace belongs to the payload rather than to the template around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryPayload = (worktree, entry) => `"worktree":${worktree},"takes":${JSON.stringify(entry)}}`;
/// ```
fn entry_payload(
    worktree: &str,
    entry: &str,
) -> String {
    let spelled: String = quote(entry);
    return format!("\"worktree\":{worktree},\"takes\":{spelled}}}");
}

/// What:
///  The full line written for one payload,
///  with its timestamp and one closing brace.
/// Why:
///  The payload already closes the object,
///  and the template adds no second brace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineWithPayload = (at, payload) => `{"at":${at},${payload}\n`;
/// ```
fn line_with_payload(
    at: &str,
    payload: &str,
) -> String {
    return format!("{{\"at\":{at},{payload}\n");
}

/// What:
///  Add one payload to the fingerprint,
///  with the separator that keeps two payloads distinct.
/// Why:
///  The fingerprint is compared only between streams of complete lines,
///  and a trailing newline makes `a` followed by `b` differ from `ab`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// digest.update(payload + '\n');
/// ```
fn add_payload_to_digest(
    digest: &mut sha2::Sha256,
    payload: &str,
) {
    digest.update(payload.as_bytes());
    digest.update(b"\n");
}

/// What:
///  The payload of a nested repository's line,
///  without its timestamp prefix and newline.
/// Why:
///  The fingerprint leaves out the timestamp because two attempts name the same entries at different times,
///  while the nested line still closes its own object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const branchPayload = (line, atPrefix) => line.startsWith(atPrefix) && line.endsWith('\n') ? line.slice(atPrefix.length, -1) : undefined;
/// ```
fn branch_payload<'a>(
    branch_line: &'a str,
    at_prefix: &str,
) -> Option<&'a str> {
    let after_prefix: &'a str = branch_line.strip_prefix(at_prefix)?;
    return after_prefix.strip_suffix('\n');
}

/// What:
///  Where one visited deletion line goes.
/// Why:
///  The streaming writer and the service comparison share one reading of Git's answer,
///  and each line is given to a named sink rather than a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface LineSink { take(payload: string, line: string): boolean; }
/// ```
trait LineSink {
    fn take(
        &mut self,
        payload: &str,
        line: &str,
    ) -> bool;
}

/// What:
///  A sink that appends each line to the log and hashes its payload when asked.
/// Why:
///  Ordinary typed recording streams its lines without building a list,
///  while a caller that keeps evidence receives the fingerprint of the exact lines written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StreamingSink { take(payload, line) { if (keep) digest.update(payload); appendLine(log, line); return true; } }
/// ```
struct StreamingSink<'a> {
    log: &'a Path,
    target: &'a Path,
    keep_fingerprint: bool,
    digest: Option<sha2::Sha256>,
}

impl LineSink for StreamingSink<'_> {
    fn take(
        &mut self,
        payload: &str,
        line: &str,
    ) -> bool {
        if self.keep_fingerprint {
            add_payload_to_digest(self.digest.get_or_insert_with(sha2::Sha256::new), payload);
        }
        if let Err(error) = append_line(self.log, line.as_bytes(), &UNPINNED_LOG) {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                TAG,
                format!(
                    "what the removal of {} takes is not recorded in {}: {error}",
                    self.target.display(),
                    self.log.display()
                )
                .as_str(),
            );
            return false;
        }
        return true;
    }
}

/// What:
///  A sink that builds every line of one removal and its payload fingerprint before appending any.
/// Why:
///  A service retry with evidence compares the complete reading before writing,
///  so unchanged entries write no line while changed entries write the whole new reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CollectingSink { take(payload, line) { this.digest.update(payload); this.lines.push(line); return true; } }
/// ```
struct CollectingSink {
    digest: sha2::Sha256,
    lines: Vec<String>,
}

impl LineSink for CollectingSink {
    fn take(
        &mut self,
        payload: &str,
        line: &str,
    ) -> bool {
        add_payload_to_digest(&mut self.digest, payload);
        self.lines.push(line.to_owned());
        return true;
    }
}

/// What:
///  Walk every entry and nested branch line of one removal,
///  giving each payload and full line to `sink` and stopping when it refuses.
/// Why:
///  The streaming writer and the service comparison share one reading of Git's answer,
///  so the lines and fingerprint can never be built from different entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// visitEntries(context, admin, target, at, worktree, sink);
/// ```
fn visit_the_entries_a_removal_takes(
    context: &GitContext,
    admin: &Path,
    target: &Path,
    at: &str,
    worktree: &str,
    sink: &mut dyn LineSink,
) -> bool {
    let Some(output): Option<GitOutput> = ignored_output(context, admin, target) else {
        return false;
    };
    let at_prefix: String = format!("{{\"at\":{at},");
    let mut visited: bool = false;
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
        let entry_fields: String = entry_payload(worktree, entry_text.as_ref());
        let line: String = line_with_payload(at, entry_fields.as_str());
        if !sink.take(entry_fields.as_str(), line.as_str()) {
            return false;
        }
        visited = true;
        let branch_lines: Vec<String> =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_nested_repository::nested_repository_lines(
                context,
                target,
                at,
                worktree,
                entry_text.as_ref(),
            );
        for branch_line in branch_lines {
            let Some(branch_fields): Option<&str> = branch_payload(branch_line.as_str(), at_prefix.as_str()) else {
                return false;
            };
            if !sink.take(branch_fields, branch_line.as_str()) {
                return false;
            }
            visited = true;
        }
    }
    return visited;
}

/// What:
///  The hexadecimal form of a finished payload hasher.
/// Why:
///  `Option::map` takes this named function so no closure is built for one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digestHex = (digest) => Buffer.from(digest.digest()).toString('hex');
/// ```
fn hexadecimal_of_the_digest(digest: sha2::Sha256) -> String {
    return hexadecimal_of_bytes(digest.finalize().as_slice());
}

/// What:
///  Stream the lines of one removal into the log,
///  hashing each payload when asked.
/// Why:
///  Ordinary typed recording keeps the streaming writer and builds no list,
///  while a caller that keeps evidence receives the fingerprint of the exact lines written.
///  A write that fails returns nothing and stops before claiming the record covers later lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const streamEntries = (context, commonDir, admin, target, keepFingerprint) => { ...; return fingerprintOrUndefined; };
/// ```
fn stream_the_entries_a_removal_takes(
    context: &GitContext,
    common_dir: &Path,
    admin: &Path,
    target: &Path,
    keep_fingerprint: bool,
) -> Option<String> {
    let log: PathBuf = common_dir.join(DELETIONS_LOG);
    let at: String = quote(&now_iso());
    let worktree: String = quote(target.to_string_lossy().as_ref());
    let mut sink: StreamingSink<'_> = StreamingSink { log: log.as_path(), target, keep_fingerprint, digest: None };
    if !visit_the_entries_a_removal_takes(
        context,
        admin,
        target,
        at.as_str(),
        worktree.as_str(),
        &mut sink,
    ) {
        return None;
    }
    return sink.digest.map(hexadecimal_of_the_digest);
}

/// What:
///  Build every line of one removal and its payload fingerprint before appending any.
/// Why:
///  A service retry with evidence compares the complete reading before writing,
///  so unchanged entries write no line while changed entries write the whole new reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesAndFingerprint = (context, admin, target) => ({ lines, fingerprint });
/// ```
fn lines_and_fingerprint(
    context: &GitContext,
    admin: &Path,
    target: &Path,
) -> Option<(Vec<String>, String)> {
    let at: String = quote(&now_iso());
    let worktree: String = quote(target.to_string_lossy().as_ref());
    let mut sink: CollectingSink = CollectingSink { digest: sha2::Sha256::new(), lines: Vec::new() };
    if !visit_the_entries_a_removal_takes(
        context,
        admin,
        target,
        at.as_str(),
        worktree.as_str(),
        &mut sink,
    ) {
        return None;
    }
    let fingerprint: String = hexadecimal_of_bytes(sink.digest.finalize().as_slice());
    return Some((sink.lines, fingerprint));
}

/// What:
///  Write one line for each ignored entry this removal is about to take from `target`,
///  one line for each branch held by a nested repository among those entries,
///  and nothing when there is none.
/// Why:
///   A person whose ignored directory went with a worktree needs to know what went,
///   and the entries are named before the deletion so that a kill cannot take the record with them.
///   A nested repository's branches are named right after the entry they belong to,
///   because their objects are what dies with the repository and no later command can name them.
///   `admin` is the worktree's own Git directory,
///   which Git is told about so that the answer comes from this worktree's own rules
///   and never from wherever this command happens to run.
///   Ordinary typed removals stream their lines without fingerprinting or touching service evidence.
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
    let _fingerprint: Option<String> =
        stream_the_entries_a_removal_takes(context, common_dir, admin, target, false);
}

/// What:
///  Record the entries a fast removal is about to take,
///  returning the fingerprint of the lines it wrote when the caller asks for it.
/// Why:
///  A landed sweep that falls back to the service keeps that fingerprint for the service work item it hands over,
///  while an ordinary removal keeps the streaming writer and needs no fingerprint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fingerprint = recordTheEntriesARemovalTakesAskingForFingerprint(context, commonDir, admin, target, keep);
/// ```
pub(crate) fn record_the_entries_a_removal_takes_asking_for_a_fingerprint(
    context: &GitContext,
    common_dir: &Path,
    admin: &Path,
    target: &Path,
    keep_fingerprint: bool,
) -> Option<String> {
    if keep_fingerprint {
        return stream_the_entries_a_removal_takes(context, common_dir, admin, target, true);
    }
    let _fingerprint: Option<String> =
        stream_the_entries_a_removal_takes(context, common_dir, admin, target, false);
    return None;
}

/// What:
///  Record the entries one service work item is about to take,
///  skipping the lines that same item already wrote for unchanged entries.
/// Why:
///  A retry of one service work item does not name the same unchanged entries twice,
///  and a person who changed what the removal takes still gets the new reading named.
///  Ordinary typed recording never reads this evidence and always logs its own intent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordForServiceWork(context, commonDir, admin, target, item)
/// ```
pub(crate) fn record_the_entries_a_removal_takes_for_service_work(
    context: &GitContext,
    common_dir: &Path,
    admin: &Path,
    target: &Path,
    item: &WorkItem,
) {
    let Some(remembered): Option<String> = recorded_deletions_for_work_item(common_dir, item) else {
        if let Some(fingerprint) =
            stream_the_entries_a_removal_takes(context, common_dir, admin, target, true)
        {
            remember_recorded_deletions_for_work_item(common_dir, item, fingerprint.as_str());
        }
        return;
    };
    let Some((lines, fingerprint)): Option<(Vec<String>, String)> =
        lines_and_fingerprint(context, admin, target)
    else {
        return;
    };
    if fingerprint == remembered {
        return;
    }
    let log: PathBuf = common_dir.join(DELETIONS_LOG);
    for line in lines {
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
    }
    remember_recorded_deletions_for_work_item(common_dir, item, fingerprint.as_str());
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
