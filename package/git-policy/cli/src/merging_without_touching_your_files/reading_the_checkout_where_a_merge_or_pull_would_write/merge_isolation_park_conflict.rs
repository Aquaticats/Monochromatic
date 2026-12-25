//! What:
//!  A merge whose content conflicts in the main checkout:
//!  its conflicted merge commit kept on a side ref,
//!  the record that keeps the conflicts and the typed branch,
//!  and the line the person reads,
//!  ending with status 1 while the branch,
//!  the index and every file stay as they were.
//! Why:
//!  The owner chose on 2026-12-16 to park such a merge and land it later
//!  (`doc/decision/cli-git-a-merge-in-conflict-is-parked-and-built-files-are-built-again.md`,
//!  "A real conflict in the main checkout"):
//!  the merge is worked out apart from the checkout,
//!  nothing of it is written there,
//!  and the next git command lands it once the typed branch merges cleanly.
//!  The way a merge held behind another merge is kept on a side ref and landed later is reused:
//!  the same side reference,
//!  the same intent record,
//!  and the same recovery that makes the saved merge again on the branch as it then stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stderr = parkAConflict({ session, shape, commonDir, root, head, target, reference, description, tree, paths });
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The clock the record's owner is named with.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// A transaction identifier of the record.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// Reading one small record from disk.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The text of a path in a line a person reads.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
/// The owner of the intent record.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::current_transaction_owner;
/// The reason a kept reference records when it keeps a parked merge.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_references_kept_for_unlanded_commits::kept_reference_record::{
    KEPT_IT_CONFLICTS,
    record_a_kept_reference,
    remove_record,
};
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The merge's default message and its cleanup.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_message::{
    clean_message,
    default_merge_message,
    describe_merge_source,
};
/// The ref the person typed,
/// which a later command resolves again.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_save_records_the_ref_that_was_typed::the_ref_the_person_typed;
/// Writing one create-only kept reference.
use crate::waiting_your_turn_to_change_git_files::keeping_one_commit_on_the_wrappers_own_side_reference::the_side_references_a_commit_is_kept_on::keep_on_a_side_ref;
/// The refusal finding for a merge that cannot be parked.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_report::{
    WhyNotStopped,
    conflict_finding,
};
/// The intent record and the files that hold it.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    list_merge_intents,
    parse_merge_intent,
    remove_merge_intent,
    write_merge_intent,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal_conflict::remember_conflict_check;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;
/// The values an isolated merge passes between its steps.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    refused,
};
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::MergeShape;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// The rule that warns about a closing word before an issue reference in a merge message.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::rule_commit_message_closing_keyword::closing_keyword_warning_sentences;
/// The clock a side ref's number starts from.
use std::time::SystemTime;

/// What:
///  The short name a line gives a ref,
///  as `main` for `refs/heads/main`.
/// Why:
///  A person typed the branch without the full reference,
///  and a line that names it must say what they typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const short = (reference: string) => reference.replace(/^refs\/(heads|tags)\//, '');
/// ```
fn short_name(reference: &str) -> String {
    for prefix in ["refs/heads/", "refs/tags/", "refs/remotes/"] {
        if let Some(rest) = reference.strip_prefix(prefix) {
            return String::from(rest);
        }
    }
    return String::from(reference);
}

/// What:
///  The worktree that already has the typed branch checked out,
///  or nothing when no worktree has it.
/// Why:
///  Resolving a conflict needs a worktree of the typed branch,
///  and naming the one that exists saves making another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktreeOf = (session, typedRef) => { const lines = git(['worktree', 'list', '--porcelain']).split('\n'); ... };
/// ```
fn worktree_of_branch(
    session: &Session,
    typed_ref: &str,
) -> Option<String> {
    let listed: GitOutput = session.run(&["worktree", "list", "--porcelain"]).ok()?;
    if !listed.succeeded() {
        return None;
    }
    let text: String = String::from_utf8_lossy(listed.stdout.as_slice()).into_owned();
    let wanted: String = format!("branch {typed_ref}");
    let mut current: Option<String> = None;
    for line in text.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            current = Some(String::from(path));
        } else if line == wanted {
            return current;
        } else if line.is_empty() {
            current = None;
        }
    }
    return None;
}

/// What:
///  The command that makes a worktree of the typed branch.
/// Why:
///  A typed branch with no worktree needs one before its conflict can be resolved,
///  and the line gives the command a person runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeWorktree = (typedRef) => `git worktree add ../${short} ${short}`;
/// ```
fn command_that_makes_a_worktree(typed_ref: &str) -> String {
    let short: String = short_name(typed_ref);
    let directory: String = format!("../{}", short.replace('/', "-"));
    let quoted_directory: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(directory.as_bytes());
    let quoted_ref: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(typed_ref.as_bytes());
    if typed_ref.starts_with("refs/heads/") {
        let quoted_short: String =
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(short.as_bytes());
        return format!("git worktree add {quoted_directory} {quoted_short}");
    }
    return format!("git worktree add --detach {quoted_directory} {quoted_ref}");
}

