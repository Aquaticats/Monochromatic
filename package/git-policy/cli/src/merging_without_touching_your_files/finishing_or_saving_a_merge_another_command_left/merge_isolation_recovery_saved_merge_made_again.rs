//! What:
//!  A parked merge made again on the head the branch now names:
//!  the merge worked out apart from the checkout,
//!  the commit of that second merge,
//!  and the install of its paths once nothing of the person's stands in the way.
//! Why:
//!  A parked merge lands once the typed branch merges cleanly
//!  (`doc/decision/cli-git-a-merge-in-conflict-is-parked-and-built-files-are-built-again.md`).
//!  A merge saved for a later command whose target moved is made again before recovery,
//!  with the checks of a first merge (`saved_merges_made_again_on_a_moved_target.rs`).
//!  This is a file of its own so the decision that meets a moved branch stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const action: MergeRecoveryAction | undefined = await theSavedMergeMadeAgain({ place, root, record, intent, head, out });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name_awaiting;
/// The paths the merge changes and how the worktree stands at each.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
/// The steps the install is built from:
/// the paths of a merge,
/// the index's standing at each of them,
/// and the judgement of each in the worktree.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_index_reading::index_standings_awaiting;
/// The intent record,
/// and the ref the person typed as the record keeps it.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
/// The merging of the second merge's record and both of its refs once that merge landed.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_carry::drop_the_records_refs_then_the_record_or_say;
/// Which of a dropped record's refs go with it.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_cleanup::SideRef;
/// The install of the merge's index entries and files,
/// and the branch move after them.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_complete::complete_awaiting;
/// The line that says the saved merge was made again,
/// and the line a merge waits behind an index lock with.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_notice::{
    saved_merge_waits_for_the_index_lock,
    the_parked_merge_landed,
};
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// The reads this decision rests on:
/// the commit a ref names,
/// and whether one commit is behind another.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::{
    is_ancestor_awaiting,
    resolve_commit_awaiting,
};
/// What recovery did for one record,
/// the refusal that carries whether the merge began,
/// and what came of writing the index entries and the files.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    IndexHeldAt,
    Installed,
    MergeRecoveryAction,
    MergeRefusal,
};
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_steps::merge_changes_awaiting;
/// The merge tree made again,
/// with built files rebuilt when a parked merge conflicts only on them.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_the_merge_tree_made_again::the_merge_tree_made_again_awaiting;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_the_merges_paths_judged::judge_changes_awaiting;
/// What one changed path's standing is,
/// so a path holding the person's own bytes is recognised.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_the_merges_paths_judged::{
    Judged,
    Standing,
};
/// The awaited start of a Git command,
/// which is the only face a task of the runtime can use.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
/// The request one Git command of this decision is written as.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
/// Writing the lines this decision prints.
use std::io::Write;
/// The rule that warns about a closing word before an issue reference in a merge message.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::rule_commit_message_closing_keyword::closing_keyword_warning_sentences;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The line Git writes first in a commit object's header for a signature it made.
/// Why:
///   A signed commit is the one thing of a saved merge this command cannot make again,
///  so the header is read for this line before anything else is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNATURE_HEADER = 'gpgsig ';
/// ```
const SIGNATURE_HEADER: &str = "gpgsig ";

/// What:
///  A saved merge's own commit:
///  the message Git stores in it,
///  and whether Git signed it.
/// Why:
///  The second merge carries the person's message byte for byte,
///  and a signature decides whether the merge can be made again at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SavedCommit = { message: Uint8Array; isSigned: boolean };
/// ```
struct SavedCommit {
    /// The bytes after the commit's header,
    /// which are the message.
    message: Vec<u8>,
    /// Whether the header holds a signature line.
    is_signed: bool,
}

