//! What:
//!  Setting a refused clone aside instead of looking through it while a person waits:
//!  unmounting it,
//!  keeping its records for the commit service,
//!  pointing it away from the worktree,
//!  and giving the add new names for its next clone.
//! Why:
//!  A clone the frozen proof refused is thrown away,
//!  and whether anybody wrote into it has to be known first.
//!  Where the pool cannot say that at once,
//!  the only way is to read every entry,
//!  which a person waited 18 and 45 minutes for (issue 7310).
//!  The commit service reads them later,
//!  one clone at a time,
//!  and keeps and names what somebody wrote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (await setTheCloneAside(steps, record) === 'set-aside') giveTheAddNewNames(steps, record);
//! askForTheSetAsideClones(steps, record); // once the worktree stands
//! ```

/// Import the request to the commit service.
/// What:
///  `ask_the_commit_service` writes one queue record and wakes the service.
/// Why:
///  The service looks through the clone without waiting for the next commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askTheCommitService } from './add_ask_the_commit_service';
/// ```
use super::add_ask_the_commit_service::ask_the_commit_service;
/// Import the line said at once.
/// What:
///  `say` writes one line to standard error.
/// Why:
///  A person waiting reads that their add goes on and what happens to the first copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from './add_proof_clone_written_record';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_clone_written_record::say;
/// Import the handing over of a second copy that will not go.
/// What:
///  A comparison killed earlier may have left a second clone of the same origin snapshot.
/// Why:
///  It is removed,
///  or left to the service,
///  before the records move away from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handOverASecondCloneThatWillNotGo } from './add_proof_left_over_comparison_clone';
/// ```
use super::add_proof_left_over_comparison_clone::{
    AnUnansweredHandler,
    hand_over_a_second_clone_that_will_not_go,
};
/// Import the unmount through the root handler.
/// What:
///  `unmount_the_added_clone` unmounts the recorded clone,
///  `cancel_a_pending_mount` takes back a mount that was asked for and not made,
///  and `AddedCloneUnmount` says whether another mount namespace kept it.
/// Why:
///  A clone set aside must be mounted nowhere and stay so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unmountTheAddedClone, cancelAPendingMount } from './add_proof_unmount';
/// ```
use super::add_proof_mount_request_back::cancel_a_pending_mount;
use super::add_proof_unmount::{
    AddedCloneUnmount,
    unmount_the_added_clone,
};
/// Import the questions about a clone that may not be mounted.
/// What:
///  Whether it stands,
///  whether it is mounted at the slot,
///  and the refusal of a slot folder that holds what the add did not leave.
/// Why:
///  A file of a person in the slot's own folder must not be filled over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theCloneStands, theCloneIsMounted, refuseASlotThatHoldsOtherEntries } from './add_proof_unmounted_clone';
/// ```
use super::add_proof_unmounted_clone::{
    refuse_a_slot_that_holds_other_entries,
    the_clone_is_mounted,
    the_clone_stands,
};
/// Import the reader that cannot wait and the largest a record of an add may be.
/// What:
///  `read_plain_file` reads a plain file up to a bound and refuses a pipe,
///  and `CHANGES_RECORD_LIMIT` is the bound of the largest record.
/// Why:
///  The records moved to the service are read once each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile } from './plain_file';
/// import { CHANGES_RECORD_LIMIT } from './add_proof_origin_records';
/// ```
use super::add_proof_origin_records::CHANGES_RECORD_LIMIT;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// Import the steps of one add and their refusal.
/// What:
///  `Steps` is what every step of the add reads,
///  and `StepRefusal` why a step stopped.
/// Why:
///  The setting aside is a step of the settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Steps, StepRefusal } from './add_route_steps_facts_and_refusal';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
/// Import the names of the records of one slot.
/// What:
///  Each function answers the file name one record has under a name.
/// Why:
///  The records move from the slot's name to the clone's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as recordNames from './add_capture_store';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    clone_written_name,
    kept_path_name,
    left_out_changes_name,
    restore_changes_name,
    settle_name,
};
/// Import the name of the fill's proof record.
/// What:
///  `fill_tree_name` answers `<name>.fill-tree`.
/// Why:
///  The service's proof reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fillTreeName } from './add_fill_tree_store';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name;
/// Import the words every clone's origin snapshot is named with.
/// What:
///  `ORIGIN_SNAPSHOT_PREFIX` starts the name,
///  and random digits end it.
/// Why:
///  The next attempt takes another origin snapshot while the first clone keeps its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ORIGIN_SNAPSHOT_PREFIX } from './add_route_plan';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::ORIGIN_SNAPSHOT_PREFIX;
/// Import the random digits.
/// What:
///  `RequestNonce::fresh` answers 32 random hexadecimal digits.
/// Why:
///  A new snapshot and a new clone need names nothing has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nonce = randomBytes(16).toString('hex');
/// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone,
///  and `Phase` how far it got.
/// Why:
///  A copy of it goes with the clone,
///  and the add's own starts over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type BindingRecord, Phase } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
/// Import where the records of a given-up clone are kept.
/// What:
///  `given_up_folder` answers the folder of them all,
///  `given_up_key` the name one clone's records take,
///  and `given_up_clones` lists them.
/// Why:
///  The service looks there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { givenUpFolder, givenUpKey } from './given_up_clone_records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
    given_up_clones,
    given_up_folder,
    given_up_key,
};
/// Import the binding's file name.
/// What:
///  `binding_name` answers `<name>.binding`.
/// Why:
///  The copy of the binding takes the clone's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bindingName } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_name;
/// Import the writers of private files and folders.
/// What:
///  A folder the account alone may use,
///  and a write that stands whole or not at all.
/// Why:
///  The service trusts only records the account alone wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createPrivateDirectoryAll, replacePrivateFile } from './private-storage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
/// Import the standard path type.
/// What:
///  `PathBuf` is an owned path.
/// Why:
///  Records are copied from one folder to another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// The queue's reference for looking through a clone an add gave up.
const GIVEN_UP_CLONE_REFERENCE: &str = "refs/worktree/cli-git-service/given-up-clone";

