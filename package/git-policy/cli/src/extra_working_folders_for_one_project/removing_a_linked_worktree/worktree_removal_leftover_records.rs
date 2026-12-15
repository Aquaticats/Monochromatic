//! What:
//!  The durable record that a folder is the leftover of a worktree of this repository,
//!  and the work item that asks the commit service to look at it again.
//! Why:
//!  A failed removal can leave the folder standing after its registration and its pointer are gone.
//!  A later command must know this folder is the wrapper's leftover and not a person's folder beside the worktrees,
//!  so it reads a record this program wrote from the repository's own failed removal record.
//!  The record lives in the work queue because the service that compares the folder runs later,
//!  and a command settles it once per invocation so a folder kept now is looked at again by the next command.
//!  The person's command only writes and queues:
//!  it never reads the folder's files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const item = leftoverWorkItem(commonDir, target); // provenance and queued work in one WorkItem
//! requeueSettledLeftover(commonDir, item);            // one request per wrapper command
//! ```

/// The reference that marks a `subvolume-delete` work item as the cleanup of a kept leftover folder.
/// Why:
///  The queue already carries whole-worktree removals and renamed subvolumes under one kind,
///  and this third reference lets the service route it without a new record format that older releases cannot read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFTOVER_WORKTREE_REFERENCE = 'refs/worktree/cli-git-service/leftover-folder';
/// ```
pub(crate) const LEFTOVER_WORKTREE_REFERENCE: &str =
    "refs/worktree/cli-git-service/leftover-folder";

/// Import the reader that accepts only a plain record file.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the queue record type and its work directory.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
/// Import the queue writer and its answer.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
};
/// Import the queue kind used for a leftover lookup.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
/// Import the queue state names and their directory helper.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    RECOVERING,
    state_directory,
};
/// Import the timestamp and parser that give the folder its age.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::{
    instant_of_iso,
    now_iso,
};
/// Import the hash and hex encoder that name the folder's identity.
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
/// Import device and inode access for the identity.
use std::os::unix::fs::MetadataExt;
/// Import raw path bytes for the identity hash.
use std::os::unix::ffi::OsStrExt;
/// Import owned and borrowed paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the second-based clock for an age.
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  The identity digest of the folder standing at `target`:
///  forty lowercase hexadecimal digits derived from the path,
///  device and inode.
///  `Option<String>` is a digest or nothing when the folder cannot be read.
/// Why:
///  A record names its folder by path,
///  and a path can hold another folder later;
///  the device and inode prove the folder is the one the record was made for.
///  The digest is the item's `oid`,
///  which must be at least forty hexadecimal characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverIdentity(target: string): string | undefined
/// ```
pub(crate) fn leftover_identity(target: &Path) -> Option<String> {
    // What: the metadata the kernel gives the path without following a link.
    // Why: a link is not the folder a removal left.
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = lstatSync(target);
    // ```
    let found = std::fs::symlink_metadata(target).ok()?;
    // What: only a real directory can be the leftover folder.
    // Why: a file, link or device is never one this program removes.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!found.isDirectory()) return undefined;
    // ```
    if !found.is_dir() {
        return None;
    }
    // What: bytes hashed for the identity, starting with a domain word and the path bytes.
    // Why: one folder on one device has one identity, and another path never shares it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.concat([Buffer.from('leftover\0'), Buffer.from(target), u64le(found.dev), u64le(found.ino)]);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"leftover\0");
    bytes.extend_from_slice(target.as_os_str().as_bytes());
    bytes.extend_from_slice(found.dev().to_le_bytes().as_slice());
    bytes.extend_from_slice(found.ino().to_le_bytes().as_slice());
    // What: the digest as lowercase hexadecimal text.
    // Why: a work item's `oid` is written as text and checked for hexadecimal digits.
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(sha1(bytes)).toString('hex');
    // ```
    return Some(hexadecimal_of_bytes(sha1(bytes.as_slice()).as_slice()));
}