/// What:
///  Make a parked merge again on the head the branch now names,
///  and say what that came to,
///  or nothing when this record is not one that can be done for
///  and the ending the tool already has stands.
/// Why:
///   Every state it does not cover keeps the record parked.
///  The merge is computed from objects alone,
///  and its paths are judged before any byte of the checkout changes,
///  so a conflict,
///  a missing branch,
///  or a file holding the person's own bytes all leave the checkout and the index exactly as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theSavedMergeMadeAgain({ place, root, record, intent, head, out }): Promise<MergeRecoveryAction | undefined>;
/// ```
pub(crate) async fn the_saved_merge_made_again_awaiting<W: Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    record: &Path,
    intent: &MergeIntent,
    head: &str,
    out: &mut W,
) -> Result<Option<MergeRecoveryAction>, MergeRefusal> {
    // What: `let Some(typed) = ... else` binds the value inside an `Option` and leaves the whole function with
    //       `no_ending` when there is none; it is TS's `if (!record.typedRef) return undefined;` with the value bound.
    // Why:  a record written by a release before this one holds no ref, and that merge is left where it was saved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const typed = intent.typedRef; if (typed === undefined) return noEnding(undefined);
    // ```
    let typed: &str = match intent.typed_ref.as_deref() {
        Some(found) => found,
        None if intent.saved_behind_index_lock => "",
        None => return no_ending(Ok(None)),
    };
    // What: a capture of the person's own bytes, from the instant the merge was saved.
    // Why:  the ending that puts those bytes back is the one this decision leaves alone, because the make-again
    //       would write the merge's paths over them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (intent.carried !== undefined) return noEnding(undefined);
    // ```
    if intent.carried.is_some() {
        return no_ending(Ok(None));
    }
    // What: the commit the typed ref names now, or nothing when it names none any more.
    // Why:  a parked merge lands what that name points at by then, so the name is resolved again here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tip = await resolveCommit(place, root, typed); if (tip === undefined) return noEnding(undefined);
    // ```
    let tip_now: Option<String> = if intent.saved_behind_index_lock {
        let second_parent: String = format!("{}^2", intent.new_oid);
        match resolve_commit_awaiting(place, root, second_parent.as_str()).await {
            Ok(found) => found,
            Err(_unread) => return no_ending(Ok(None)),
        }
    } else {
        match resolve_commit_awaiting(place, root, typed).await {
            Ok(found) => found,
            Err(_unread) => return no_ending(Ok(None)),
        }
    };
    let Some(tip) = tip_now else {
        return no_ending(Ok(None));
    };
    // What: whether the typed branch is already in the branch, so a merge typed now would say there is nothing to do.
    // Why:  landing an empty merge commit is not what "Already up to date" means, so this ending stays the tool's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (await isAncestor(place, root, tip, head)) return noEnding(undefined);
    // ```
    let already_in_the_branch: bool =
        match is_ancestor_awaiting(place, root, tip.as_str(), head).await {
            Ok(found) => found,
            Err(_unread) => return no_ending(Ok(None)),
        };
    if already_in_the_branch {
        return no_ending(Ok(None));
    }
    // What: the saved merge's own commit, read for its message and its signature.
    // Why:  an unreadable commit is no merge this command can make again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saved = await theSavedCommit(place, root, intent.newOid); if (saved === undefined) return noEnding(undefined);
    // ```
    let Some(saved) = the_saved_commit_awaiting(place, root, intent.new_oid.as_str()).await else {
        return no_ending(Ok(None));
    };
    // What: whether Git signed the saved merge's commit.
    // Why:  the key and the choice were the saved command's, and a second merge that dropped the signature
    //       would be a worse answer than the one the tool already gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (saved.isSigned) return noEnding(undefined);
    // ```
    if saved.is_signed {
        return no_ending(Ok(None));
    }
    // What: the tree a merge of the typed branch into the branch makes, or nothing when it would conflict.
    // Why:  this question is answered before anything is written, and it is asked of objects alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = await theMergeTree(place, root, head, tip); if (tree === undefined) return noEnding(undefined);
    // ```
    let Some(tree) = the_merge_tree_made_again_awaiting(place, root, head, tip.as_str()).await
    else {
        return no_ending(Ok(None));
    };
    // What: a record-shaped reading of the paths the second merge writes, taken from the tree before the commit exists.
    // Why:  a path holding the person's own bytes stops this ending with no object created and nothing written,
    //       so the reading comes before the commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wouldWrite = { ...intent, oldOid: head, newOid: tree, sideRef: undefined, carried: undefined, typedRef: undefined };
    // ```
    let would_write: MergeIntent = MergeIntent {
        old_oid: String::from(head),
        new_oid: tree.clone(),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
        ..intent.clone()
    };
    // What: the paths the second merge changes.
    // Why:  they are exactly the paths its install writes, and nothing else is touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let changes: Change[]; try { changes = await mergeChanges(place, root, wouldWrite); } catch { return noEnding(undefined); }
    // ```
    let changes: Vec<Change> = match merge_changes_awaiting(place, root, &would_write).await {
        Ok(found) => found,
        Err(_unread) => return no_ending(Ok(None)),
    };
    // What: the index's standing at each of those paths.
    // Why:  an entry that is neither side of the change is staged work no merge may write over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let standings: Standing[]; try { standings = await indexStandings(place, root, head, changes); } catch { return noEnding(undefined); }
    // ```
    let standings: Vec<Standing> =
        match index_standings_awaiting(place, root, head, changes.as_slice()).await {
            Ok(found) => found,
            Err(_unread) => return no_ending(Ok(None)),
        };
    // What: how the worktree stands at each of those paths.
    // Why:  a file holding neither side is the person's own work, and it stays where it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let judgements: Judged[]; try { judgements = await judgeChanges(place, root, changes); } catch { return noEnding(undefined); }
    // ```
    let judgements: Vec<Judged> =
        match judge_changes_awaiting(place, root, changes.as_slice()).await {
            Ok(found) => found,
            Err(_unread) => return no_ending(Ok(None)),
        };
    // What: whether anything of the person's own stands in the second merge's way.
    // Why:  no merge of this command writes over their bytes, so that ending stays the one the tool already has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!nothingOfThePersonsStands(standings, judgements)) return noEnding(undefined);
    // ```
    if !nothing_of_the_persons_stands(standings.as_slice(), judgements.as_slice()) {
        return no_ending(Ok(None));
    }
    // What: The closing-word warnings of the saved message, printed once the new merge commit is made.
    // Why:  A closing word before an issue reference will close that issue when the merge reaches the default branch,
    //       and a saved record from before this rule may still hold one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const warnings = closingKeywordWarningSentences(saved.message);
    // ```
    let warnings: Vec<String> = closing_keyword_warning_sentences(saved.message.as_slice());
    // What: the merge commit of the typed branch on the branch as it now stands, or nothing when Git made none.
    // Why:  it carries the saved merge's own message, and it names no ref until the branch moves to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const merged = await theMergeCommit({ place, root, head, tip, tree, message: saved.message }); if (merged === undefined) return noEnding(undefined);
    // ```
    let Some(remerged) = the_merge_commit_awaiting(
        place,
        root,
        head,
        tip.as_str(),
        tree.as_str(),
        saved.message.as_slice(),
    )
    .await
    else {
        return no_ending(Ok(None));
    };
    // What: the record-shaped pair of commits the install is given: the branch as it now stands, and the new merge.
    // Why:  the install writes the paths between them and moves the branch from the first to the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const again = { ...intent, oldOid: head, newOid: merged, sideRef: undefined, carried: undefined, typedRef: undefined };
    // ```
    let again: MergeIntent = MergeIntent {
        old_oid: String::from(head),
        new_oid: remerged.clone(),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
        ..intent.clone()
    };
    // What: the install of the second merge's index entries and files, then the branch move, waited for here.
    // Why:  a lock another program holds writes nothing, and the record and the side ref then stay for the next command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installed = await complete({ place, root, record, intent: again, changes, judgements, installedBefore: false, out });
    // ```
    let installed: Installed = complete_awaiting(
        place,
        root,
        record,
        &again,
        changes.as_slice(),
        judgements.as_slice(),
        false,
        out,
    )
    .await?;
    // What: whether nothing of the second merge could be written because another program holds the index.
    // Why:  the saved merge is still on its side ref, so the command is told where it is and the next one tries again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (installed === 'index-held') { out.write(savedMergeWaitsForTheIndexLock(...)); return { kind: 'index-held', at: { ... } }; }
    // ```
    match installed {
        Installed::IndexHeld => {
            let line: String = saved_merge_waits_for_the_index_lock(
                intent.target_ref.as_deref().unwrap_or("HEAD"),
                intent.side_ref.as_deref().unwrap_or("its side ref"),
                place.git_dir.join("index.lock").as_path(),
            );
            let _noted = out.write_all(line.as_bytes());
            return Ok(Some(MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: false,
                landed: false,
                branch_moved: true,
            })));
        }
        Installed::PutBack {
            side_ref,
            lock,
        } => {
            let line: String = crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back::put_back_saved_line(
                intent.target_ref.as_deref().unwrap_or("HEAD"),
                side_ref.as_str(),
                lock.as_path(),
            );
            let _noted = out.write_all(line.as_bytes());
            return Ok(Some(MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: false,
                landed: false,
                branch_moved: true,
            })));
        }
        Installed::Written => {}
    }
    // What: the record and both refs it keeps, dropped now that the second merge is in the branch.
    // Why:  the commit saved first is named by nothing after this,
    //       which is what the owner's answer chose for it, and a deletion another command's lock blocks
    //       keeps the record for the next command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await dropTheRecordsRefsThenTheRecordOrSay({ place, root, record, intent, sideRef: 'drop', began: false, out });
    // ```
    drop_the_records_refs_then_the_record_or_say(
        place,
        root,
        record,
        intent,
        SideRef::Drop,
        false,
        out,
    )
    .await?;
    // What: the line that says the branch now names a merge of what was typed, and where the first commit went.
    // Why:  the command changed the person's branch, so it says so rather than leaving them to find it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // out.write(theSavedMergeMadeAgain(sideRef, typed, targetRef, savedOid, merged));
    // ```
    let side_ref: &str = intent.side_ref.as_deref().unwrap_or("its side ref");
    let target_ref: &str = intent.target_ref.as_deref().unwrap_or("HEAD");
    let landed_subject: String = if typed.is_empty() {
        let short: String = short_name_awaiting(
            &place.git,
            root,
            place.git_dir.as_path(),
            None,
            tip.as_str(),
        )
        .await;
        format!("the pulled commit {short}")
    } else {
        String::from(typed)
    };
    let line: String = the_parked_merge_landed(
        side_ref,
        landed_subject.as_str(),
        target_ref,
        intent.new_oid.as_str(),
        remerged.as_str(),
    );
    let _noted = out.write_all(line.as_bytes());
    for sentence in &warnings {
        let _warned = writeln!(out, "monochromatic-git-policy-cli: warning: {sentence}");
    }
    // What: `Some(...)` wraps the action in the `Option` the caller reads, and it is the tail expression.
    // Why:  the caller must know a merge landed here, because that changes what its own command may say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'merged-again';
    // ```
    return Ok(Some(MergeRecoveryAction::MergedAgain));
}

