//! What:
//!  What a consumer does with the item it holds:
//! move its claim to `done` or to another state,
//! start the claim's lease again,
//! how long the oldest pending item has waited,
//! keep the last try's answer and time in a failed record,
//! and who a recovery tells about an item it gives up on.
//! Why:
//!  A settlement reaches only the claim it was made for,
//! because the claim's file name carries its generation,
//! so every step here renames one claim file of the record it was given (`work_item_record.rs`),
//! and a recovery reports the item it gives up on through one trait a notice implements.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! settle(workDir, claimed, 'done'); const renewed = renewClaim(workDir, claimed.name, now);
//! interface GivenUpNotice { tell(item: WorkItem): boolean; lastFailureForTheRecord(item: WorkItem): string | undefined; settled(item: WorkItem): void }
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::{
    Stamp,
    stamp_modification_time,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
/// Import the record shape whose last answer the failed record carries.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// Import the one-rename publisher of a rewritten record.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    claim_file_name,
    entries_oldest_first,
    id_of_entry,
    new_generation,
    parse_claim_name,
    state_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  The reason a record written into `failed` carries when no handler supplied one.
/// Why:
///   Every failed record says why it failed and when,
///  even when its try ran out and no tool answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GAVE_UP_REASON = 'the commit service gave up on this record after its last try';
/// ```
pub(crate) const GAVE_UP_REASON: &str =
    "the commit service gave up on this record after its last try";

/// What:
///  The reason a record the service refused to run carries in `failed`.
/// Why:
///   A record whose repository,
///  Git directory,
///  reference or commit does not fit this place is failed for good,
///   and its record says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNACCEPTABLE_REASON = 'the record is not acceptable for this work directory';
/// ```
pub(crate) const UNACCEPTABLE_REASON: &str = "the record is not acceptable for this work directory";

/// What:
///  Move a claimed item to `done` (or to `failed`),
/// after the consumer's result is durable.
/// Why:
///   A crash before this rename leaves the item claimed,
/// and its lease runs out;
/// the work is then done again,
/// so a handler must tolerate a repeat.
/// The rename names the claim's generation,
/// so a holder whose claim was taken over and claimed again by another settles nothing of the other's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rename(join(workDir, 'claimed', claimed.name), join(workDir, 'done', claimed.id))
/// ```
pub fn settle(
    work_dir: &Path,
    claimed: &Claimed,
    state: &str,
) -> Result<(), String> {
    return settle_named(work_dir, claimed.name.as_str(), state);
}

/// What:
///  Write `reason` and the moment into the failed record of `item` as `lastFailure` and `failedAt`,
///  replacing the file's bytes in one rename.
/// Why:
///   A failed record is read after the worktree's notice and the reason beside the queue are gone,
///  so its own bytes must say why the wrapper gave up and when.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameTheLastFailure = (workDir, item, reason) => replaceFileSync(join(workDir, 'failed', item.id()), item.encodeFailed(reason, nowIso()));
/// ```
pub(crate) fn name_the_last_failure(
    work_dir: &Path,
    item: &WorkItem,
    reason: &str,
) -> Result<(), String> {
    // What: the failed record's own name, filed by the item's id.
    // Why:  every state directory files a record under the id its name carries.
    // In TS: `const path = join(workDir, FAILED, item.id());`
    let path: PathBuf = state_directory(work_dir, FAILED).join(item.id());
    // What: the record encoded with the reason and the time in its own fields.
    // Why:  the bytes a reader sees after the move name the last try's answer and how lately it failed.
    // In TS: `const bytes = item.encodeFailed(reason, nowIso());`
    let failed_at: String = now_iso();
    let bytes: String = item.encode_failed(reason, failed_at.as_str());
    // What: whether the rewritten record could be published over the failed one.
    // Why:  a refusal is said by the service and leaves the failed record as it was, still naming no reason.
    // In TS: `const refused = replaceFileSync(path, bytes); if (refused) return refused.message;`
    if let Err(error) = replace_private_file_unsynced(path.as_path(), bytes.as_bytes()) {
        return Err(format!(
            "the reason the record {} failed could not be written into {} ({error})",
            item.id(),
            path.display(),
        ));
    }
    return Ok(());
}

/// What:
///  Who a recovery tells about the items it gives up on,
///  and what it takes back once the record is where nothing reads it again.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The notice that names an abandoned push needs the Git directory and writes a file,
/// and a control stands in for it to see when it is called;
/// a value keeps that step out of the recovery itself.
/// The answer says whether the person was told:
/// a push is not settled while its notice could not be written.
///  A word kept for a later telling outlives the words themselves,
///  because a pass killed between the notice and the move is told again by the next one;
///  it is taken back only here,
///  after the record is in `failed`,
///  so a kill at that instruction costs one file nothing reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GivenUpNotice { tell(givenUp: WorkItem): boolean; lastFailureForTheRecord(givenUp: WorkItem): string | undefined; settled(givenUp: WorkItem): void }
/// ```
pub(crate) trait GivenUpNotice {
    /// Tell the person about `given_up`,
    /// before the record moves to `failed`,
    /// and answer whether the words are where a command will show them.
    fn tell(
        &self,
        given_up: &WorkItem,
    ) -> bool;

    /// What:
    ///  The last try's answer a record moved to `failed` should carry in its own bytes,
    ///  or nothing for a kind that keeps no answer there.
    /// Why:
    ///   The record outlives the worktree's notice and the reason file beside the queue,
    ///  so a reader of `failed` learns what stopped the work from the record itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastFailureForTheRecord(givenUp: WorkItem): string | undefined;
    /// ```
    fn last_failure_for_the_record(
        &self,
        _given_up: &WorkItem,
    ) -> Option<String> {
        // What: no answer for a kind whose notices keep none in the record.
        // Why:  only a relink has a tool answer worth naming in its failed record.
        // In TS: `return undefined;`
        return None;
    }

    /// Take back whatever was kept only for that telling,
    /// after `given_up` reached `failed` and no later pass will tell again.
    ///  Most notices keep nothing,
    /// so the nothing here is the whole answer for them.
    fn settled(
        &self,
        _given_up: &WorkItem,
    ) {
    }
}

/// The step of a recovery that tells nobody about the items it gives up,
/// which is every caller that writes no notice.
pub(crate) struct NoNotice;

impl GivenUpNotice for NoNotice {
    fn tell(
        &self,
        _given_up: &WorkItem,
    ) -> bool {
        return true;
    }
}

/// What:
///  Write the clock reading a record was settled by into its bytes,
///  after the record was moved into `done`.
/// Why:
///   A finished record's file time is the time it was queued,
/// and its age is judged from when its work finished,
///   on the monotonic clock so a wall clock that jumps removes nothing it should not.
///   Both the claim settlement and the direct move of a push record use this one writer.
///  The move comes first:
///  writing puts a new file at the name,
///  and at a name another step has just renamed away (a renewal of the claim,
///  another service that takes the record) it would bring the record back,
///  to be worked on twice.
///  In `done` nobody takes a record any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stampSettled = (path) => { const text = read(path); replace(path, withSettledReading(text, ClaimTime.read())); };
/// ```
pub(crate) fn stamp_a_record_settled_now(path: &Path) {
    let Ok(text) = read_plain_text(path) else {
        return;
    };
    let stamped: String = WorkItem::with_settled_reading(text.as_str(), &ClaimTime::read());
    // A reading that cannot be written leaves the record judged by its file time, which costs it nothing.
    let _stamped: std::io::Result<()> = replace_private_file_unsynced(path, stamped.as_bytes());
}

/// `settle` for the claim file `name`,
/// whose id is the part of the name before the generation.
pub fn settle_named(
    work_dir: &Path,
    name: &str,
    state: &str,
) -> Result<(), String> {
    let id: &str = id_of_entry(name);
    let from: PathBuf = state_directory(work_dir, CLAIMED).join(name);
    let settled: PathBuf = state_directory(work_dir, state).join(id);
    if let Err(error) = std::fs::rename(from.as_path(), settled.as_path()) {
        return Err(format!("moving {id} to {state} failed: {error}"));
    }
    if state == DONE {
        stamp_a_record_settled_now(settled.as_path());
    }
    return Ok(());
}

/// What:
///  Write `reason` into the still-claimed record of `item` as `lastFailure`,
///  so a record that waits for another try keeps the last words it failed with.
/// Why:
///  The recovery rewrites the record when the claim expires,
///  and it reads the answer from the bytes it took out of `claimed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameTheLastFailureInClaim = (workDir, name, item, reason) => replaceFileSync(join(workDir, 'claimed', name), item.encodeWithLastFailure(reason));
/// ```
pub(crate) fn name_the_last_failure_in_claim(
    work_dir: &Path,
    name: &str,
    item: &WorkItem,
    reason: &str,
) -> Result<(), String> {
    let path: PathBuf = state_directory(work_dir, CLAIMED).join(name);
    let bytes: String = item.encode_with_last_failure(Some(reason));
    if let Err(error) = replace_private_file_unsynced(path.as_path(), bytes.as_bytes()) {
        return Err(format!(
            "the reason the record {} failed could not be written into {} ({error})",
            item.id(),
            path.display(),
        ));
    }
    return Ok(());
}

/// What:
///  Write `note` into the still-claimed record of `claimed` before settlement moves it.
/// Why:
///  A finished relink that fetched missing metadata once keeps that fact and the package in its `done` record.
///  The rewrite happens while the record is the claim this process holds,
///  so the move to `done` publishes the note with the record it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameTheNote = (workDir, claimed, note) => replaceFileSync(join(workDir, 'claimed', claimed.name), claimed.item.encodeWithNote(undefined, note));
/// ```
pub(crate) fn name_the_note(
    work_dir: &Path,
    name: &str,
    item: &WorkItem,
    note: &str,
) -> Result<(), String> {
    // What: the claim file that holds the record while this process owns it.
    // Why:  the note must travel with the record into `done`.
    // In TS: `const path = join(workDir, 'claimed', name);`
    let path: PathBuf = state_directory(work_dir, CLAIMED).join(name);
    // What: the record's bytes with the note field added and no failure field.
    // Why:  a done record names what happened rather than why a try failed.
    // In TS: `const bytes = item.encodeWithNote(undefined, note);`
    let bytes: String = item.encode_with_note(None, Some(note));
    // What: whether the record with the note could be published over the claim file.
    // Why:  a refusal is said by the caller and leaves the record as it was.
    // In TS: `if (!replaceFileSync(path, bytes)) return error.message;`
    if let Err(error) = replace_private_file_unsynced(path.as_path(), bytes.as_bytes()) {
        return Err(format!(
            "the note of the record {} could not be written into {} ({error})",
            item.id(),
            path.display(),
        ));
    }
    return Ok(());
}

/// What:
///  Start the lease of the claim file `name` again at `now`,
/// returning its new name;
/// nothing when the claim is no longer in `claimed` under that name or its modification time could not be set.
/// Why:
///   A holder that is still working must not look abandoned:
/// every consumer of a directory that several consumers drain reads the reading in the name as the proof of life.
/// The renewal is a rename of the exact name the holder last wrote,
/// so a claim that was taken over,
/// settled,
/// or taken over and claimed again by someone else is not found and is never brought
///  back or renewed on the other's behalf;
/// and an instance that looked at the old name and means to take it finds nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rename(join(workDir, 'claimed', name), join(workDir, 'claimed', claimFileName(id, token, now)))
/// ```
pub fn renew_claim(
    work_dir: &Path,
    name: &str,
    now: &ClaimTime,
) -> Option<String> {
    return renew_claim_stamped(work_dir, name, now, &stamp_modification_time);
}

/// `renew_claim` with the stamp of the claim's modification time given,
/// so a test can make the stamp fail.
/// A renewal whose stamp failed is no renewal:
/// an older reader would still see the old modification time and take the claim.
pub(crate) fn renew_claim_stamped(
    work_dir: &Path,
    name: &str,
    now: &ClaimTime,
    stamp: Stamp<'_>,
) -> Option<String> {
    let id: &str = id_of_entry(name);
    // A claim by an earlier release has no generation; its renewal gives it one.
    let token: String = match parse_claim_name(name) {
        Some((token, _)) => token.to_owned(),
        None => new_generation().ok()?,
    };
    let renewed: String = claim_file_name(id, token.as_str(), now);
    let directory: PathBuf = state_directory(work_dir, CLAIMED);
    if let Err(error) = stamp(directory.join(name).as_path()) {
        log(format!("the claim {name} could not be renewed: {error}").as_str());
        return None;
    }
    return match std::fs::rename(directory.join(name), directory.join(renewed.as_str())) {
        Ok(()) => Some(renewed),
        Err(_refused) => None,
    };
}

/// What:
///  How long the oldest pending item has waited,
/// or `None` when nothing is pending.
/// Why:
///   The wrapper's one-line notice that no consumer is draining the queue is this age past a bound;
/// a process id in a file would be meaningless across process-id namespaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// now - oldestPending.mtime
/// ```
pub fn oldest_pending_age(
    work_dir: &Path,
    now: SystemTime,
) -> Option<Duration> {
    let pending: Vec<(String, SystemTime)> = entries_oldest_first(work_dir, PENDING);
    let (_name, created) = pending.first()?;
    return Some(now.duration_since(*created).unwrap_or(Duration::ZERO));
}