/// What:
///  The work item that carries provenance of one leftover folder and asks the service to look at it.
///  `Option<WorkItem>` is the item or nothing when the path is not an absolute folder this program can name.
/// Why:
///  The item is both the on-disk proof of provenance and the queued request,
///  so a later command that finds it in any queue state knows the folder is the wrapper's leftover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverWorkItem(commonDir: string, parentText: string): WorkItem | undefined
/// ```
pub(crate) fn leftover_work_item(
    common_dir: &Path,
    parent_text: &str,
) -> Option<WorkItem> {
    // What: the path the failed removal record already named.
    // Why: the provenance carries the same path and never a second spelling of it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = parentText;
    // ```
    let target: PathBuf = PathBuf::from(parent_text);
    // What: whether the record's path is absolute.
    // Why: a relative path would name another folder in whichever command reads it.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!path.isAbsolute(target)) return undefined;
    // ```
    if !target.is_absolute() {
        return None;
    }
    // What: the identity of the folder now standing there.
    // Why: the service compares it again before removing, and a replaced folder is not this record's.
    // In TS you'd write (pseudocode):
    // ```ts
    // const oid = leftoverIdentity(target); if (oid === undefined) return undefined;
    // ```
    let oid: String = leftover_identity(target.as_path())?;
    // What: the item that queues the lookup and holds the provenance.
    // Why: the same shape every work item has keeps older and newer releases reading the queue alike.
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'subvolume-delete', repository: commonDir, gitDir: commonDir, ref: LEFTOVER_WORKTREE_REFERENCE, oid, parent: parentText, created: nowIso(), tries: 0, transport: false };
    // ```
    return Some(WorkItem {
        kind: WorkKind::SubvolumeDelete,
        repository: common_dir.to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        branch_ref: String::from(LEFTOVER_WORKTREE_REFERENCE),
        oid,
        parent: String::from(parent_text),
        created: now_iso(),
        tries: 0,
        transport: false,
    });
}

/// What:
///  Put a leftover folder's work item in the queue when its id is not queued yet,
///  and answer whether this call added it.
/// Why:
///  A failed removal record is read once,
///  so the provenance record is written before that record goes.
///  A record already in any state is this same folder's proof,
///  and a second write must change nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberLeftover(commonDir: string, item: WorkItem): boolean // throws when the queue cannot be written
/// ```
///
/// # Errors
///
/// The words for a queue directory or pending record that could not be written.
pub(crate) fn remember_leftover(
    common_dir: &Path,
    item: &WorkItem,
) -> Result<bool, String> {
    // What: the queue's answer to the exclusive publish.
    // Why: `Added` means this call wrote the provenance; `Known` means another record already holds it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = enqueue(workDirectory(commonDir), item);
    // ```
    let answer: Enqueued = enqueue(work_directory(common_dir).as_path(), item)?;
    // What: whether this call added the pending record.
    // Why: only an added record is new work for the service to be woken for.
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer === 'added';
    // ```
    return Ok(matches!(answer, Enqueued::Added));
}

/// What:
///  What the queue currently holds for one leftover work item.
/// Why:
///  A wrapper command tells a lookup still waiting for the service from one the service settled,
///  so a kept folder is named once and a removed one is not queued again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftoverState = 'none' | 'queued' | 'done' | 'failed';
/// ```
pub(crate) enum LeftoverState {
    /// No record of this item stands in any state.
    None,
    /// A pending or claimed record waits for the service.
    Queued,
    /// The service settled the lookup as done.
    Done,
    /// The service gave up on the lookup.
    Failed,
}

/// What:
///  The state of `item` in the queue's directories.
/// Why:
///  A wrapper command reads this to decide whether to queue work,
///  wait,
///  or report its answer once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateOfLeftover(commonDir: string, item: WorkItem): LeftoverState
/// ```
pub(crate) fn state_of_leftover(
    common_dir: &Path,
    item: &WorkItem,
) -> LeftoverState {
    // What: the queue's state directory root.
    // Why: every answer is one name below it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workDirectory(commonDir);
    // ```
    let work: PathBuf = work_directory(common_dir);
    if leftover_is_queued(common_dir, item) {
        return LeftoverState::Queued;
    }
    if state_directory(work.as_path(), DONE)
        .join(item.id())
        .is_file()
    {
        return LeftoverState::Done;
    }
    if state_directory(work.as_path(), FAILED)
        .join(item.id())
        .is_file()
    {
        return LeftoverState::Failed;
    }
    return LeftoverState::None;
}

