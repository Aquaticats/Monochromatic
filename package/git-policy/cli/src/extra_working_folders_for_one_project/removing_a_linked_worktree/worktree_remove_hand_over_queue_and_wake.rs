//! What:
//!  The record one removal queues for the commit service,
//!  and the wake that makes the service of the repository read it.
//! Why:
//!  A record is what outlives the command that wrote it:
//!  the person's command writes it,
//!  wakes the service once,
//!  and returns,
//!  and the record is run later by whichever command arrives next.
//!  A wake that cannot be made is never the removal's failure,
//!  because the record is already durable and the next `git commit` of the repository wakes the same service.
//!  Two records are queued this way:
//!  the delete of a subvolume a removal renamed out of the person's way,
//!  and the removal of a whole worktree Git has to judge itself,
//!  and both carry the shape every reader of a record already parses.
//!  The same file queues the records a service of an earlier release refused for good,
//!  because that is the queue read a second time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const item = worktreeRemovalItem(gitDir, target, registration);
//! await queueTheRemoval(commonDir, item); // one record, however often it runs
//! await wakeTheService(context, gitDir); // the service that reads that queue
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::{
    Route,
    route_from_environment,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::names_a_subvolume_delete;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    RECOVERING,
    entries_oldest_first,
    state_directory,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::find_claim;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::SHA256_HEX_LENGTH;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake;
/// The one step that starts this worktree's service and reports a start that sent no greeting.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HEARTBEAT_SILENCE;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    ANSWER_CEILING,
    HAND_OVER_GREETING_WAIT,
    SHORT_EXTRA_WAIT,
    WITHDRAW_CEILING,
    waiting_notice_after,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::{
    identity_recorded,
    removal_identity_key,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The reference an item of this kind names when what waits for the service is a whole worktree Git removes file by file,
///  and not a subvolume a removal already renamed out of the way.
/// Why:
///   One kind of record carries both because both are the same job:
///  finishing a removal the person's command did not wait for,
///  and the field that names which job it is is the one every reader already keeps.
///  A rename cannot stand in for a worktree Git must judge:
///  Git's own refuse-or-remove of the tracked files it finds is the whole proof of the removal,
///  and a path renamed away first would leave a registration naming nothing.
pub const WORKTREE_REMOVAL_REFERENCE: &str = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::WORKTREE_REMOVAL_REFERENCE;

/// What:
///  The item that names one landed worktree for the commit service to remove with Git,
///  because the subvolume destroy could not stand for its removal here.
/// Why:
///  Git's own removal reads the worktree's tracked files and refuses what it would keep,
///  so it is the step that may not be run twice and may run for minutes on a large tree:
///  the person's command must not wait for it,
///  and the record is what outlives that command.
///  The id is a digest of the path and of the directory identity of the worktree and its registration
///  (on ZFS the dataset's identifier,
///  the inode and the birth time),
///  so two sweeps of one landing write one record even after a write inside the registration,
///  a worktree added again at the same path is a new one with its own identity,
///  and the `oid` field keeps the shape every reader of a record requires.
///  The repository is the repository's own Git directory,
///  which is the one directory the record names that outlives the worktree the merge ran in:
///  a record whose `repository` is no directory is refused by the service,
///  and a merge's worktree can be removed by a later merge.
///  Git is started there,
///  and Git reads a Git directory as the repository it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktreeRemovalItem = ({ gitDir, target, registration }) => ({ kind: 'subvolume-delete', repository: gitDir, gitDir, ref: WORKTREE_REMOVAL_REFERENCE, oid: sha1(pathBytes(target) + '\0' + identity(target, registration)), parent: target, created: now, tries: 0 });
/// ```
pub fn worktree_removal_item(
    git_dir: &Path,
    target: &Path,
    registration: &Path,
) -> WorkItem {
    let named: String = hexadecimal_of_bytes(
        sha1(removal_identity_key(target, registration).as_slice()).as_slice(),
    );
    return WorkItem {
        kind: WorkKind::SubvolumeDelete,
        // The repository's own Git directory, which is the one directory the record names that outlives the worktree the
        //  merge ran in: `is_acceptable` refuses a record whose `repository` is no directory, and Git runs from there.
        repository: git_dir.to_path_buf(),
        git_dir: git_dir.to_path_buf(),
        branch_ref: String::from(WORKTREE_REMOVAL_REFERENCE),
        oid: named,
        parent: target.display().to_string(),
        created: now_iso(),
        // A removal speaks through this service's own transport: no command's settings travel with it, so it carries none.
        tries: 0,
        transport: false,
    };
}

/// What:
///  Wake the commit service of the worktree whose Git directory a record names,
/// saying nothing of its own,
/// as an add wakes it for its trash.
/// Why:
///   A record is read from the queue of the Git directory it names,
///  and one instance reads each queue,
///  so this is the instance that must be told.
///   A wake that cannot be made leaves the record for the next `git commit` of the worktree,
/// which is the command that finishes it,
/// so the delete happening later is not a failure of the removal.
///  No other ordinary command wakes this service:
/// of thirteen run against a record waiting in the queue,
/// only a commit did
/// (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
/// "Which commands wake the service"),
/// and the warning a failed wake prints names both that commit and `git worktree remove`.
///  A control replaces this with its own answer,
/// so no test reaches a service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wakeService({ context, gitDir });
/// ```
pub fn wake_the_service(
    context: &GitContext,
    git_dir: &Path,
) -> Result<(), String> {
    let Some(Route {
        address,
        host,
    }) = route_from_environment(context.real_git.as_path(), git_dir)
    else {
        return Err(String::from(
            "no commit service can be started from this session",
        ));
    };
    if let Some(starting) = host.as_ref()
        && let Err(failure) = start_the_server_of(starting)
    {
        return Err(render(&failure));
    }
    // What: The record is written and the directory renamed before this wake, so the wake waits the hand-over's own greeting
    //       bound and never the commit's start wait.
    // Why:  A person removing a worktree waits for none of what the service does with the record, and the next commit of the
    //       repository wakes the same service (`wait_ceilings.rs`, `HAND_OVER_GREETING_WAIT`).
    let config: ClientConfig = ClientConfig {
        address,
        activation: Activation::for_host(host.as_ref()),
        start_wait: HAND_OVER_GREETING_WAIT,
        heartbeat_silence: HEARTBEAT_SILENCE,
        // What: No process of this program is a unit any more, so nothing watches a manager's answer about one.
        // Why:  The start above waited for the service's greeting itself (`service_server_start_by_the_wrapper.rs`).
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: ANSWER_CEILING,
        withdraw_ceiling: WITHDRAW_CEILING,
        waiting_notice_after: waiting_notice_after(),
        extra_wait: SHORT_EXTRA_WAIT,
        start_ceiling: HAND_OVER_GREETING_WAIT,
    };
    let mut silent: std::io::Sink = std::io::sink();
    return match wake(&config, git_dir, None, &[], &mut silent) {
        Ok(()) => Ok(()),
        Err(failure) => Err(render(&failure)),
    };
}

/// What:
///  Who is told that a deletion record waits for the service.
/// Why:
///   A removal's wake is one function bound to the context the command holds,
/// and a closure carrying that binding is a shape this crate's closure rule refuses
///  (`package/git-policy/cli/doc/closure-lint-suppressions.md`:
/// only the standard library's own callables are suppressed),
/// so the state travels in a value and the wake is a method of it.
pub trait ToldOfHandOver {
    /// What:
    ///  Tell the service of `common_dir` that a record waits.
    /// Why:
    ///   A hand-over is never what makes a removal fail,
    /// so the answer is a reason the removal warns about rather than an error it returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// told(commonDir): string | undefined
    /// ```
    fn told(
        &self,
        common_dir: &Path,
    ) -> Result<(), String>;
}

/// The service of the person's session,
/// woken through the context the removal holds.
pub struct ThroughTheService<'a> {
    /// The context whose repository is the session's.
    pub context: &'a GitContext,
}

impl ToldOfHandOver for ThroughTheService<'_> {
    fn told(
        &self,
        common_dir: &Path,
    ) -> Result<(), String> {
        return wake_the_service(self.context, common_dir);
    }
}

