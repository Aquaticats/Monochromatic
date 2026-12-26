//! What:
//!  What every one of the add's steps is given and what each answers with:
//!  the fixed facts one add's steps share,
//!  the refusal a step stops with,
//!  and the one write that persists a phase of the record.
//! Why:
//!  `add_route_steps.rs` runs the steps and would go over the file-size limit carrying these too,
//!  and every step file takes the same facts and answers with the same refusal,
//!  so these stand below the steps rather than inside one of them.
//!  Nothing here reads the pool or a folder:
//!  the facts are the ones the runner proved,
//!  and the write is the record's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Steps = { route; names; source; plan; context; home; device; arguments; realGit; overlay; quiet; stops; out };
//! ```

use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::{
    AddNames,
    Stops,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
/// What:
///  Bring in the wait an add lends the unmount and the destroy.
/// Why:
///  [`Steps::waiting`] answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheWaitAnAddLends } from './addZfsOwnDestroy';
/// ```
use super::add_zfs_own_destroy::TheWaitAnAddLends;
/// What:
///  Bring in the removal's wait for a holder.
/// Why:
///  The add waits under the same limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheWaitForAHolderToLeave } from './waitingForAHolderToLeave';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

/// What:
///  The fixed facts one add's steps share.
/// Why:
///  Every step names the same slot,
///  records and device,
///  so one value carries them and no step recomputes one.
pub struct Steps<'a> {
    /// The gate's facts.
    pub route: &'a crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts,
    /// The names chosen before the first write.
    pub names: &'a AddNames,
    /// The proven clean source.
    pub source: &'a SnapshotSource,
    /// The add's plan.
    pub plan: &'a AddPlan,
    /// The repository's Git context.
    pub context: &'a GitContext,
    /// The wrapper's record home,
    /// open.
    pub home: &'a std::fs::File,
    /// The record home's path.
    pub home_path: &'a Path,
    /// The pool's device,
    /// opened behind the gate.
    pub device: &'a OpenedDevice,
    /// The checkout dataset's GUID.
    pub checkout_guid: DatasetGuid,
    /// The pool's GUID.
    pub pool_guid: DatasetGuid,
    /// The person's arguments.
    pub arguments: &'a [OsString],
    /// The real Git.
    pub real_git: &'a Path,
    /// The variables every Git child receives.
    pub overlay: &'a [(OsString, OsString)],
    /// Whether the person asked for no lines.
    pub quiet: bool,
    /// The test-only switch that ends a control run at one step.
    pub stops: &'a Stops,
    /// The lines the add prints for the person.
    pub out: std::cell::RefCell<Vec<String>>,
    /// The one while this add waits for whatever holds a copy it is throwing away.
    /// It begins at the first block,
    /// so a holder that leaves and comes back cannot make it longer.
    pub(crate) holder_wait: TheWaitForAHolderToLeave,
}

impl Steps<'_> {
    /// What:
    ///  This add's wait with its slot's name,
    ///  as the unmount and the destroy take it.
    ///  `TheWaitAnAddLends<'_>` borrows both from `self`.
    /// Why:
    ///  Both asks print the slot in the line that says the add waits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waiting() { return { wait: this.holderWait, slot: this.route.slot }; }
    /// ```
    pub(crate) fn waiting(&self) -> TheWaitAnAddLends<'_> {
        return TheWaitAnAddLends {
            wait: &self.holder_wait,
            slot: self.route.slot.as_str(),
        };
    }
}

/// What:
///  Why one step stopped without finishing.
/// Why:
///  A step's refusal and Git's own status are different answers:
///  a refusal changes nothing and keeps the records,
///  and a Git failure keeps its status so a script reads the same one.
#[derive(Debug)]
pub struct StepRefusal {
    /// The words the person reads.
    pub message: String,
    /// The exit status this add ends with.
    pub code: i32,
    /// Whether the frozen proof was what refused the clone.
    pub(crate) proof: bool,
}

impl StepRefusal {
    /// A refusal of the add's own.
    pub fn refused(message: String) -> StepRefusal {
        return StepRefusal {
            message,
            code: REFUSED_EXIT_CODE,
            proof: false,
        };
    }