/// What:
///  Whether a record for `item` is already waiting in `pending`,
///  `claimed` or `recovering`.
/// Why:
///  The next command must not queue the same lookup again while the service still has it,
///  and a record in one of those states keeps the service's own turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverIsQueued(commonDir: string, item: WorkItem): boolean
/// ```
fn leftover_is_queued(
    common_dir: &Path,
    item: &WorkItem,
) -> bool {
    // What: the directory the queue keeps its states in.
    // Why: every state lookup is one name below it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workDirectory(commonDir);
    // ```
    let work: PathBuf = work_directory(common_dir);
    // What: the pending record's path.
    // Why: one file with the item's id is the whole question.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existsSync(join(work, 'pending', item.id()))) return true;
    // ```
    if state_directory(work.as_path(), PENDING)
        .join(item.id())
        .is_file()
    {
        return true;
    }
    // What: whether either claim state holds a file whose name begins with the id and a separator.
    // Why: a claim's name carries its generation and lease after the id, so a prefix match finds it.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const state of ['claimed', 'recovering']) { for (const name of readdirSync(join(work, state))) if (name.startsWith(item.id() + '~') || name === item.id()) return true; }
    // ```
    for state in [CLAIMED, RECOVERING] {
        // What: the directory of one claim state.
        // Why: reading it is one listing.
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = join(work, state);
        // ```
        let directory: PathBuf = state_directory(work.as_path(), state);
        // What: the listing of that state's directory.
        // Why: a missing directory is no claim.
        // In TS you'd write (pseudocode):
        // ```ts
        // let names; try { names = readdirSync(directory); } catch { continue; }
        // ```
        let Ok(listing) = std::fs::read_dir(directory) else {
            continue;
        };
        for entry in listing.flatten() {
            // What: one entry's file name.
            // Why: its id part is compared with this item's id.
            // In TS you'd write (pseudocode):
            // ```ts
            // const name = entry.fileName;
            // ```
            let name: String = entry.file_name().to_string_lossy().into_owned();
            // What: whether this entry names the item.
            // Why: an earlier release wrote the id alone, and this release writes id, separator and generation.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (name === id || name.startsWith(id + '~')) return true;
            // ```
            if name == item.id() || name.starts_with(format!("{}~", item.id()).as_str()) {
                return true;
            }
        }
    }
    return false;
}

/// What:
///  Put a settled leftover record back in the queue for the next service round,
///  so a later wrapper command looks at the kept folder again.
///  `bool` says whether this call queued it.
/// Why:
///  A service settles a lookup as done whether it removed the folder or kept it,
///  and a kept folder's files may be removed or become ignored later.
///  One wrapper command asks for one new lookup,
///  never a spin of service rounds on an unchanged folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requeueLeftover(commonDir: string, item: WorkItem): boolean // throws when a settled record cannot be moved
/// ```
///
/// # Errors
///
/// The words for a settled record that could not be removed or a pending one that could not be written.
pub(crate) fn requeue_leftover(
    common_dir: &Path,
    item: &WorkItem,
) -> Result<bool, String> {
    // What: every state directory's path under one work directory.
    // Why: the settled check and the requeue both work on them.
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workDirectory(commonDir);
    // ```
    let work: PathBuf = work_directory(common_dir);
    // What: whether the item is already waiting or running.
    // Why: a command never adds a second copy of a lookup the service already has.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (leftoverIsQueued(commonDir, item)) return false;
    // ```
    if leftover_is_queued(common_dir, item) {
        return Ok(false);
    }
    // What: the settled record paths this id may hold.
    // Why: a settled record blocks `enqueue` until it goes, and it is the old request this one replaces.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const state of ['done', 'failed']) { try { unlinkSync(join(work, state, item.id())); } catch (e) { if (e.code !== 'ENOENT') throw e; } }
    // ```
    for state in [DONE, FAILED] {
        // What: one settled record's path.
        // Why: one file with the item's id holds that state's answer.
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = join(work, state, item.id());
        // ```
        let record: PathBuf = state_directory(work.as_path(), state).join(item.id());
        match std::fs::remove_file(record.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "the settled record {} could not be removed ({error})",
                    record.display()
                ));
            }
        }
    }
    // What: the exclusive publish of the new pending record.
    // Why: two commands of one repository race here, and only the winner queues the lookup.
    // In TS you'd write (pseudocode):
    // ```ts
    // return enqueue(work, item) === 'added';
    // ```
    let answer: Enqueued = enqueue(work.as_path(), item)?;
    return Ok(matches!(answer, Enqueued::Added));
}