/// What:
///  The removals a commit service of an earlier release refused for good,
///  queued once more for this release's service,
///  and the lines that say so.
/// Why:
///  A record of a whole-worktree removal carries the kind `subvolume-delete`,
///  the reference `refs/worktree/cli-git-service/worktree-remove`,
///  and a digest in `oid`,
///  because a record has one shape for every reader
///  (`remove_the_worktree_of`).
///  A service of the release before this one does not look at the reference:
///  it reads `oid` as a subvolume number,
///  answers a failure when the digest does not fit,
///  and settles the record in `failed`,
///  which nothing ever reads again.
///  The landed worktree then stays for ever with nothing said about it,
///  and a record an older service cannot understand must not be lost to it.
///  So a worktree-removal record found refused with no attempt of its own behind it
///  (`tries` is nought,
///  which only a record that never ran a retry has) is marked as tried,
///  queued again,
///  and said out loud on this command,
///  once:
///  the second attempt is marked in the record itself,
///  so a removal Git refuses again is not queued a third time by every later command.
///  Both versions publish a removal under its kind followed by a hyphen.
///  Only those names can reach the content checks,
///  in the same oldest-first order.
///  A record that is not a worktree removal is left exactly as it is,
///  and so is one whose worktree is already gone,
///  and one whose hand-over recorded the worktree's identity:
///  the service of this release reads every record it writes,
///  so a failure of one of those is a decision this release made and already said on the person's next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = requeueRemovalsAnEarlierReleaseRefused(commonDir); // one line per record queued again
/// ```
pub fn requeue_removals_an_earlier_release_refused(common_dir: &Path) -> Vec<String> {
    let mut said: Vec<String> = Vec::new();
    let work: PathBuf = work_directory(common_dir);
    for (id, _queued) in
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::matching_entries_oldest_first(
            work.as_path(),
            FAILED,
            names_a_subvolume_delete,
        )
    {
        let failed: PathBuf = state_directory(work.as_path(), FAILED).join(id.as_str());
        // A record that is not a plain file is one this command cannot read: a named pipe there answers at once instead of
        // waiting for a writer that may never come (`crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text`).
        let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(failed.as_path()) else {
            continue;
        };
        let Ok(item) = WorkItem::decode(text.as_str()) else {
            continue;
        };
        if item.kind != WorkKind::SubvolumeDelete
            || item.branch_ref != WORKTREE_REMOVAL_REFERENCE
            || item.tries != 0
        {
            continue;
        }
        let target: PathBuf = PathBuf::from(item.parent.as_str());
        if !target.is_absolute() || !target.exists() {
            continue;
        }
        // Only a record an earlier release wrote is a candidate: the hand-over of this release writes the identity of the
        // worktree beside the registration, and its service reads every record it wrote, so a failure of one of its own is
        // a decision and not a misunderstanding.
        let Ok(registration) = registered_worktree(common_dir, target.as_path()) else {
            continue;
        };
        if identity_recorded(registration.admin.as_path()).is_some() {
            continue;
        }
        // The record is queued with one attempt behind it, so a removal Git refuses again is not queued by every later
        // command: the attempt count travels with the record into whatever state it settles in.
        let again: WorkItem = WorkItem {
            tries: 1,
            transport: false,
            ..item.clone()
        };
        let pending: PathBuf = state_directory(work.as_path(), PENDING);
        if crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(pending.as_path())
            .is_err()
        {
            continue;
        }
        if write_private_file_unsynced(
            pending.join(id.as_str()).as_path(),
            again.encode().as_bytes(),
        )
        .is_err()
        {
            continue;
        }
        let _removed = std::fs::remove_file(failed.as_path());
        said.push(format!(
            "monochromatic-git-policy-cli: the removal of the worktree {}, which a merge handed over, was recorded as failed and the worktree is still there, so it is queued once more; a service that keeps it again names it and says why.",
            target.display()
        ));
    }
    return said;
}