    /// A refusal the frozen proof made,
    /// which the add settles and retries while attempts remain.
    pub(crate) fn proof(message: String) -> StepRefusal {
        return StepRefusal {
            message,
            code: REFUSED_EXIT_CODE,
            proof: true,
        };
    }

    /// A Git run that ended unsuccessfully,
    /// keeping Git's own status.
    pub fn git(code: i32) -> StepRefusal {
        return StepRefusal {
            message: String::new(),
            code,
            proof: false,
        };
    }
}

/// What:
///  Say once per add,
///  in one short line ending with a line break,
///  that the worktree is made anyway the older way,
///  and put the details in the journal and the timing record.
/// Why:
///  A person reads one short line about what was tried and that the worktree is made anyway;
///  the full refusal words and the snapshot's name are for the record and a verbose journal,
///  and a later fallback in the same add must not print a second line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayFallingBackToTheOlderWay(steps: Steps, reason: string, detail: string): void;
/// ```
pub(crate) fn say_falling_back_to_the_older_way(
    steps: &Steps<'_>,
    reason: &str,
    detail: &str,
) {
    let mut already_said: bool = false;
    for line in steps.out.borrow().iter() {
        if line.contains("the older way:") {
            already_said = true;
            break;
        }
    }
    if !already_said {
        steps.out.borrow_mut().push(format!(
            "monochromatic-git-policy-cli: {reason}; the worktree is made anyway, the older way: the capture is taken before the snapshot\n"
        ));
    }
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
        "originSnapshotMount",
        detail,
    );
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::note(
        "zfsOriginSnapshotFallback",
        detail,
    );
}

/// What:
///  Whether the pool said a named clone or snapshot does not exist.
/// Why:
///  Below phase `mounted`,
///  a recorded clone or snapshot the pool says does not exist is one not made yet,
///  so the moment between a destroy and the record's next write is read as that.
pub(crate) fn the_pool_says_the_object_is_not_there(reason: &str) -> bool {
    return reason.contains("ENOENT") || reason.contains("No such file or directory");
}

/// What:
///  What a person does with a worktree that is whole,
///  whose add was killed before it wrote so into its record.
/// Why:
///  Its files stand in the clone that hangs on the snapshot,
///  so whoever removes the snapshot destroys them,
///  and a Git command run inside the worktree finishes the record and keeps every file.
///  After a restart of the computer the clone is not mounted,
///  and a Git command would find an empty folder,
///  so the mount is named first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWayToFinishAWholeWorktree(steps: Steps, record: BindingRecord, mounted: boolean): string;
/// ```
pub(super) fn the_way_to_finish_a_whole_worktree(
    steps: &Steps<'_>,
    record: &BindingRecord,
    mounted: bool,
) -> String {
    let slot: &Path = steps.route.destination.as_path();
    let quoted_slot: String = shell_quote(slot.as_os_str().as_bytes());
    let inside: String = format!(
        "run a Git command inside it, as in `git -C {quoted_slot} status`, which finishes the record and keeps every file"
    );
    let ways: String = if mounted {
        inside
    } else {
        let quoted_clone: String = shell_quote(record.clone_dataset.as_bytes());
        format!(
            "its files stand in `{}`, which is not mounted: mount it as root with `mount --types zfs --options nosuid,nodev -- {quoted_clone} {quoted_slot}`, then {inside}",
            record.clone_dataset
        )
    };
    return format!(
        "the worktree {} is already whole and only its record is unfinished, so this add changed nothing. Do not remove the snapshot {}: the worktree's files hang on it. Ways forward: {ways}",
        slot.display(),
        record.origin_snapshot
    );
}

/// What:
///  Persist one phase of the record and flush it.
/// Why:
///  Every write of this record is flushed,
///  because a later command must not have to rediscover a fact the pool already committed.
pub fn write_the_record(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<(), StepRefusal> {
    if let Err(error) = write_binding(steps.home, &steps.route.slot, record) {
        return Err(StepRefusal::refused(format!(
            "the add's record cannot be written ({error}); the claim, the slot and the registration stand, and running the add again resumes them"
        )));
    }
    return Ok(());
}