/// What:
///  Whether the folder a recorded leftover names is gone,
///  replaced by another object,
///  registered as a worktree again,
///  or still the recorded folder.
///  `LeftoverStanding` tells the command which case it met.
/// Why:
///  A record whose target is gone is a removal that finished and can be taken;
///  one whose target is another folder or has a pointer again is not that leftover,
///  and its record must not cause a removal;
///  only the recorded folder with no pointer is still what the record proves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftoverStanding = 'gone' | 'not-this-folder' | 'still-leftover';
/// ```
pub(crate) enum LeftoverStanding {
    /// No directory stands at the path.
    Gone,
    /// Another object stands there,
    /// has a pointer,
    /// or the repository registers it.
    NotThisFolder,
    /// The recorded folder still stands with no pointer and no registration.
    StillLeftover,
}

/// What:
///  What currently stands at a leftover record's path,
///  judged from the path,
///  its pointer and the repository's registrations.
/// Why:
///  A wrapper command uses one reading to decide whether to show a removed notice,
///  drop a record whose folder is gone,
///  drop a record for another folder,
///  or queue another lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standingOfLeftover(commonDir: string, item: WorkItem): LeftoverStanding
/// ```
pub(crate) fn standing_of_leftover(
    common_dir: &Path,
    item: &WorkItem,
) -> LeftoverStanding {
    // What: the path the record names.
    // Why: every question below asks about that path.
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = item.parent;
    // ```
    let target: PathBuf = PathBuf::from(item.parent.as_str());
    // What: the metadata of the path without following a link.
    // Why: a missing path is a finished removal, and a link or file is no leftover folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // let found; try { found = lstatSync(target); } catch { return 'gone'; }
    // ```
    let found = match std::fs::symlink_metadata(target.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return LeftoverStanding::Gone;
        }
        Err(_unreadable) => return LeftoverStanding::NotThisFolder,
    };
    // What: whether the path is still a real directory.
    // Why: this program removes only a folder that is a directory.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!found.isDirectory()) return 'not-this-folder';
    // ```
    if !found.is_dir() {
        return LeftoverStanding::NotThisFolder;
    }
    // What: whether the record's identity digest still matches the folder.
    // Why: a folder a person made at the same path later is a different object and never this record's.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (leftoverIdentity(target) !== item.oid) return 'not-this-folder';
    // ```
    if leftover_identity(target.as_path()).as_deref() != Some(item.oid.as_str()) {
        return LeftoverStanding::NotThisFolder;
    }
    // What: whether a `.git` entry stands at the folder's top.
    // Why: a pointer proves the repository may serve a worktree there, so it is not a leftover.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existsSync(join(target, '.git'))) return 'not-this-folder';
    // ```
    if std::fs::symlink_metadata(target.join(".git").as_path()).is_ok() {
        return LeftoverStanding::NotThisFolder;
    }
    // What: whether the repository still registers a worktree at the path.
    // Why: a registration is the repository's own statement that the folder is not a leftover,
    //      even when the folder's own pointer went missing.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (registeredWorktree(commonDir, target).ok || aRegistrationNames(commonDir, target)) return 'not-this-folder';
    // ```
    if crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree(
        common_dir,
        target.as_path(),
    )
    .is_ok()
        || crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::a_registration_names(
            common_dir,
            target.as_path(),
        )
    {
        return LeftoverStanding::NotThisFolder;
    }
    return LeftoverStanding::StillLeftover;
}