/// What:
///  One decision's answer that ends the way the tool already ends,
///  and the note in the log that says a saved merge stayed where it was saved.
/// Why:
///  Every question this decision cannot answer is answered by the ending the tool already has,
///  and a reader of the log needs to know which state was met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noEnding<T>(answer: T): T { debug('theSavedMergeMadeAgain', 'left where it was saved'); return answer; }
/// ```
fn no_ending<T>(answer: T) -> T {
    debug(
        "theSavedMergeMadeAgain",
        "this saved merge cannot be made again on the branch as it now stands, so it stays on its side ref",
    );
    return answer;
}

/// What:
///  Read the saved merge's commit object,
///  or nothing when it cannot be read.
/// Why:
///   `git cat-file commit` prints the header and then the message after one empty line,
///  and that message is what the second merge's commit carries unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theSavedCommit(place, root, oid): Promise<SavedCommit | undefined>;
/// ```
async fn the_saved_commit_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    oid: &str,
) -> Option<SavedCommit> {
    // What: the command that prints a commit object's own bytes.
    // Why:  the message and the signature are both in those bytes, and nothing else holds them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = gitRequest(root, ['cat-file', 'commit', oid]);
    // ```
    let request: GitRequest = GitRequest::new(root, &["cat-file", "commit", oid]);
    // What: `match` on the start of the command: its output when it answered, and nothing for a start or a status
    //       that failed.
    // Why:  a commit this cannot read is no merge this can make again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = await tryOrUndefined(() => runGit(place, request)); if (bytes === undefined || !bytes.succeeded) return undefined;
    // ```
    let bytes: Vec<u8> = match run_git_awaiting(&place.git, &request).await {
        Ok(found) if found.succeeded() => found.stdout,
        _unread => return None,
    };
    // What: where the header ends, or nothing when the object holds no empty line at all;
    //       the `?` after the call returns `None` from this function when there is no position.
    // Why:  everything after that line is the message and everything before it is the header,
    //       and an object without that line is no commit this command can read a message from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headerEnd = anEmptyLineIn(bytes); if (headerEnd === undefined) return undefined;
    // ```
    let header_end: usize = an_empty_line_in(bytes.as_slice())?;
    // What: the header bytes and the message bytes, split at that empty line.
    // Why:  the header decides whether the commit was signed and the message is what the new commit carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = bytes.subarray(0, headerEnd); const message = bytes.subarray(headerEnd + 2);
    // ```
    let header: &[u8] = &bytes[..header_end];
    let message: Vec<u8> = bytes[header_end + 2..].to_vec();
    // What: `Some(...)` wraps the read commit in the `Option` the caller reads, and it is the tail expression.
    // Why:  the caller needs both facts, and the absent variant means the commit could not be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { message, isSigned: aSignedCommit(header) };
    // ```
    return Some(SavedCommit {
        message,
        is_signed: a_signed_commit(header),
    });
}

