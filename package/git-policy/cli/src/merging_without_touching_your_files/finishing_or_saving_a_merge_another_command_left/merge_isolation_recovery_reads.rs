//! What:
//!  What recovery reads to decide whose checkout this is and whether a merge began:
//!  the branch `HEAD` names,
//!  the commit a ref names,
//!  and whether the index or the worktree holds the merge.
//! Why:
//!  These are the reads a person's command pays for on every merge record it meets,
//! and they are reads only;
//!  the decision they feed lives in `merge_isolation_recovery.rs`,
//! which keeps the file under the package's line limit.
//!
//!  Each read is one body waited on by the caller:
//! the recovery that a task awaits,
//!  because a synchronous Git start registers its step's pipes by entering the runtime,
//! which is refused from inside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const checkedOut = await symbolicRef({ place, root }); const current = await resolveCommit({ place, root, reference });
//! ```

use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::{
    Change,
    parse_raw_changes,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRefusal;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_the_merges_paths_judged::{
    Judged,
    Standing,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::{
    run_git_awaiting,
    run_git_checked_awaiting,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use std::path::Path;

/// What:
///  Whether an index entry is the merge's own,
/// which is the only evidence that Git began to install it.
/// Why:
///   Named rather than written as a closure inside `any`,
/// and it says what the check means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsTheMergesEntry = (standing: Standing) => standing === 'new';
/// ```
pub fn holds_the_merges_entry(standing: &Standing) -> bool {
    return *standing == Standing::New;
}

/// What:
///  Whether the worktree holds the merge's content at this path,
/// which is the only evidence that Git began.
/// Why:
///   Named rather than written as a closure inside `any`,
/// and it says what the check means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsTheMerge = (judged: Judged) => judged.standing === 'new';
/// ```
pub fn holds_the_merge(judged: &Judged) -> bool {
    return judged.standing == Standing::New;
}

/// What:
///  The branch `HEAD` names in `root`,
/// or nothing when it names a commit itself.
/// Why:
///   The checkout a merge installs into is the one its branch is checked out in;
/// `symbolic-ref` says which branch that is,
/// and fails on a detached `HEAD`,
/// which the record names with no target ref of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = await git(['symbolic-ref', '--quiet', 'HEAD']); return named.succeeded ? named.stdout.trim() : undefined;
/// ```
pub async fn symbolic_ref_awaiting(
    place: &RecoveryPlace,
    root: &Path,
) -> Result<Option<String>, RecoveryError> {
    let request: GitRequest = GitRequest::new(root, &["symbolic-ref", "--quiet", "HEAD"]);
    let output = match run_git_awaiting(&place.git, &request).await {
        Ok(done) => done,
        Err(error) => {
            return Err(RecoveryError(format!(
                "git symbolic-ref could not start: {error}"
            )));
        }
    };
    if !output.succeeded() {
        return Ok(None);
    }
    return Ok(Some(
        String::from_utf8_lossy(&output.stdout).trim().to_owned(),
    ));
}

/// What:
///  The commit a ref names,
/// or nothing when it names none.
/// Why:
///   The branch value decides whether the merge landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveCommit(reference: string): Promise<string | undefined>;
/// ```
pub async fn resolve_commit_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    reference: &str,
) -> Result<Option<String>, RecoveryError> {
    let revision: String = format!("{reference}^{{commit}}");
    let request: GitRequest = GitRequest::new(
        root,
        &["rev-parse", "--verify", "--quiet", revision.as_str()],
    );
    let output = match run_git_awaiting(&place.git, &request).await {
        Ok(done) => done,
        Err(error) => {
            return Err(RecoveryError(format!(
                "git rev-parse could not start: {error}"
            )));
        }
    };
    if !output.succeeded() {
        return Ok(None);
    }
    return Ok(Some(
        String::from_utf8_lossy(&output.stdout).trim().to_owned(),
    ));
}

/// What:
///  Whether the branch at `tip` does not already hold the merge's content at each of the merge's paths.
/// Why:
///   A path whose content the branch already has is one an independent commit could have made,
/// so its match in the index
///  or the worktree is no evidence that recovery installed anything;
/// evidence is a path the branch does not have and the checkout holds the merge for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathsTheBranchDoesNotHold({ place, root, tip, changes, nextOid }): boolean[]; // diff-tree tip..nextOid
/// ```
pub async fn paths_the_branch_does_not_hold_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    tip: &str,
    next_oid: &str,
    changes: &[Change],
) -> Result<Vec<bool>, RecoveryError> {
    let request: GitRequest = GitRequest::new(
        root,
        &[
            "diff-tree",
            "-r",
            "-z",
            "--raw",
            "--no-renames",
            "--no-abbrev",
            tip,
            next_oid,
        ],
    );
    let output = match run_git_checked_awaiting(&place.git, &request).await {
        Ok(done) => done,
        Err(error) => return Err(RecoveryError(error.to_string())),
    };
    let differing: Vec<Change> =
        parse_raw_changes(output.stdout.as_slice()).map_err(RecoveryError)?;
    let mut found: Vec<bool> = Vec::with_capacity(changes.len());
    for change in changes {
        let mut lacks: bool = false;
        for moved in &differing {
            if moved.path == change.path {
                lacks = true;
                break;
            }
        }
        found.push(lacks);
    }
    return Ok(found);
}

/// What:
///  Whether every path that stands in the way of a saved merge holds a file whose bytes are neither side's,
///  which is the person's own edit and nothing a merge wrote.
/// Why:
///   A merge saved behind a live `index.lock` never began,
/// and where the person's own edits stand in its paths it cannot
///  be installed without writing over bytes only they hold.
///  A directory in the way,
/// or a file whose bytes are one side's and whose mode differs,
/// is not that:
/// both are read as they always were,
/// and the refusal that keeps the record stands.
///  So the answer decides between settling the record with its ref named and refusing,
/// and it is read from the same judgements the decision already has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function thePathsHoldOnlyThePersonsOwnBytes({ place, root, changes, judgements }): Promise<boolean>; // every Foreign path a file whose file form neither side has
/// ```
pub async fn the_paths_hold_only_the_persons_own_bytes_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    changes: &[Change],
    judgements: &[Judged],
) -> bool {
    let mut found_one: bool = false;
    for (change, judged) in changes.iter().zip(judgements.iter()) {
        if judged.standing != Standing::Foreign {
            continue;
        }
        // A directory or another entry has no bytes of its own to judge, and a mode of the person's over a side's bytes is not an
        //  edit this answer covers.
        let Some(content) = judged.content.as_deref() else {
            return false;
        };
        for side in [change.old_oid.as_str(), change.new_oid.as_str()] {
            if crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_asides_proof::the_file_form_of_awaiting(
                &place.git,
                root,
                change.path.as_slice(),
                side,
            )
            .await
            .as_deref()
                == Some(content)
            {
                return false;
            }
        }
        found_one = true;
    }
    return found_one;
}

