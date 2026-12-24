//! What:
//!  Telling a copy nobody wrote into from one that somebody did,
//!  by the written space ZFS counted for it when it was made.
//! Why:
//!  OpenZFS writes a new clone's root block when the origin snapshot's write log header is not clean,
//!  so `written@<snapshot>` of a fresh copy need not be zero
//!  (`package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md`).
//!  The value is read once before anybody can mount the copy and kept beside the add's other records,
//!  with the time it was read.
//!  A settle that finds the same value after the copy was unmounted destroys it at once.
//!  ZFS raises the value on its own too,
//!  when a mount frees files that were removed while a program held them open at the snapshot,
//!  so a higher value only asks the next question:
//!  did any entry's change time move since the copy was made?
//!  A settle that finds none destroys the copy with no second copy to compare.
//!  Any other answer goes the way of the frozen proof,
//!  which compares,
//!  and the add's timing record says why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordTheWrittenSpaceOfANewClone(pool, home, slot, record);
//! const answer = unmountACloneNobodyWroteInto(place, record); // 'untouched' | 'prove-it' | 'held'
//! ```

use super::add_proof_fresh_clone::sync_the_folder;
use super::add_proof_objects::TheProofPlace;
use super::add_proof_when_a_clone_was_made::{
    When,
    read_when_now,
    why_change_times_cannot_say,
};
use super::add_proof_writes_after_the_comparison::{
    LateChange,
    WritesAfterTheComparison,
};
use super::add_proof_unmount::{
    AddedCloneUnmount,
    a_mount_is_asked_for,
    cancel_a_pending_mount,
    unmount_a_recorded_clone,
};
use super::add_proof_unmounted_clone::{
    mount_the_clone_at_its_slot,
    refuse_a_slot_that_holds_other_entries,
    the_clone_is_mounted,
    the_clone_stands,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::clone_written_name;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
    note,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::io::Write as _;
use std::path::{
    Path,
    PathBuf,
};

/// The most bytes the record of a new copy's written space may take:
/// seven short lines,
/// each a key and a number,
/// a nonce or a boot identity.
const CLONE_WRITTEN_LIMIT: u64 = 1024;

/// The add timing record's note saying why a copy had to be compared.
pub(crate) const COMPARE_REASON_NOTE: &str = "zfsCompareReason";

/// The hold-step word a guest control names to write into the copy after the read while it is mounted
/// and before its unmount.
const HOLD_BEFORE_THE_UNMOUNT_STEP: &str = "untouched-before-unmount";

/// The hold-step word a guest control names to stop a settle between the unmount and the last read.
const HOLD_AFTER_THE_UNMOUNT_STEP: &str = "untouched-unmounted";

/// What:
///  The one question a settle puts to the pool.
///  A `trait` is an interface:
///  the live device answers it,
///  and a test answers it without a pool.
/// Why:
///  The value counts only after the pool closed its open transaction group,
///  so the sync and the read are one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ReadsWrittenSpace { writtenAfterASync(pool: string, clone: string, snapshot: string): bigint }
/// ```
pub(crate) trait ReadsWrittenSpace {
    /// Sync the pool,
    /// then answer the space the clone references that its origin snapshot does not.
    fn written_after_a_sync(
        &self,
        pool: &str,
        clone: &str,
        snapshot: &str,
    ) -> Result<u64, String>;
}

impl ReadsWrittenSpace for OpenedDevice {
    fn written_after_a_sync(
        &self,
        pool: &str,
        clone: &str,
        snapshot: &str,
    ) -> Result<u64, String> {
        self.sync_pool(pool)?;
        return self.written_since(clone, snapshot);
    }
}

/// Say one line at once on standard error,
/// while the add still runs.
fn say(line: &str) {
    let mut error: std::io::Stderr = std::io::stderr();
    let _written: std::io::Result<()> =
        error.write_all(format!("monochromatic-git-policy-cli: {line}\n").as_bytes());
}

/// The lines that name one add and one copy,
/// which the record must hold word for word to count.
fn the_copy_a_record_is_about(record: &BindingRecord) -> Option<String> {
    let (Some(guid), Some(txg)) = (record.clone_guid, record.clone_createtxg) else {
        return None;
    };
    return Some(format!(
        "nonce={}\ncloneGuid={}\ncloneCreatetxg={txg}\nwritten=",
        record.nonce.as_str(),
        guid.file_name()
    ));
}

/// What:
///  Read the written space of a copy that was just made and keep it with the copy's identity.
/// Why:
///  Nobody can have mounted the copy yet,
///  so whatever it holds now is what ZFS itself wrote,
///  and a later read of the same value proves nobody wrote since.
///
/// # Errors
/// The record names no copy,
/// the pool cannot answer,
/// or the record cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordTheWrittenSpaceOfANewClone(pool, home, slot, record): void
/// ```
pub(crate) fn record_the_written_space_of_a_new_clone(
    pool: &dyn ReadsWrittenSpace,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<(), String> {
    let Some(copy) = the_copy_a_record_is_about(record) else {
        return Err(String::from("the record names no clone identity"));
    };
    let written: u64 = pool.written_after_a_sync(
        record.pool.as_str(),
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
    )?;
    // The clocks are read after the pool's sync and before anybody can mount the copy, so every entry it
    // inherited is older and every change made in it is not. A machine that cannot say them leaves the lines
    // out, and the value alone then decides.
    let when: String = match read_when_now() {
        Some(now) => format!(
            "boot={}\nrealtime={}\nsinceBoot={}\n",
            now.boot, now.realtime, now.since_boot
        ),
        None => String::new(),
    };
    let path: PathBuf = home.join(clone_written_name(slot));
    if let Err(error) = replace_private_file(
        path.as_path(),
        format!("{copy}{written}\n{when}").as_bytes(),
    ) {
        return Err(format!("{} cannot be written ({error})", path.display()));
    }
    return Ok(());
}

/// What:
///  [`record_the_written_space_of_a_new_clone`] over one add's own steps,
///  right after the clone was made.
/// Why:
///  Only there is it certain that nobody can have mounted the clone yet.
///  A clone a later step finds standing keeps the record a killed add wrote,
///  or has none,
///  and the frozen proof then decides.
///  A record that cannot be written is said and does not stop the add.
pub(crate) fn record_what_the_new_clone_counts_as_written(
    steps: &Steps<'_>,
    record: &BindingRecord,
) {
    steps.stops.after("clone-made");
    if let Err(reason) = record_the_written_space_of_a_new_clone(
        steps.device,
        steps.home_path,
        steps.route.slot.as_str(),
        record,
    ) {
        steps.out.borrow_mut().push(format!(
            "monochromatic-git-policy-cli: what the new clone counts as written could not be recorded ({reason}), so throwing it away unused would compare it first\n"
        ));
    }
}

/// What:
///  The lines the record holds for this add's copy,
///  after the words naming the add and the copy,
///  or `None` when no record says so.
/// Why:
///  An add of an earlier release,
///  a kill before the record was written,
///  a damaged record and a record of another copy all answer `None`,
///  and the frozen proof then decides.
fn what_the_record_holds(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Option<String> {
    let copy: String = the_copy_a_record_is_about(record)?;
    let path: PathBuf = home.join(clone_written_name(slot));
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), CLONE_WRITTEN_LIMIT) {
        Ok(found) => found,
        Err(ReadRefusal::Missing) => return None,
        Err(refusal) => {
            say(format!("{} cannot be read ({refusal:?})", path.display()).as_str());
            return None;
        }
    };
    let text: &str = std::str::from_utf8(bytes.as_slice()).ok()?;
    // Every line ends with a newline, so a record cut short never reads a shorter number as a whole one.
    let held: &str = text.strip_prefix(copy.as_str())?;
    if !held.ends_with('\n') {
        return None;
    }
    return Some(String::from(held));
}

/// What:
///  The written space this add's copy had when it was made,
///  or `None` when no record says so.
/// Why:
///  A value read later is compared with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenSpaceWhenMade(home, slot, record): bigint | undefined
/// ```
pub(crate) fn written_space_when_made(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Option<u64> {
    let held: String = what_the_record_holds(home, slot, record)?;
    let (number, _when) = held.split_once('\n')?;
    return number.parse().ok();
}

/// The number after `key=` on the line that starts with it.
fn number_on_the_line(
    held: &str,
    key: &str,
) -> Option<i128> {
    return held
        .lines()
        .find_map(|line| return line.strip_prefix(key))
        .and_then(|number| return number.parse().ok());
}

/// What:
///  The clocks read when this add's copy was made,
///  or `None` when the record holds none,
///  as one an earlier release wrote does.
/// Why:
///  Change times are compared with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whenTheCopyWasMade(home, slot, record): When | undefined
/// ```
pub(crate) fn when_the_copy_was_made(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Option<When> {
    let held: String = what_the_record_holds(home, slot, record)?;
    let boot: &str = held
        .lines()
        .find_map(|line| return line.strip_prefix("boot="))?;
    return Some(When {
        boot: String::from(boot),
        realtime: number_on_the_line(held.as_str(), "realtime=")?,
        since_boot: number_on_the_line(held.as_str(), "sinceBoot=")?,
    });
}

/// What:
///  Whether the copy still counts the written space it had when it was made.
///  A read that fails is said and answers no.
/// Why:
///  Only the very same value proves nobody wrote:
///  every change to a file rewrites its metadata in new space.
pub(crate) fn the_copy_holds_what_it_was_made_with(
    pool: &dyn ReadsWrittenSpace,
    slot: &str,
    record: &BindingRecord,
    made_with: u64,
) -> bool {
    return match pool.written_after_a_sync(
        record.pool.as_str(),
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
    ) {
        Ok(now) if now == made_with => true,
        Ok(now) => {
            say(format!(
                "the first copy for `{slot}` counts {now} bytes as written and counted {made_with} when it was made, so something wrote into it. It is compared with what the add recorded before anything is thrown away, which reads every file's facts and takes longer the larger the checkout is"
            )
            .as_str());
            false
        }
        Err(reason) => {
            say(format!(
                "the pool cannot say what was written into the first copy for `{slot}` ({reason}). It is compared with what the add recorded before anything is thrown away, which reads every file's facts and takes longer the larger the checkout is"
            )
            .as_str());
            false
        }
    };
}

/// What:
///  What asking about an untouched copy came to.
/// Why:
///  A settle destroys at once,
///  proves the tree first,
///  or takes the way for a copy another mount namespace holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AsItWasMade = 'untouched' | 'prove-it' | 'held-by-another-namespace';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AsItWasMade {
    /// The copy is unmounted and nobody wrote into it,
    /// so it may be destroyed.
    Untouched,
    /// Nothing proves the copy untouched,
    /// so the frozen proof decides.
    ProveIt,
    /// Another mount namespace keeps the copy mounted.
    HeldByAnotherNamespace,
}

/// Wait at one step when a guest control names it.
fn hold_at(step: &str) -> Result<(), StepRefusal> {
    let stops: Stops = Stops::from_environment().map_err(StepRefusal::refused)?;
    return stops.hold(step).map_err(StepRefusal::refused);
}

/// Why a copy is compared after all,
/// said to the person and written in the add's timing record.
fn compare_after_all(
    slot: &str,
    reason: &str,
) -> AsItWasMade {
    note(COMPARE_REASON_NOTE, reason);
    say(format!(
        "the first copy for `{slot}` is not thrown away at once: {reason}. It is compared with what the add recorded before anything is thrown away, which reads every file's facts and takes longer the larger the checkout is"
    )
    .as_str());
    return AsItWasMade::ProveIt;
}

/// The written space the copy counts now,
/// or the sentence saying why the pool cannot say.
fn written_now(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
) -> Result<u64, String> {
    return place
        .device
        .written_after_a_sync(
            record.pool.as_str(),
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
        )
        .map_err(|reason| {
            return format!("the pool cannot say what was written into the copy ({reason})");
        });
}

/// What:
///  Walk the mounted copy for an entry changed since it was made,
///  and answer the watch the walk left on its folders when there is none.
/// Why:
///  The written space rose,
///  and ZFS raises it too for files nobody can see.
///  The watch holds every change made while the walk runs and until the unmount.
///
/// # Errors
/// The sentence saying why the change times cannot show the copy untouched.
fn no_entry_changed_since_it_was_made(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
) -> Result<WritesAfterTheComparison, String> {
    let Some(made) = when_the_copy_was_made(place.home, place.slot, record) else {
        return Err(String::from(
            "the copy counts more written space than when it was made, and its record does not say when that was",
        ));
    };
    let Some(now) = read_when_now() else {
        return Err(String::from("the computer's clocks cannot be read"));
    };
    if let Some(reason) = why_change_times_cannot_say(&made, &now) {
        return Err(String::from(reason));
    }
    // The clock is the change times' own, so its whole seconds and nanoseconds compare with theirs.
    let (Ok(seconds), Ok(nanoseconds)) = (
        i64::try_from(made.realtime / 1_000_000_000),
        i64::try_from(made.realtime % 1_000_000_000),
    ) else {
        return Err(String::from(
            "the recorded time of the copy is out of range",
        ));
    };
    let entered: bool = begin_step("zfsProofChangeTimes");
    let walked: Result<(WritesAfterTheComparison, Option<Vec<u8>>), String> =
        WritesAfterTheComparison::watch_every_folder_reading_change_times(
            place.destination,
            (seconds, nanoseconds),
        );
    end_step(entered);
    let (watch, changed) = walked?;
    return match changed {
        None => Ok(watch),
        Some(path) if path.is_empty() => Err(String::from(
            "the copy's own folder was changed since the copy was made",
        )),
        Some(path) => Err(format!(
            "`{}` was changed since the copy was made",
            String::from_utf8_lossy(path.as_slice())
        )),
    };
}

/// The read and unmount behind [`unmount_a_clone_nobody_wrote_into`],
/// apart so its timing step ends on every return.
fn ask_and_unmount(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
    made_with: u64,
) -> Result<(AsItWasMade, Vec<String>), StepRefusal> {
    let mut mounted: bool =
        the_clone_is_mounted(place.destination, record).map_err(StepRefusal::refused)?;
    let mut lines: Vec<String> = Vec::new();
    // A kill after the add asked for the mount leaves a request the root handler answers on its own, at any
    // moment. Waiting for that mount first leaves nothing to race the destroy.
    if !mounted
        && a_mount_is_asked_for(place.device, record.clone_dataset.as_str())
            .map_err(StepRefusal::refused)?
    {
        if mount_the_clone_at_its_slot(place.device, record, place.slot, place.destination).is_err()
        {
            // The proof asks for the mount again and says what stands in the way.
            note(
                COMPARE_REASON_NOTE,
                "the mount the add asked for did not happen",
            );
            return Ok((AsItWasMade::ProveIt, lines));
        }
        mounted = true;
    }
    if !mounted && refuse_a_slot_that_holds_other_entries(place.destination, record).is_err() {
        // The proof mounts the copy and names what stands in the slot's folder.
        note(
            COMPARE_REASON_NOTE,
            "the slot's folder holds entries while the copy is not mounted",
        );
        return Ok((AsItWasMade::ProveIt, lines));
    }
    // A killed settle left this copy unmounted, and its change times can only be read where it is mounted.
    if !mounted
        && written_now(place, record) != Ok(made_with)
        && mount_the_clone_at_its_slot(place.device, record, place.slot, place.destination).is_ok()
    {
        mounted = true;
    }
    // What the copy has to count after its unmount, and the watch a walk of its change times left.
    let mut counted: u64 = made_with;
    let mut watched: Option<WritesAfterTheComparison> = None;
    if mounted {
        // Pages written through `mmap` move their file's times and take their space only once written out.
        if let Err(reason) = sync_the_folder(place.destination) {
            return Ok((compare_after_all(place.slot, reason.as_str()), lines));
        }
        // A read while mounted only spares a touched copy an unmount and a mount. It proves nothing by itself:
        // a writer may stand.
        match written_now(place, record) {
            Ok(now) => counted = now,
            Err(reason) => return Ok((compare_after_all(place.slot, reason.as_str()), lines)),
        }
        if counted != made_with {
            match no_entry_changed_since_it_was_made(place, record) {
                Ok(watch) => watched = Some(watch),
                Err(reason) => return Ok((compare_after_all(place.slot, reason.as_str()), lines)),
            }
        }
        hold_at(HOLD_BEFORE_THE_UNMOUNT_STEP)?;
        let (answer, unmount_lines) =
            unmount_a_recorded_clone(place.common_dir, place.destination, record, place.device)?;
        lines = unmount_lines;
        if answer == AddedCloneUnmount::HeldByAnotherNamespace {
            return Ok((AsItWasMade::HeldByAnotherNamespace, lines));
        }
    }
    hold_at(HOLD_AFTER_THE_UNMOUNT_STEP)?;
    // A write after the walk had passed its entry, one through a mapping included, takes space of its own.
    match written_now(place, record) {
        Ok(now) if now == counted => {}
        Ok(now) => {
            let reason: String = format!(
                "the written space of the copy moved from {counted} to {now} bytes while it was being thrown away"
            );
            return Ok((compare_after_all(place.slot, reason.as_str()), lines));
        }
        Err(reason) => return Ok((compare_after_all(place.slot, reason.as_str()), lines)),
    }
    if let Some(watch) = watched {
        let late: Option<LateChange> = watch
            .what_changed_since_it_was_armed()
            .map_err(StepRefusal::refused)?;
        if let Some(change) = late {
            let path: String = match change.path {
                Some(path) => String::from_utf8_lossy(path.as_slice()).into_owned(),
                None => String::from("the copy's own folder"),
            };
            let reason: String =
                format!("`{path}` was changed while the copy's change times were read");
            return Ok((compare_after_all(place.slot, reason.as_str()), lines));
        }
    }
    // A timer's snapshot of a copy nobody wrote into holds nothing of anybody's, and would answer the destroy
    // with busy. A refusal here is only said: the destroy that follows names what stands in the way.
    if let Some(createtxg) = record.clone_createtxg
        && let Err(reason) = place
            .device
            .destroy_the_clones_own_snapshots(record.clone_dataset.as_str(), createtxg)
    {
        say(reason.as_str());
    }
    return Ok((AsItWasMade::Untouched, lines));
}

/// What:
///  Unmount the copy and say whether nobody wrote into it since it was made.
/// Why:
///  After a real unmount no writer is left and every page is on disk,
///  so the same written space proves the copy untouched,
///  however many files it holds.
///  A copy that ZFS itself wrote into counts more,
///  and its change times then answer.
///  A copy that the add has filled and a copy somebody wrote into hold entries changed since.
///
/// # Errors
/// The mount table or the copy's properties cannot be read,
/// or the handler refuses the unmount for another reason than a holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unmountACloneNobodyWroteInto(place, record): [AsItWasMade, string[]]
/// ```
pub(crate) fn unmount_a_clone_nobody_wrote_into(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
) -> Result<(AsItWasMade, Vec<String>), StepRefusal> {
    if record.clone_guid.is_none()
        || !the_clone_stands(place.device, record).map_err(StepRefusal::refused)?
    {
        return Ok((AsItWasMade::ProveIt, Vec::new()));
    }
    let Some(made_with) = written_space_when_made(place.home, place.slot, record) else {
        let reason: String = format!(
            "no record says what the first copy for `{}` counted as written when it was made",
            place.slot
        );
        return Ok((compare_after_all(place.slot, reason.as_str()), Vec::new()));
    };
    let entered: bool = begin_step("zfsProofUntouched");
    let asked: Result<(AsItWasMade, Vec<String>), StepRefusal> =
        ask_and_unmount(place, record, made_with);
    end_step(entered);
    return asked;
}

/// What:
///  [`unmount_a_clone_nobody_wrote_into`] over one add's own steps,
///  keeping the unmount's lines with the add's others.
/// Why:
///  The retry settle and the fallback ask the same question.
///
/// # Errors
/// The same refusals.
pub(crate) fn unmount_the_added_clone_if_nobody_wrote_into_it(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<AsItWasMade, StepRefusal> {
    let place: TheProofPlace<'_> = TheProofPlace {
        common_dir: steps.route.common_dir.as_path(),
        home: steps.home_path,
        slot: steps.route.slot.as_str(),
        destination: steps.route.destination.as_path(),
        device: steps.device,
    };
    let (made, lines): (AsItWasMade, Vec<String>) =
        unmount_a_clone_nobody_wrote_into(place, record)?;
    for line in lines {
        steps.out.borrow_mut().push(line);
    }
    return Ok(made);
}

/// What:
///  Whether the settle of a copy whose worktree is gone needs no proof of its tree:
///  the copy is mounted neither at its slot nor at the private proof slot
///  and still counts what it was made with.
/// Why:
///  Such a copy needs no private slot,
///  mount or comparison.
///  A copy a killed settle left mounted,
///  and a private slot folder it left behind,
///  go to the proof,
///  which puts them away.
///
/// # Errors
/// The mount table cannot be read,
/// or a pending mount request cannot be cancelled.
pub(crate) fn a_gone_clone_needs_no_proof(
    device: &OpenedDevice,
    home: &Path,
    record: &BindingRecord,
    private_slot: &str,
) -> Result<bool, String> {
    let (Some(slot_path), Some(slot)) = (record.slot_path(), record.slot_name()) else {
        return Ok(false);
    };
    let private_at: PathBuf = slot_path.with_file_name(private_slot);
    if std::fs::symlink_metadata(private_at.as_path()).is_ok() {
        return Ok(false);
    }
    let Some(made_with) = written_space_when_made(home, slot.as_str(), record) else {
        return Ok(false);
    };
    for place in [slot_path.as_path(), private_at.as_path()] {
        if the_clone_is_mounted(place, record)? {
            return Ok(false);
        }
    }
    // The request the add made outlives its worktree. There is no folder left to mount at, so it is
    // replaced, and the handler keeps its hands off the copy.
    cancel_a_pending_mount(device, record.clone_dataset.as_str())?;
    return Ok(the_copy_holds_what_it_was_made_with(
        device,
        slot.as_str(),
        record,
        made_with,
    ));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_untouched_clone_tests.rs"]
mod tests;