/// How many digits of fresh random text end a new clone's name after the slot's.
const CLONE_NAME_DIGITS: usize = 12;

/// What:
///  What setting a clone aside came to.
///  An `enum` is one of several shapes,
///  like a TypeScript union.
/// Why:
///  A clone another mount namespace keeps mounted cannot be set aside,
///  and a clone that no longer stands needs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AsideEnd = 'set-aside' | 'held' | 'no-clone-stands';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AsideEnd {
    /// The clone is unmounted and its records are the service's.
    SetAside,
    /// Something keeps the clone mounted:
    /// another mount namespace,
    /// or a process that stays busy after the wait.
    Held,
    /// No clone of this add stands on the pool.
    NoCloneStands,
}

/// What:
///  Unmount the clone the frozen proof refused,
///  keep its records under the clone's own name,
///  and point its slot property away from the worktree.
///  `?` returns a refusal at once.
/// Why:
///  The add then goes on without one entry of the clone read.
///  The records are written before the property,
///  so a clone that is pointed away always has records.
///
/// # Errors
/// The slot's folder holds what the add did not leave while the clone is not mounted,
/// the root handler refuses the unmount,
/// or a record or the property cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function setTheCloneAside(steps: Steps, record: BindingRecord): Promise<AsideEnd>
/// ```
pub(super) fn set_the_refused_clone_aside(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<AsideEnd, StepRefusal> {
    // `let ... else` returns early when the record names no clone.
    let Some(guid) = record.clone_guid else {
        return Ok(AsideEnd::NoCloneStands);
    };
    // `map_err` turns the refusal's text into the step's refusal.
    if !the_clone_stands(steps.device, record).map_err(StepRefusal::refused)? {
        return Ok(AsideEnd::NoCloneStands);
    }
    // `as_path` and `as_str` lend the owned path and text.
    let destination: &std::path::Path = steps.route.destination.as_path();
    if !the_clone_is_mounted(destination, record).map_err(StepRefusal::refused)? {
        // A file a person put in the slot's own folder stands where the next clone or checkout goes.
        refuse_a_slot_that_holds_other_entries(destination, record)
            .map_err(StepRefusal::refused)?;
        // A request to mount that nobody answered yet would mount the clone at the slot later.
        cancel_a_pending_mount(steps.device, record.clone_dataset.as_str())
            .map_err(StepRefusal::refused)?;
    }
    if unmount_the_added_clone(steps, record)? == AddedCloneUnmount::Held {
        return Ok(AsideEnd::Held);
    }
    // A second copy that will not go is left to the service beside this one.
    let _handed_over: bool = hand_over_a_second_clone_that_will_not_go(
        steps.device,
        record,
        AnUnansweredHandler::LeavesTheCloneToTheService,
    )
    .map_err(StepRefusal::refused)?;
    let key: String = given_up_key(guid);
    keep_the_records_for_the_service(steps, record, key.as_str()).map_err(StepRefusal::refused)?;
    // The handler mounts a clone where its property says: the service's own private place from now on.
    steps
        .device
        .set_clone_slot(record.clone_dataset.as_str(), key.as_str())
        .map_err(StepRefusal::refused)?;
    say(format!(
        "the first copy for `{}` is set aside as `{}` and this add goes on without reading its files; the commit service looks through it later and names anything that was written into it",
        steps.route.slot, record.clone_dataset
    )
    .as_str());
    return Ok(AsideEnd::SetAside);
}

/// What:
///  Copy the records the service's proof reads into the clone's own folder,
///  each under the clone's name,
///  and write the binding last.
///  `PathBuf` is an owned path,
///  and an array of pairs names each record twice:
///  where it is and what it is called there.
/// Why:
///  The service takes up a folder only once it holds a binding.
///
/// # Errors
/// The folder or a record cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function keepTheRecordsForTheService(steps, record, key): Promise<void>
/// ```
fn keep_the_records_for_the_service(
    steps: &Steps<'_>,
    record: &BindingRecord,
    key: &str,
) -> Result<(), String> {
    let folder: PathBuf = given_up_folder(steps.route.common_dir.as_path()).join(key);
    // `if let Err(error)` runs only on failure.
    if let Err(error) = create_private_directory_all(folder.as_path()) {
        return Err(format!(
            "the folder {} for the set-aside clone's records cannot be made ({error})",
            folder.display()
        ));
    }
    let slot: &str = steps.route.slot.as_str();
    // An array of pairs: the record's name under the slot, and under the clone.
    let records: [(String, String); 6] = [
        (fill_tree_name(slot), fill_tree_name(key)),
        (clone_written_name(slot), clone_written_name(key)),
        (settle_name(slot), settle_name(key)),
        (left_out_changes_name(slot), left_out_changes_name(key)),
        (restore_changes_name(slot), restore_changes_name(key)),
        (kept_path_name(slot), kept_path_name(key)),
    ];
    // The loop takes each pair apart into its two names.
    for (from, to) in records {
        // `join` answers the record's whole path, and `match` takes the three answers of a read apart.
        // `read_plain_file` opens without waiting on a pipe put at the name;
        // the bound is the largest any of these records may be.
        let bytes: Vec<u8> = match read_plain_file(
            steps.home_path.join(from.as_str()).as_path(),
            CHANGES_RECORD_LIMIT,
        ) {
            Ok(bytes) => bytes,
            // A record this add never wrote is not copied.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("the record {from} cannot be read ({error})")),
        };
        if let Err(error) = replace_private_file(folder.join(to.as_str()).as_path(), &bytes) {
            return Err(format!("the record {to} cannot be written ({error})"));
        }
    }
    // `encode` answers the record's bytes.
    if let Err(error) = replace_private_file(
        folder.join(binding_name(key)).as_path(),
        record.encode().as_slice(),
    ) {
        return Err(format!(
            "the binding of the set-aside clone cannot be written ({error})"
        ));
    }
    return Ok(());
}

/// What:
///  Start the add's binding over at its registration:
///  no clone,
///  no origin snapshot yet,
///  and new names for both.
///  `&mut` lends the record for changing.
/// Why:
///  The set-aside clone keeps its dataset name and its origin snapshot,
///  because the account may not rename a dataset,
///  and a snapshot with a clone cannot be destroyed.
///
/// # Errors
/// No random digits can be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveTheAddNewNames(slot: string, record: BindingRecord): void
/// ```
pub(super) fn give_the_add_new_names(
    slot: &str,
    record: &mut BindingRecord,
) -> Result<(), String> {
    let nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => return Err(refusal.message()),
    };
    // `rsplit_once` splits at the last `/` into the folder of datasets and the clone's own name.
    let Some((container, _leaf)) = record.clone_dataset.rsplit_once('/') else {
        return Err(format!(
            "the clone dataset `{}` has no container",
            record.clone_dataset
        ));
    };
    // `&nonce.as_str()[..N]` borrows the first N digits.
    let clone_dataset: String = format!(
        "{container}/{slot}-{}",
        &nonce.as_str()[..CLONE_NAME_DIGITS]
    );
    record.origin_snapshot = format!(
        "{}@{ORIGIN_SNAPSHOT_PREFIX}{}",
        record.checkout_dataset,
        nonce.as_str()
    );
    record.clone_dataset = clone_dataset;
    record.phase = Phase::Registered;
    // `None` is the empty variant of an optional value.
    record.settle_reason = None;
    record.clone_guid = None;
    record.clone_createtxg = None;
    record.origin_snapshot_guid = None;
    record.origin_snapshot_createtxg = None;
    record.origin_dataset = None;
    record.origin_dataset_guid = None;
    // `Ok(())` is success with nothing to hand back.
    return Ok(());
}