/// What:
///  Whether the capture a saved merge keeps holds the bytes and the mode of every file that stands in its way,
///  so the merge can be installed over them and carry them back.
/// Why:
///   A merge saved behind a live `index.lock` never began,
/// and the person's own edits may stand in its paths.
///  Installing the merge takes each of those files aside and removes the aside once the merge's content is in place,
/// which loses their bytes unless the capture already holds them.
/// The capture holds what the file held when the merge was saved,
///  so the bytes and the executable bit the file has now are compared with it:
/// a file newer than the capture,
/// or one whose mode they changed since,
/// is not covered and the record settles without installing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCaptureHoldsThem = (intent, changes, judgements) => everyForeignPathHasContentAndModeIn(intent.carried);
/// ```
pub fn the_capture_holds_every_file_in_the_way(
    intent: &crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent,
    changes: &[Change],
    judgements: &[Judged],
) -> bool {
    let Some(capture) = intent.carried.as_ref() else {
        return false;
    };
    let mut found_one: bool = false;
    for (change, judged) in changes.iter().zip(judgements.iter()) {
        if judged.standing != Standing::Foreign {
            continue;
        }
        let mut named: Option<&crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::CapturedPath> = None;
        for candidate in &capture.paths {
            if candidate.path == change.path {
                named = Some(candidate);
            }
        }
        let Some(entry) = named else { return false };
        let Some(file) = entry.worktree.as_ref() else {
            return false;
        };
        if judged.content.as_deref() != Some(file.blob.as_str()) {
            return false;
        }
        // A mode the person set after the merge was saved is theirs too, and only the capture's copy of it is kept.
        if let Some(identity) = judged.identity
            && (identity.mode & 0o111 != 0) != (file.mode == "100755")
        {
            return false;
        }
        found_one = true;
    }
    return found_one;
}