/// What:
///  The line a parked merge prints:
///  the files in conflict,
///  where the merge is kept,
///  and how to resolve it and have it land.
/// Why:
///  The command changed nothing in the checkout and ended with status 1,
///  so the line must say why,
///  where the merge is,
///  and what makes it land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parkLine = ({ reference, target, paths, sideRef, typed, typedRef, session }) => `...`;
/// ```
fn park_line(
    session: &Session,
    reference: &str,
    target: &str,
    paths: &[String],
    side_ref: &str,
    typed: &str,
    typed_ref: &str,
) -> String {
    let where_to_resolve: String = match worktree_of_branch(session, typed_ref) {
        Some(path) => format!("the worktree of {typed} at {path}"),
        None => {
            let command: String = command_that_makes_a_worktree(typed_ref);
            format!("a worktree of {typed}: run `{command}`")
        }
    };
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: merging it into {target} conflicts in {paths}, so this merge is parked on {side_ref} and this command exits 1. {target} has not moved and nothing of this merge is in the checkout. Resolve it in {where_to_resolve}: merge {target} into {typed} there, resolve the conflict, and commit. Once {typed} merges cleanly into {target}, the next git command in this worktree lands it by itself.\n",
        paths = paths.join(", ")
    );
}

/// What:
///  How many kept reference names one parked merge tries before refusing.
/// Why:
///   A name another command kept is never replaced,
///   and a host that took every name is a refusal rather than a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_REF_ATTEMPTS = 8;
/// ```
const SIDE_REF_ATTEMPTS: u128 = 8;

/// What:
///  Keep the parked merge commit on a new name in the kept reference family.
/// Why:
///   Whatever keeps a commit the wrapper parked must survive collection,
///   and no name another command wrote may be replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepParkedOnASideRef(session, oid): string | undefined { for (step of 0..8) { const name = `refs/cli-git/kept/${now + step}`; if (writeOnlyIfFree(name, oid) === undefined) return name; } }
/// ```
fn keep_parked_merge_on_a_side_ref(
    session: &Session,
    merge_oid: &str,
) -> Option<String> {
    // The current time in milliseconds gives each attempt a name of its own.
    let first: u128 = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_millis();
    for step in 0..SIDE_REF_ATTEMPTS {
        let name: String = format!("refs/cli-git/kept/{}", first + step);
        // `keep_on_a_side_ref` answers nothing when the create-only write names the commit, and Git's words when it does not.
        if keep_on_a_side_ref(&session.context, Path::new("."), name.as_str(), merge_oid).is_none()
        {
            return Some(name);
        }
    }
    return None;
}

