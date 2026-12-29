//! What:
//!  What one round of an isolated merge writes of its merge,
//!  once the round has judged the paths it changes:
//! the message the merge carries,
//! the capture of the person's own work,
//! the merge commit,
//! the update that puts it in the checkout,
//! and the lines that name the files the word pass merged.
//! Why:
//!   `merge_isolation_round.rs` reads the branch,
//! the person's paths and the merge tree,
//! and keeps its own file inside the code-line limit;
//! the steps that write the message,
//! the capture and the commit are a file of their own that it imports
//!  and that imports nothing from it.
//!  The words a merge whose editor left no message prints belong here too,
//! because nothing else reads them,
//! and so do the lines a finished merge prints about the files the word pass merged,
//! because nothing else prints them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = await writeTheRoundsMerge({ input, session, shape, config, ends, places, tree, description, overlap, opensEditor, edited, secondPassFiles });
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The merge another command left open in this checkout,
/// beside which this merge's result is saved instead of applied.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// The writing half of an isolated merge,
/// which moves the checkout.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_apply::apply;
/// The merge commit this round creates.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_apply_commit::commit_merge;
/// The person's own work in the paths the merge changes.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::{
    capture_work,
    capture_work_beside_open_merge,
};
/// The mode and object of each titled path in a tree.
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::tree_entries;
/// Why a Git question could not be answered.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;
/// A run of Git and its finished bytes.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;
/// Maps from the worktree's paths to their mode and object in a tree.
use std::collections::BTreeMap;
/// The record of that work in the paths the merge changes.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture;
/// The ref of its own that keeps the capture's objects from `git gc`.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture;
/// The editor a merge opens for its message when the checkout holds the person's own work.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_editor::{
    EditorPlace,
    EditorRefusal,
    asked_once,
};
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The merge messages.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_message::{
    clean_message,
    default_merge_message,
};
/// The values an isolated merge passes between its steps,
/// and the ending every early stop of one takes.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IsolatedMerge,
    IsolatedMergeInput,
    MergeConfig,
    Plan,
    TAG,
    refused,
};
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::MergeShape;
/// The block a merge commit's message carries for every part the pass settled.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_message::{
    message_with_the_block,
    part_lines_block,
};
/// The lines that name the files the word pass merged.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_tree::announce;
/// The word-level second pass over the conflicts of the merge tree.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_verdicts::Merged;
/// The number this command is known by in the journal.
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// The rule that warns about a closing word before an issue reference in a merge message.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::rule_commit_message_closing_keyword::closing_keyword_warning_sentences;

/// What:
///  The finished merge with the lines that list the files the second pass merged by word,
/// ahead of Git's own words.
/// Why:
///   The journal entries and the lines are produced only now,
/// after the merge is in the checkout,
/// so neither says a merge happened that was refused or undone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withSecondPassReport(done: IsolatedMerge, merged: Merged[]): IsolatedMerge;
/// ```
pub fn with_second_pass_report(
    done: IsolatedMerge,
    merged: &[Merged],
) -> IsolatedMerge {
    match done {
        IsolatedMerge::Finished {
            code: 0,
            stdout,
            stderr,
        } if !merged.is_empty() => {
            let mut report: String = String::new();
            for line in announce(
                "monochromatic-git-policy-cli: ",
                (CLIENT_IDENTIFIER, "merge"),
                merged,
            ) {
                report.push_str(line.as_str());
                report.push('\n');
            }
            return IsolatedMerge::Finished {
                code: 0,
                stdout,
                stderr: report + stderr.as_str(),
            };
        }
        other => return other,
    }
}