/// What:
///  Whether one commit is an ancestor of another,
/// which is what says a merge landed and a branch was built on it.
/// Why:
///   The two cases of a moved branch are unlike:
/// a branch built on the merge holds its content,
/// and one that was reset away does not.
/// A merge whose own carry runs asks the same question about the branch it landed on
///  (`merge_isolation_apply_moved.rs`).
///  `git merge-base --is-ancestor` answers `0` for yes and `1` for no;
/// any other exit,
/// and a command that never started,
/// is a read that failed.
/// The exit status is read here rather than the failure's wording,
/// as `ancestry_of` reads the
///  same command (`pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/words_and_limits_of_a_reconcile.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAncestor(place, root, ancestor, commit): boolean | undefined; // git merge-base --is-ancestor
/// ```
pub(crate) async fn is_ancestor_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    ancestor: &str,
    commit: &str,
) -> Result<bool, MergeRefusal> {
    let arguments: [&str; 4] = ["merge-base", "--is-ancestor", ancestor, commit];
    // The status is read from the start itself: `git merge-base --is-ancestor` answers "no" with status 1 and nothing on standard
    //  error, and a failure message carries only what Git printed, so a "no" read from that text was a refusal that stopped every
    //  command in the worktree (a cross-vendor audit of alpha.10, its third finding).
    return match run_git_awaiting(&place.git, &GitRequest::new(root, &arguments)).await {
        Ok(found) if found.succeeded() => Ok(true),
        // The one answer `--is-ancestor` gives for "no".
        Ok(found) if found.code == Some(1) => Ok(false),
        // Any other status is a failure to read, and the words name what Git said and the command that said it.
        Ok(found) => Err(MergeRefusal {
            error: RecoveryError(format!(
                "git merge-base --is-ancestor failed: {}",
                found.error_text()
            )),
            began: true,
        }),
        Err(error) => Err(MergeRefusal {
            error: RecoveryError(format!(
                "git merge-base --is-ancestor could not start: {error}"
            )),
            began: true,
        }),
    };
}

/// What:
///  Whether a merge whose commit is named by a record is already in the branch at `head`:
///  the merge commit itself,
///  or its second parent with the work its capture holds already in the branch.
/// Why:
///   A merge made again has another commit id,
///  so a second finisher that asks only for the saved commit sees "not contained"
///  and merges the saved merge on top although its second parent landed long ago.
///  A merge whose work is not all in the branch has not landed:
///  a captured file with other bytes than the branch's,
///  a conflict answer,
///  or a second parent the branch does not hold keeps the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theMergeIsInTheBranch({ place, root, intent, head }): Promise<boolean>;
/// ```
pub(crate) async fn the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    head: &str,
) -> Result<bool, MergeRefusal> {
    if is_ancestor_awaiting(place, root, intent.new_oid.as_str(), head).await? {
        return Ok(true);
    }
    let second: String = format!("{}^2", intent.new_oid);
    let found: Option<String> = match resolve_commit_awaiting(place, root, second.as_str()).await {
        Ok(found) => found,
        Err(error) => {
            return Err(MergeRefusal {
                error,
                began: false,
            });
        }
    };
    let Some(second_parent) = found else {
        return Ok(false);
    };
    return is_ancestor_awaiting(place, root, second_parent.as_str(), head).await;
}