/// What:
///  Park a conflicted merge on a side ref and leave the main checkout untouched.
/// Why:
///  Nothing of the merge may enter the branch,
///  the index or a file,
///  and its commit and record let the next command land it once the typed branch merges cleanly.
///  A record already parked for the same branch and target is replaced,
///  so one branch has one parked merge and the newer one stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parkAConflict({ session, shape, commonDir, root, ends, description, tree, conflictPaths }): string;
/// ```
pub(crate) fn park_a_conflict(
    session: &Session,
    shape: &MergeShape,
    common_dir: &Path,
    root: &Path,
    ends: (&str, &str, &str),
    description: Option<&str>,
    tree: &str,
    conflict_paths: &[Vec<u8>],
) -> Result<String, Bail> {
    let (head, target, reference): (&str, &str, &str) = ends;
    let mut paths: Vec<String> = Vec::with_capacity(conflict_paths.len());
    for path in conflict_paths {
        paths.push(path_message_text(path.as_slice()));
    }
    let Some(typed_ref) = the_ref_the_person_typed(session, reference) else {
        let why: WhyNotStopped = WhyNotStopped::Other(String::from(
            "the main checkout keeps a conflicting merge aside, which needs a branch or commit that can be named again",
        ));
        return Err(refused(
            2,
            conflict_finding(reference, paths.as_slice(), &why),
        ));
    };
    let typed: String = short_name(typed_ref.as_str());
    let target_ref: Option<String> = match session.text(&["symbolic-ref", "--quiet", "HEAD"]) {
        Ok(found) if !found.is_empty() => Some(found),
        _ => None,
    };
    let target_word: String = match target_ref.as_deref() {
        Some(found) => short_name(found),
        None => String::from("HEAD"),
    };
    let described: Option<String> = match description {
        Some(line) => Some(String::from(line)),
        None => {
            let full_name: String = session
                .text(&["rev-parse", "--symbolic-full-name", reference])
                .map_err(Bail::from)?;
            describe_merge_source(reference, full_name.as_str(), target)
        }
    };
    let written: Vec<u8> = match (&shape.message, described.as_deref()) {
        (Some(given), _) => given.clone(),
        (None, Some(line)) => default_merge_message(&session.context, line, shape.log)?,
        (None, None) => return Err(Bail::Forward(None)),
    };
    let message: Vec<u8> = clean_message(&session.context, written.as_slice())?;
    // What: The closing-word warnings of the parked merge's message, printed once its commit is created.
    // Why:  It is the message the later recoveries carry, and a closing word before an issue reference will close
    //       that issue when the merge reaches the default branch, while the merge is parked and the command exits 1 as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const warnings = closingKeywordWarningSentences(message);
    // ```
    let warnings: Vec<String> = closing_keyword_warning_sentences(message.as_slice());
    let created: GitOutput = session
        .run_with_input(&["commit-tree", tree, "-p", head, "-p", target], message)
        .map_err(Bail::from)?;
    if !created.succeeded() {
        return Err(refused(
            2,
            format!(
                "monochromatic-git-policy-cli: git merge {reference}: the parked merge commit could not be created, and nothing was changed: {}\n",
                created.error_text()
            ),
        ));
    }
    let merge_oid: String = String::from_utf8_lossy(created.stdout.as_slice())
        .trim()
        .to_owned();
    if merge_oid.is_empty() {
        return Err(refused(
            2,
            format!(
                "monochromatic-git-policy-cli: git merge {reference}: the parked merge commit printed no object name, and nothing was changed.\n"
            ),
        ));
    }
    let Some(side_ref) = keep_parked_merge_on_a_side_ref(session, merge_oid.as_str()) else {
        return Err(refused(
            2,
            format!(
                "monochromatic-git-policy-cli: git merge {reference}: no side reference could keep the parked merge, and nothing was changed.\n"
            ),
        ));
    };
    let transaction_id: String = match random_uuid() {
        Ok(id) => id,
        Err(error) => return Err(Bail::from(error.0)),
    };
    let owner = match current_transaction_owner(transaction_id.as_str(), now_iso().as_str()) {
        Ok(found) => found,
        Err(error) => return Err(Bail::from(error.to_string())),
    };
    let record: MergeIntent = MergeIntent {
        owner,
        repository_root: root.to_path_buf(),
        target_ref,
        old_oid: String::from(head),
        new_oid: merge_oid.clone(),
        side_ref: Some(side_ref.clone()),
        carried: None,
        typed_ref: Some(typed_ref.clone()),
        saved_behind_index_lock: false,
        conflict_paths: Some(conflict_paths.to_vec()),
    };
    let old_records = match list_merge_intents(common_dir) {
        Ok(found) => found,
        Err(error) => return Err(Bail::from(error.0)),
    };
    for old_record in old_records {
        let bytes: Vec<u8> = match read_plain_file(old_record.as_path(), SMALL_FILE_LIMIT) {
            Ok(found) => found,
            Err(_missing) => continue,
        };
        let Some(old) = parse_merge_intent(bytes.as_slice()) else {
            continue;
        };
        let same_branch: bool = old.conflict_paths.is_some()
            && old.target_ref == record.target_ref
            && old.typed_ref == record.typed_ref;
        if !same_branch {
            continue;
        }
        if let Some(old_side) = old.side_ref.as_deref() {
            let _dropped = session.run(&["update-ref", "--no-deref", "-d", old_side]);
            remove_record(common_dir, old_side);
        }
        let _removed = remove_merge_intent(old_record.as_path());
    }
    let record_path = match write_merge_intent(common_dir, &record) {
        Ok(found) => found,
        Err(error) => {
            debug(
                "parkAConflict",
                format!("the parked merge could not be recorded: {error}").as_str(),
            );
            let _dropped = session.run(&["update-ref", "--no-deref", "-d", side_ref.as_str()]);
            remove_record(common_dir, side_ref.as_str());
            return Err(refused(
                2,
                format!(
                    "monochromatic-git-policy-cli: git merge {reference}: the parked merge is kept on {side_ref}, and the record that would land it later could not be written ({error}); the branch, the index and every file were not changed.\n"
                ),
            ));
        }
    };
    // The typed branch and the target as they stand now are the pair the conflict was found on:
    //  a later command whose two oids are still these gets the same answer without asking `merge-tree` again.
    remember_conflict_check(record_path.as_path(), target, head);
    let now_ms: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_millis(),
        Err(_) => 0,
    };
    record_a_kept_reference(
        common_dir,
        side_ref.as_str(),
        merge_oid.as_str(),
        Some(root),
        KEPT_IT_CONFLICTS,
        now_ms,
    );
    let mut report: String = park_line(
        session,
        reference,
        target_word.as_str(),
        paths.as_slice(),
        side_ref.as_str(),
        typed.as_str(),
        typed_ref.as_str(),
    );
    for sentence in &warnings {
        report.push_str(format!("monochromatic-git-policy-cli: warning: {sentence}\n").as_str());
    }
    return Ok(report);
}