/// What:
///  The message the merge carries,
/// the capture of the person's own work in the paths it changes,
/// the merge commit,
/// and the update that puts it in the checkout.
/// Why:
///   These are the writes of one round,
/// and the round that read the branch hands them what it read,
/// so no step here reads the repository again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeTheRoundsMerge(args): Promise<IsolatedMerge>; // throws Bail
/// ```
pub(crate) fn write_the_rounds_merge(
    input: &IsolatedMergeInput<'_>,
    session: &Session,
    shape: &MergeShape,
    config: &MergeConfig,
    ends: (&str, &str, &str),
    places: (&Path, &Path),
    tree: &str,
    description: Option<String>,
    overlap: &[Vec<u8>],
    opens_editor: bool,
    edited: &mut Option<Vec<u8>>,
    second_pass_files: &[Merged],
    an_open_merge: Option<&AnOpenMerge>,
    kept_stale_paths: &[crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::KeptStalePath],
    held_ahead: Option<
        &crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held,
    >,
) -> Result<IsolatedMerge, Bail> {
    let (head, target, reference): (&str, &str, &str) = ends;
    let (git_dir, root): (&Path, &Path) = places;
    let written: Vec<u8> = match (&shape.message, description) {
        (Some(given), _) => given.clone(),
        (None, Some(line)) => default_merge_message(&session.context, line.as_str(), shape.log)?,
        (None, None) => return Err(Bail::Forward(None)),
    };
    // The message a merge that opens an editor is committed with is the person's: their editor reads the merge's own
    //  message in `<git-dir>/MERGE_MSG`, as native Git writes it, and its cleanup is the one an edited commit gets. The
    //  editor runs before the capture, so a message that is never written leaves no object and no ref behind.
    let mut message: Vec<u8> = if opens_editor {
        let place: EditorPlace<'_> = EditorPlace {
            session,
            git_dir,
        };
        match asked_once(edited, &place, written.as_slice()) {
            Ok(found) => found,
            Err(EditorRefusal::NoEditor) => return Err(Bail::Forward(None)),
            Err(refusal) => return Err(refused(1, editor_stopped(reference, &refusal))),
        }
    } else {
        clean_message(&session.context, written.as_slice())?
    };
    // The bytes are written and kept on a ref of their own before the record exists and before the first byte of the checkout
    //  changes, so a kill at any instant leaves them where recovery finds them. A capture that cannot be made is native Git's
    //  command, which refuses such a checkout with its own words and changes nothing.
    let unmerged: Vec<Vec<u8>> =
        match crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::unmerged_paths_for_capture(&session.context, root) {
            Ok(found) => found,
            Err(reason) => {
                debug(TAG, format!("native Git runs this merge: {reason}").as_str());
                return Err(Bail::Forward(None));
            }
        };
    for path in overlap {
        if unmerged.contains(path) {
            return Err(refused(
                1,
                format!(
                    "monochromatic-git-policy-cli: git merge {reference}: {} holds an unmerged index entry, so this merge was not made and nothing in the worktree, the index or the branch changed.\n",
                    String::from_utf8_lossy(path.as_slice())
                ),
            ));
        }
    }
    let carried: Option<Capture> = match capture_for(
        &session.context,
        root,
        session,
        head,
        overlap,
        an_open_merge,
    ) {
        Ok(found) => found,
        Err(reason) => {
            debug(TAG, format!("native Git runs this merge: its paths hold work this command cannot carry: {reason}").as_str());
            return Err(Bail::Forward(None));
        }
    };
    // What: the lines that name the files the word pass merged are added to the message after the message's own bytes.
    // Why:  A merge the pass finished says what the pass decided, and a message of the person's own (`-m`, `-F`, an
    //       edited one) keeps every byte of theirs because the block goes after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const committed = Buffer.concat([message, partLinesBlock(secondPassFiles) ?? '']);
    // ```
    if let Some(block) = part_lines_block(second_pass_files) {
        message = message_with_the_block(message.as_slice(), block.as_str());
    }
    // What: The closing-word warnings of the final merge message, printed after the merge commit is made.
    // Why:  A closing word before an issue reference will close that issue on GitHub when the merge reaches
    //       the default branch, whether it came from `-m`, `-F`, an editor or the default merge message,
    //       and the commit goes through with the sentence printed as a warning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const warnings = closingKeywordWarningSentences(message);
    // ```
    let warnings: Vec<String> = closing_keyword_warning_sentences(message.as_slice());
    let new_oid: String = match commit_merge(session, shape, config, (head, target, tree), message)
    {
        Ok(created) => created,
        Err(failure) => {
            return Err(refused(
                128,
                format!(
                    "monochromatic-git-policy-cli: git merge {reference}: the merge commit could not be created, and nothing was changed: {}\n",
                    failure.into_message()
                ),
            ));
        }
    };
    let plan: Plan<'_> = Plan {
        shape,
        config,
        git_dir,
        root,
        old_oid: head,
        new_oid: new_oid.as_str(),
        carried: carried.as_ref(),
        an_open_merge,
        kept_stale_paths,
        held_ahead,
    };
    let done: IsolatedMerge = apply(input, session, &plan)?;
    return Ok(with_closing_keyword_warnings(
        with_second_pass_report(done, second_pass_files),
        warnings.as_slice(),
    ));
}

/// What:
///  The finished merge with one warning line for each closing word found in its message.
/// Why:
///  The merge is made and its status is what it would be without the check,
///  and the writer reads the warnings on standard error of the command they ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withClosingKeywordWarnings(done: IsolatedMerge, warnings: string[]): IsolatedMerge {
///   if (done.kind !== 'finished' || warnings.length === 0) return done;
///   return { ...done, stderr: warnings.map(w => `monochromatic-git-policy-cli: warning: ${w}\n`).join('') + done.stderr };
/// }
/// ```
fn with_closing_keyword_warnings(
    done: IsolatedMerge,
    warnings: &[String],
) -> IsolatedMerge {
    if warnings.is_empty() {
        return done;
    }
    return match done {
        IsolatedMerge::Finished {
            code,
            stdout,
            stderr,
        } => {
            let mut report: String = String::new();
            for sentence in warnings {
                report.push_str(
                    format!("monochromatic-git-policy-cli: warning: {sentence}\n").as_str(),
                );
            }
            IsolatedMerge::Finished {
                code,
                stdout,
                stderr: report + stderr.as_str(),
            }
        }
        other => other,
    };
}