/// What:
///  Whether the merge's work is in the branch and its record may go,
///  including any carried uncommitted bytes and parked conflict answers.
/// Why:
///  A branch holding the second parent alone does not hold work carried outside the commit,
///  and dropping that record would lose the person's bytes.
pub(crate) async fn the_merge_is_in_the_branch_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    head: &str,
) -> Result<bool, MergeRefusal> {
    if is_ancestor_awaiting(place, root, intent.new_oid.as_str(), head).await? {
        return Ok(true);
    }
    // A parked conflict holds answers that are in no commit of the branch, so only its own commit counts.
    if intent.conflict_paths.is_some() {
        return Ok(false);
    }
    if !the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(place, root, intent, head)
        .await?
    {
        return Ok(false);
    }
    let Some(capture) = intent.carried.as_ref() else {
        return Ok(true);
    };
    return capture_is_in_commit_awaiting(place, root, capture, head).await;
}

/// What:
///  Whether every worktree and index layer a capture holds is the entry of `commit` at that path.
/// Why:
///   Uncommitted edits the merge captured are not in the branch yet,
///  so a merge whose second parent landed before they were committed has work left to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function captureIsInCommit({ place, root, capture, commit }): Promise<boolean>;
/// ```
async fn capture_is_in_commit_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    capture: &crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture,
    commit: &str,
) -> Result<bool, MergeRefusal> {
    let request: GitRequest =
        GitRequest::new(root, &["ls-tree", "-r", "-z", "--full-tree", commit]);
    let listing: Vec<u8> = match run_git_checked_awaiting(&place.git, &request).await {
        Ok(done) => done.stdout,
        Err(error) => {
            return Err(MergeRefusal {
                error: RecoveryError(error.to_string()),
                began: true,
            });
        }
    };
    let mut by_path: std::collections::HashMap<&[u8], usize> = std::collections::HashMap::new();
    for (at, path) in capture.paths.iter().enumerate() {
        by_path.insert(path.path.as_slice(), at);
    }
    let mut entries: Vec<Option<(Vec<u8>, Vec<u8>)>> = vec![None; capture.paths.len()];
    for field in listing.split(is_zero) {
        let Some(tab) = field.iter().position(is_a_tab) else {
            continue;
        };
        let Some(&at) = by_path.get(&field[tab + 1..]) else {
            continue;
        };
        let mut words = field[..tab].split(is_a_space);
        let Some(mode) = words.next() else { continue };
        let Some(_kind) = words.next() else { continue };
        let Some(oid) = words.next() else { continue };
        entries[at] = Some((mode.to_vec(), oid.to_vec()));
    }
    for (at, captured) in capture.paths.iter().enumerate() {
        let worktree = match captured.worktree.as_ref() {
            Some(file) => Some((file.mode.as_bytes(), file.blob.as_bytes())),
            None => None,
        };
        let index = match captured.index.as_ref() {
            Some(entry) => Some((entry.mode.as_bytes(), entry.oid.as_bytes())),
            None => None,
        };
        for layer in [worktree, index].into_iter().flatten() {
            let Some((mode, oid)) = entries[at].as_ref() else {
                return Ok(false);
            };
            if layer.0 != mode.as_slice() || layer.1 != oid.as_slice() {
                return Ok(false);
            }
        }
    }
    return Ok(true);
}

/// The separator of a `-z` listing.
fn is_zero(byte: &u8) -> bool {
    return *byte == 0;
}

/// The byte between a tree record's words and its path.
fn is_a_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// The byte between a tree record's words.
fn is_a_space(byte: &u8) -> bool {
    return *byte == b' ';
}