/// What:
///  Where a commit object's header ends,
///  which is the first empty line in it.
/// Why:
///  Everything after that line is the message,
///  and everything before it is the header a signature stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anEmptyLineIn = (bytes: Uint8Array): number | undefined => { for (let i = 0; i + 1 < bytes.length; i += 1) if (bytes[i] === 10 && bytes[i + 1] === 10) return i; };
/// ```
fn an_empty_line_in(bytes: &[u8]) -> Option<usize> {
    // What: `0..len.saturating_sub(1)` is the range of indices where a two-byte look still fits;
    //       `len()` is the byte count (a `usize`, where a reader might expect `u32` or `i64`), and
    //       `saturating_sub` is the subtraction that answers 0 instead of going below it.
    // Why:  a commit of one byte or none has no empty line, and the range must not wrap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index + 1 < bytes.length; index += 1) {
    // ```
    for index in 0..bytes.len().saturating_sub(1) {
        // What: `b'\n'` is a single byte, the line feed, and `bytes[index]` is one byte of the object.
        // Why:  two line feeds in a row are the empty line that separates a commit's header from its message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   if (bytes[index] === 10 && bytes[index + 1] === 10) return index;
        // ```
        if bytes[index] == b'\n' && bytes[index + 1] == b'\n' {
            return Some(index);
        }
    }
    // What: `None` is the absent variant of `Option`, so this function answers "no empty line here".
    // Why:  a caller that finds none cannot tell a message from a header, so it leaves the merge where it was saved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  Whether a commit object's header carries a signature.
/// Why:
///  Git writes one header line per signature and its first line begins with this word,
///  so the header's own lines are the whole test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSignedCommit(header: Uint8Array): boolean { return header.text().split('\n').some((line) => line.startsWith('gpgsig ')); }
/// ```
fn a_signed_commit(header: &[u8]) -> bool {
    // What: the header as text, with bytes that are not text replaced; `String` is an owned buffer
    //       where `&str` would be a borrowed view.
    // Why:  the header is compared line by line, and a line is a string operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text: string = new TextDecoder().decode(header);
    // ```
    let text: String = String::from_utf8_lossy(header).into_owned();
    // What: each line of the header, and whether it begins with the signature word.
    // Why:  one such line is a signature this command cannot make again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) if (line.startsWith(SIGNATURE_HEADER)) return true;
    // ```
    for line in text.split('\n') {
        if line.starts_with(SIGNATURE_HEADER) {
            return true;
        }
    }
    // What: `false` is the answer for a header with no signature line.
    // Why:  an unsigned saved merge is one whose second merge needs no key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
///  The merge commit of `tip` on `head`,
///  carrying the saved merge's own message,
///  or nothing when Git could not create it.
/// Why:
///  `git commit-tree` takes the message on standard input and writes no ref,
///  so the commit exists only as an object until the branch moves to it,
///  and a command killed before that leaves nothing a reader of the branch would find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theMergeCommit({ place, root, head, tip, tree, message }): Promise<string | undefined>;
/// ```
async fn the_merge_commit_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    head: &str,
    tip: &str,
    tree: &str,
    message: &[u8],
) -> Option<String> {
    // What: the command that creates a commit from a tree and two parents;
    //       `-p` names a parent, and Git's own merge puts the branch first.
    // Why:  a merge commit's first parent is the head it was made on, which is what the branch moves from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = gitRequest(root, ['commit-tree', tree, '-p', head, '-p', tip]);
    // ```
    let mut request: GitRequest =
        GitRequest::new(root, &["commit-tree", tree, "-p", head, "-p", tip]);
    // What: the message on standard input, as the person's merge carried it.
    // Why:  a merge typed again keeps the message of the merge that was saved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // request.input = message;
    // ```
    request.input = Some(message.to_vec());
    // What: the command's own output, or nothing when it did not start.
    // Why:  a commit Git never wrote cannot be landed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = await tryOrUndefined(() => runGit(place, request)); if (created === undefined) return undefined;
    // ```
    let created = match run_git_awaiting(&place.git, &request).await {
        Ok(output) => output,
        Err(_unstarted) => return None,
    };
    // What: whether the command answered with status 0, which is the commit it wrote.
    // Why:  a commit Git refused is no merge to install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!created.succeeded) return undefined;
    // ```
    if !created.succeeded() {
        return None;
    }
    // What: the object name Git printed, as text without its line break.
    // Why:  the install and the line both name this commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oid = created.stdout.text().trim();
    // ```
    let oid: String = String::from_utf8_lossy(&created.stdout).trim().to_owned();
    // What: nothing when the command printed no object name.
    // Why:  an empty answer is no commit, and a branch may not be moved to nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (oid === '') return undefined;
    // ```
    if oid.is_empty() {
        return None;
    }
    // What: `Some(oid)` wraps the commit in the `Option` the caller reads, and it is the tail expression.
    // Why:  the caller installs this commit and moves the branch to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return oid;
    // ```
    return Some(oid);
}

/// What:
///  Whether every path the second merge writes holds one of its own two sides here,
///  in the index and in the worktree.
/// Why:
///  A path holding anything else is the person's own bytes,
///  which no merge of this command may write over:
///  the ending the tool already has puts nothing in the checkout and leaves them where they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingOfThePersonsStands = (index, worktree) => index.every((s) => s !== 'foreign') && worktree.every((j) => j.standing !== 'foreign');
/// ```
fn nothing_of_the_persons_stands(
    index_standing: &[Standing],
    judgements: &[Judged],
) -> bool {
    // What: each path's index standing, and whether it is anything but one of the merge's own two sides.
    // Why:  a staged version that is neither side has no other name, so it is never written over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const standing of index) if (standing === 'foreign') return false;
    // ```
    for standing in index_standing {
        if *standing == Standing::Foreign {
            return false;
        }
    }
    // What: each path's worktree judgement, read for the same answer.
    // Why:  their file is the same bytes by another name, and it is kept the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const judged of worktree) if (judged.standing === 'foreign') return false;
    // ```
    for judged in judgements {
        if judged.standing == Standing::Foreign {
            return false;
        }
    }
    // What: `true` is the answer when every path holds one of the merge's own sides.
    // Why:  the install has nothing of anyone's to write over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}