/// What:
///  Ask the commit service to look through the clones this add set aside,
///  if it set any aside,
///  and say which way it was asked.
///  `record.nonce` is the random number of this add,
///  which every clone it set aside carries in its records.
/// Why:
///  It is asked once the worktree stands,
///  so the look does not read the disk beside the add's own next clone,
///  and the service wakes without the next commit.
///  An add that stopped before that leaves the clone to the upkeep after the next commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askForTheSetAsideClones(steps: Steps, record: BindingRecord): void
/// ```
pub(super) fn ask_for_the_set_aside_clones(
    steps: &Steps<'_>,
    record: &BindingRecord,
) {
    // `into_iter` hands the clones over one by one, `filter` keeps those the arrow function passes,
    // `map` takes each one's dataset name, and `collect` makes an array of them.
    let datasets: Vec<String> = given_up_clones(steps.route.common_dir.as_path())
        .into_iter()
        .filter(|one| return one.record.nonce == record.nonce)
        .map(|one| return format!("`{}`", one.record.clone_dataset))
        .collect();
    if datasets.is_empty() {
        return;
    }
    // `join` puts the separator between the elements.
    let named: String = datasets.join(" and ");
    match ask_the_commit_service(
        steps.route.common_dir.as_path(),
        GIVEN_UP_CLONE_REFERENCE,
        steps.route.slot.as_str(),
        steps.context,
    ) {
        Ok(()) => say(format!(
            "asked the commit service to look through {named}; this add does not wait for it"
        )
        .as_str()),
        Err(reason) => say(format!(
            "{named} is looked through after the next commit, because the commit service could not be woken ({reason})"
        )
        .as_str()),
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_set_the_refused_clone_aside_tests.rs"]
mod tests;