/// The path of a pending record,
/// for the words that name it.
pub fn pending_record_path(
    common_dir: &Path,
    inventory: &WorkItem,
) -> PathBuf {
    return state_directory(work_directory(common_dir).as_path(), PENDING).join(inventory.id());
}

#[cfg(test)]
thread_local! {
    /// How many removal records this thread read in the hand-over's lookup.
    static REMOVAL_RECORDS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What:
///  The count of removal records this thread has read since the last reading.
/// Why:
///  A control proves that a lookup compares the names in the queue before reading any record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeRemovalRecordReads() // clears and returns the counter
/// ```
#[cfg(test)]
pub(crate) fn take_removal_record_reads() -> usize {
    return REMOVAL_RECORDS_READ.with(std::cell::Cell::take);
}

/// What:
///  The record one removal at `path` holds when it decodes as a work item,
///  or nothing.
/// Why:
///  A queue entry of another shape is no record this lookup may answer with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removalRecordAt(path) { try { return WorkItem.decode(readPlainText(path)); } catch { return undefined; } }
/// ```
fn removal_record_at(path: &Path) -> Option<WorkItem> {
    let text: String = read_plain_text(path).ok()?;
    #[cfg(test)]
    REMOVAL_RECORDS_READ.with(|reads| return reads.set(reads.get() + 1));
    return WorkItem::decode(text.as_str()).ok();
}

/// What:
///  Whether two worktree removal records name the same worktree.
/// Why:
///  The object name is the worktree's own identity:
///  the path and directory identity for an ordinary worktree,
///  and the clone binding digest for a managed clone,
///  while the parent names the path they share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameWorktree = (a, b) => a.kind === 'subvolume-delete' && a.ref === WORKTREE_REMOVAL_REFERENCE && b.ref === WORKTREE_REMOVAL_REFERENCE && a.parent === b.parent && a.oid === b.oid;
/// ```
fn same_worktree_removal(
    found: &WorkItem,
    wanted: &WorkItem,
) -> bool {
    return found.kind == WorkKind::SubvolumeDelete
        && found.branch_ref == WORKTREE_REMOVAL_REFERENCE
        && wanted.branch_ref == WORKTREE_REMOVAL_REFERENCE
        && found.parent == wanted.parent
        && found.oid == wanted.oid;
}

/// What:
///  The record of this very worktree's removal the queue already holds while it waits,
///  is being done or is done,
///  or nothing.
/// Why:
///  A second sweep of one worktree must not record the same removal again,
///  while a new worktree made at the same path has another identity and gets its own record.
///  A finished record counts only when the folder it names is gone;
///  waiting and claimed records always count.
///  An older managed clone record carries its hand-over time in its name,
///  so the states are also matched by the worktree's own object name and parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function existingRemovalOf(workDir, item) { /* pending, done, claim, then older names by identity */ }
/// ```
pub(crate) fn existing_removal_of_this_worktree(
    work_dir: &Path,
    item: &WorkItem,
) -> Option<WorkItem> {
    let folder_stands: bool = Path::new(item.parent.as_str()).exists();
    // A finished record counts only when the folder it names is gone; waiting and claimed ones always count.
    let mut states_to_check: Vec<&str> = vec![PENDING];
    if !folder_stands {
        states_to_check.push(DONE);
    }
    for state in states_to_check {
        let path: PathBuf = state_directory(work_dir, state).join(item.id());
        if path.is_file()
            && let Some(found) = removal_record_at(path.as_path())
        {
            return Some(found);
        }
    }
    if let Some(claim) = find_claim(work_dir, item.id().as_str())
        && let Some(found) = removal_record_at(claim.as_path())
    {
        return Some(found);
    }
    // The object name stands in every record's file name, so only matching names are opened.
    let prefix: String = format!("{}-{}-", WorkKind::SubvolumeDelete.name(), item.oid);
    for state in [PENDING, CLAIMED, RECOVERING] {
        for (name, _written) in entries_oldest_first(work_dir, state) {
            if !names_a_subvolume_delete(name.as_str()) || !name.starts_with(prefix.as_str()) {
                continue;
            }
            let path: PathBuf = state_directory(work_dir, state).join(name.as_str());
            let Some(found) = removal_record_at(path.as_path()) else {
                continue;
            };
            if same_worktree_removal(&found, item) {
                return Some(found);
            }
        }
    }
    // Older clone records put the hand-over time in their suffix, so only their object name finds them.
    if !folder_stands
        && item.branch_ref == WORKTREE_REMOVAL_REFERENCE
        && item.oid.len() == SHA256_HEX_LENGTH
    {
        if let Ok(listing) = std::fs::read_dir(state_directory(work_dir, DONE)) {
            for entry in listing.flatten() {
                let name = entry.file_name();
                let Some(text) = name.to_str() else {
                    continue;
                };
                if !text.starts_with(prefix.as_str()) {
                    continue;
                }
                if let Some(found) = removal_record_at(entry.path().as_path())
                    && same_worktree_removal(&found, item)
                {
                    return Some(found);
                }
            }
        }
    }
    return None;
}