/// What:
///  The age of a leftover folder from the moment its provenance record was written.
///  `Option<Duration>` is the age or nothing when the timestamp cannot be read.
/// Why:
///  The process walk judges a hidden process by how long ago the folder was made,
///  and the record is the folder's own durable timestamp,
///  outside any snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ageFromRecord(item: WorkItem): Duration | undefined
/// ```
pub(crate) fn age_from_record(item: &WorkItem) -> Option<Duration> {
    let created: SystemTime = instant_of_iso(item.created.as_str())?;
    return SystemTime::now().duration_since(created).ok();
}

/// What:
///  The state directories a settled leftover record may hold.
/// Why:
///  A wrapper command looks at the service's settled answers and queues each still-standing leftover again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLED_STATES = ['done', 'failed'];
/// ```
const SETTLED_STATES: &[&str] = &[DONE, FAILED];

/// What:
///  Put every still-standing leftover folder back in the queue for the next service round,
///  remove the settled records of folders that are gone or are no longer the recorded folder,
///  and answer whether this command queued or still has work the service must be woken for.
/// Why:
///  The service compares a leftover folder once and settles its answer;
///  the next wrapper command must look at a kept folder again,
///  and must stop looking at one that is gone.
///  A record a killed command left pending or claimed is woken for so the service finishes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requeueLeftoversForACommand(commonDir: string): boolean
/// ```
pub(crate) fn requeue_leftovers_for_a_command(common_dir: &Path) -> bool {
    // What: the queue root that holds every lookup state.
    // Why: every record read below is one entry of it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workDirectory(commonDir);
    // ```
    let work: PathBuf = work_directory(common_dir);
    // What: whether this command put any lookup back in the queue or found one still waiting.
    // Why: the caller wakes the service once when that is so.
    // In TS you'd write (pseudocode):
    // ```ts
    // let queued = false;
    // ```
    let mut queued: bool = false;
    // What: the live states a killed command may leave a lookup in.
    // Why: a pending or claimed lookup still owes a wake so the service finishes it.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const state of ['pending', 'claimed', 'recovering']) { ... }
    // ```
    for state in [PENDING, CLAIMED, RECOVERING] {
        let directory: PathBuf = state_directory(work.as_path(), state);
        let Ok(listing) = std::fs::read_dir(directory.as_path()) else {
            continue;
        };
        for entry in listing.flatten() {
            let Ok(text) = read_plain_text(entry.path().as_path()) else {
                continue;
            };
            let Ok(item) = WorkItem::decode(text.as_str()) else {
                continue;
            };
            if item.kind != WorkKind::SubvolumeDelete
                || item.branch_ref != LEFTOVER_WORKTREE_REFERENCE
            {
                continue;
            }
            match standing_of_leftover(common_dir, &item) {
                LeftoverStanding::StillLeftover => queued = true,
                LeftoverStanding::Gone | LeftoverStanding::NotThisFolder => {
                    if state == PENDING {
                        let _removed: Result<(), std::io::Error> =
                            std::fs::remove_file(entry.path().as_path());
                    }
                }
            }
        }
    }
    for state in SETTLED_STATES {
        let directory: PathBuf = state_directory(work.as_path(), state);
        let Ok(listing) = std::fs::read_dir(directory.as_path()) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = Vec::new();
        for entry in listing.flatten() {
            paths.push(entry.path());
        }
        paths.sort();
        for path in paths {
            let Ok(text) = read_plain_text(path.as_path()) else {
                continue;
            };
            let Ok(item) = WorkItem::decode(text.as_str()) else {
                continue;
            };
            if item.kind != WorkKind::SubvolumeDelete
                || item.branch_ref != LEFTOVER_WORKTREE_REFERENCE
            {
                continue;
            }
            match standing_of_leftover(common_dir, &item) {
                LeftoverStanding::StillLeftover => {
                    if requeue_leftover(common_dir, &item).unwrap_or(false) {
                        queued = true;
                    }
                }
                LeftoverStanding::Gone | LeftoverStanding::NotThisFolder => {
                    let _removed: Result<(), std::io::Error> = std::fs::remove_file(path.as_path());
                }
            }
        }
    }
    return queued;
}

/// Controls of the command's provenance and requeue steps.
#[cfg(test)]
#[path = "worktree_removal_leftover_command_tests.rs"]
mod command_tests;