/// What:
///  The person's own work in `paths`,
/// captured as objects and kept on a ref of its own.
/// Why:
///   A ref written before the record and before the checkout changes is what makes the bytes survive a kill at any
///  instant (`SPEC.md`,
/// "Merges and commits never fail").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function captureFor(context, root, paths): Promise<Capture | null>;
/// ```
fn capture_for(
    context: &GitContext,
    root: &Path,
    session: &Session,
    head: &str,
    paths: &[Vec<u8>],
    open_merge: Option<&AnOpenMerge>,
) -> Result<Option<Capture>, String> {
    if paths.is_empty() {
        return Ok(None);
    }
    let capture: Capture = match open_merge {
        None => capture_work(context, root, paths)?,
        Some(open) => {
            let result_tree: String = open_merge_result_tree(session, head, open)?;
            let open_result: BTreeMap<Vec<u8>, (String, String)> =
                tree_entries(context, root, result_tree.as_str(), paths)
                    .map_err(open_result_unreadable)?;
            let old_head: BTreeMap<Vec<u8>, (String, String)> =
                tree_entries(context, root, head, paths).map_err(branch_entries_unreadable)?;
            match capture_work_beside_open_merge(context, root, paths, &open_result, &old_head)? {
                Some(found) => found,
                None => return Ok(None),
            }
        }
    };
    return Ok(Some(keep_capture(context, root, &capture)?));
}

/// What:
///  The reason the open merge's result could not be read at these paths.
/// Why:
///  The capture falls back to native Git with a reason the debug line keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openResultUnreadable(failure: FailureCode): string;
/// ```
fn open_result_unreadable(failure: FailureCode) -> String {
    return format!("the open merge's result could not be read at these paths ({failure:?})");
}

/// What:
///  The reason the branch's own entries could not be read at these paths.
/// Why:
///  The capture falls back to native Git with a reason the debug line keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function branchEntriesUnreadable(failure: FailureCode): string;
/// ```
fn branch_entries_unreadable(failure: FailureCode) -> String {
    return format!("the branch's own entries could not be read at these paths ({failure:?})");
}

/// What:
///  The tree holding the result of the open merge,
///  from Git's own `AUTO_MERGE` or,
///  when it is absent,
///  from merging the two heads.
/// Why:
///  Comparing a captured layer with what the open merge wrote works from the tree that merge produced,
///  and a native Git too old for `AUTO_MERGE` still leaves the two heads a merge of them answers for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openMergeResultTree(session, head, open): string;
/// ```
fn open_merge_result_tree(
    session: &Session,
    head: &str,
    open: &AnOpenMerge,
) -> Result<String, String> {
    let named: GitOutput = session.run(&["rev-parse", "--verify", "--quiet", "AUTO_MERGE"])?;
    let oid: String = String::from_utf8_lossy(named.stdout.as_slice())
        .trim()
        .to_owned();
    if named.succeeded() && !oid.is_empty() {
        return Ok(oid);
    }
    if open.merge_head.len() != 1 {
        return Err(String::from(
            "the open merge has no AUTO_MERGE and does not name one head to merge",
        ));
    }
    let other: &str = open.merge_head[0].as_str();
    let merged: GitOutput = session.run(&[
        "merge-tree",
        "--write-tree",
        "-z",
        "--no-messages",
        "--allow-unrelated-histories",
        head,
        other,
    ])?;
    if !matches!(merged.code, Some(0) | Some(1)) {
        return Err(format!(
            "the open merge's result could not be written: {}",
            String::from_utf8_lossy(merged.stderr.as_slice()).trim()
        ));
    }
    let (tree, _conflicts) =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::conflicts_of_merge_tree(
            merged.stdout.as_slice(),
        );
    if tree.is_empty() {
        return Err(String::from("the open merge's result named no tree"));
    }
    return Ok(tree);
}

/// What:
///  The words for a merge whose editor left no message.
/// Why:
///   Everything the command would have changed is still as it was,
/// so the outcome is the person's message to rewrite,
///  and the sentence says both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function editorStopped(reference: string, refusal: EditorRefusal): string;
/// ```
fn editor_stopped(
    reference: &str,
    refusal: &EditorRefusal,
) -> String {
    let reason: &str = match refusal {
        EditorRefusal::Stopped(detail) => detail.as_str(),
        EditorRefusal::Empty => "the editor left an empty message",
        EditorRefusal::NoEditor => "Git resolved no editor for this environment",
    };
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: {reason}, so the merge was not made and nothing in the repository changed. \
         Run the merge again to write the message.\n"
    );
}
