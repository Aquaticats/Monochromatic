//! What:
//!  The release answers to [`super::clone_facts_reads::CloneFactsReads`]:
//!  this machine's slot readings,
//!  mount table,
//!  paths,
//!  managed Git lock,
//!  destruction plan,
//!  pool reads,
//!  origin mark,
//!  all-namespace scan and the caller's own session.
//! Why:
//!  `doctor`'s report is the one reader of these facts a person meets,
//!  so the requests it makes are the route's own typed ones and never a `zfs` or a `zpool` program:
//!  every raw request passes the compatibility gate the moment the device is opened,
//!  and one open serves the whole clone's group
//!  (`doc/decision/cli-git-zfs-runtime-layout-checker.md`,
//!  "A missing device ... disables raw requests,
//!  reads included").
//!  The gate's refusal is a read nobody made,
//!  so it becomes the fact's unreadable answer with the gate's own sentence
//!  and never a pass on an empty pool.
//!  The reads themselves are the modules that own them:
//!  step 12's slot read,
//!  step 13's lock proof,
//!  the removal's pool and plan readers,
//!  and step 15's mark read,
//!  so a rule is not restated here.
//!  Two facts are not reads of this machine at all:
//!  which holders the caller's own session keeps,
//!  answered from the kernel's own session numbers,
//!  and whether this build offers a forced removal whose waits are measured,
//!  which no build does yet,
//!  so the answer stays `false` until the round that measures them changes it beside its constants.
//!  The holder scan is read once per clone from root's scan file beside the receipt,
//!  which names the namespaces and tasks a person can look at,
//!  and an absent,
//!  unreadable or older file is said as that and never as no holder.
//!  The pool's own reader answers one dataset's identity with a sentence and no error number,
//!  so a clone or a snapshot the pool no longer holds reads here as unreadable rather than as absent,
//!  and a report says "nobody proved it" where a closer reader could say "it is gone".
//!  The staging binds are read from a second sample of the mount table
//!  (`fs_mount_options`),
//!  so a mount made between that sample and the slot's own reading shows in one and not the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reads = new LiveCloneFactsReads();
//! const facts = gatherCloneFacts({ commonDir, slot, slotPath, cache, callerTask: process.pid }, reads);
//! ```

/// The two answers this machine gives a clone's facts without a pool.
use super::clone_facts_live_answers::{
    the_state_of_a_path,
    the_tasks_in_the_callers_session,
};
/// The two shapes the gatherer's pool reads take of one gated device.
use super::clone_facts_live_pool::{
    ThePoolBehindTheGate,
    ThePoolsGuids,
};
/// Every read one clone's facts come from,
/// and the request they answer.
use super::clone_facts_reads::{
    CloneFactsIdentity,
    CloneFactsReads,
    CloneFactsRequest,
};
/// One object's accounting fields.
use super::clone_retention_checks::{
    AccountingFacts,
    LOGICAL_REFERENCED_PROPERTY,
    REFERENCED_PROPERTY,
    USED_PROPERTY,
    WRITTEN_PROPERTY,
};
/// What stands at the destruction plan's own file name.
use super::removal_plan_checks::PlanFileReading;
/// What stands at one path.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::PathState;
/// What a read of one object answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::{
    Reading,
    reading_of,
};
/// This process's mount table,
/// read by the file that owns its grammar and its bound.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::the_mount_rows_on_this_machine;
/// The path one registration's `gitdir` file names,
/// read by the folder that owns the record.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_gitdir::{
    ARegistrationsGitdir,
    the_gitdir_a_registration_names,
};
/// The path one clone's destruction plan is filed at.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
/// The managed Git lock's state.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
    Classification,
    classify_the_managed_lock,
};
/// One dataset's or snapshot's accounting fields,
/// as the pool's reply spells them.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::value_of;
/// One dataset's identity and property reply,
/// read behind the compatibility gate,
/// and one step of a parent's listing,
/// which step 15's mark read takes.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ReadFailure;
/// The pool's own GUID for one dataset.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// The holders one all-namespace scan found,
/// as the folder that owns that read reports them.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::holder_report::TheHoldersOfOneClone;
/// The reader of root's scan file beside the receipt.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
/// The holders the root scan file answers with.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_gathering_holders::the_holders_the_root_scan_file_answers;
/// The request nonce a standing removal carries,
/// when one stands.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
/// Read the same configured timeouts as the operation the diagnostic describes.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::{
    TimeoutWindow,
    the_release_wait,
    the_stop_wait,
};
/// The reader of an existing destruction plan.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
/// The snapshots and bookmarks one clone holds.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveInventory;
/// The pool behind the gate,
/// and the reads one removal's lineage proof makes.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
    whole_inventory,
};
/// One slot's readings,
/// and the live pair its own reader takes.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::reading_the_live_state_of_one_clone_slot::slot_state_live_read::{
    read_the_slot_on_this_machine,
    the_mounts_on_this_machine,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::SlotReadings;
/// The state of one origin snapshot's deferred-destroy mark.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::origin_mark::{
    OriginMark,
    origin_mark,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Why one pool read could not be made:
///  the gate refused it,
///  or the device could not be opened.
/// Why:
///  A database of the machine's own devices answers through several structures,
///  so the pool is opened once for one clone's group and the reason it failed
///  travels with the reader rather than being asked again for each fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = new LiveCloneFactsReads();  // the pool opens here, behind the gate, and never again
/// ```
pub struct LiveCloneFactsReads {
    /// This machine's pool,
    /// read behind the gate,
    /// or the sentence that says why it could not be read.
    pool: Result<LiveRemovalReads, String>,
}

impl LiveCloneFactsReads {
    /// The reader of this machine,
    /// whose pool is opened and gated once.
    pub fn open() -> LiveCloneFactsReads {
        return LiveCloneFactsReads {
            pool: LiveRemovalReads::open(),
        };
    }

    /// The pool,
    /// or the gate's own sentence as the reason a fact is unproved.
    fn the_pool(&self) -> Result<&LiveRemovalReads, String> {
        return match &self.pool {
            Ok(pool) => Ok(pool),
            Err(why) => Err(why.clone()),
        };
    }
}

impl CloneFactsReads for LiveCloneFactsReads {
    fn slot_readings(
        &self,
        request: &CloneFactsRequest,
    ) -> SlotReadings {
        return read_the_slot_on_this_machine(
            request.common_dir.as_path(),
            request.slot.as_str(),
            request.slot_path.as_path(),
        );
    }

    fn mount_rows(&self) -> Vec<crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts>{
        // A table nobody read lists no mount, so no staging bind is named from
        // it; the state line's own reading of the same table answers unknown
        // where the table could not be read at all.
        return the_mount_rows_on_this_machine();
    }

    fn path_state(
        &self,
        path: &Path,
    ) -> PathState {
        return the_state_of_a_path(path);
    }

    fn registration_gitdir(
        &self,
        registration: &Path,
    ) -> Reading<PathBuf> {
        return match the_gitdir_a_registration_names(registration) {
            ARegistrationsGitdir::Named(named) => Reading::Read(named),
            ARegistrationsGitdir::NoFile => Reading::Missing {
                why: format!(
                    "{} holds no file of that name",
                    registration.join("gitdir").display()
                ),
            },
            ARegistrationsGitdir::Unreadable {
                why,
            } => Reading::Unreadable {
                why,
            },
        };
    }

    fn lock_classification(
        &self,
        request: &CloneFactsRequest,
    ) -> Classification {
        let mounts = the_mounts_on_this_machine();
        return classify_the_managed_lock(
            request.common_dir.as_path(),
            request.slot.as_str(),
            request.slot_path.as_path(),
            &mounts,
            &ThePoolsGuids {
                pool: &self.pool,
            },
        );
    }

    fn plan_reading(
        &self,
        request: &CloneFactsRequest,
        clone_guid: DatasetGuid,
    ) -> PlanFileReading {
        let path: PathBuf =
            plans_folder(request.common_dir.as_path()).join(clone_guid.file_name().as_str());
        return match read_an_existing_plan(request.common_dir.as_path(), clone_guid) {
            Ok(None) => PlanFileReading::NoPlan,
            Ok(Some(plan)) => PlanFileReading::Standing {
                path,
                plan: Box::new(plan),
            },
            Err(refusal) => PlanFileReading::Unreadable {
                reason: refusal.message(path.as_path()),
                path,
            },
        };
    }

    fn clone_identity(
        &self,
        clone: &str,
    ) -> Reading<CloneFactsIdentity> {
        let pool: &LiveRemovalReads = match self.the_pool() {
            Ok(read) => read,
            Err(why) => {
                return Reading::Unreadable {
                    why,
                };
            }
        };
        return match pool.identity(clone) {
            Ok(held) => match DatasetGuid::parse(held.stats.dds_guid.to_string().as_str()) {
                Ok(guid) => Reading::Read(CloneFactsIdentity {
                    guid,
                    createtxg: held.stats.dds_creation_txg,
                }),
                Err(refusal) => Reading::Unreadable {
                    why: format!(
                        "the pool reported no GUID this route can name for `{clone}` ({refusal:?}), so no plan or snapshot inventory can be named for it"
                    ),
                },
            },
            Err(why) => Reading::Unreadable {
                why,
            },
        };
    }

    fn inventory(
        &self,
        clone: &str,
        clone_guid: DatasetGuid,
    ) -> Reading<LiveInventory> {
        let pool: &LiveRemovalReads = match self.the_pool() {
            Ok(read) => read,
            Err(why) => {
                return Reading::Unreadable {
                    why,
                };
            }
        };
        let inventory = match whole_inventory(pool, clone, clone_guid) {
            Ok(inventory) => inventory,
            Err(said) => {
                return reading_of(Err(ReadFailure {
                    said,
                    errno: None,
                }));
            }
        };
        return reading_of(Ok(inventory));
    }

    fn origin_mark(
        &self,
        origin_snapshot: &str,
    ) -> Reading<OriginMark> {
        let pool: &LiveRemovalReads = match self.the_pool() {
            Ok(read) => read,
            Err(why) => {
                return Reading::Unreadable {
                    why,
                };
            }
        };
        let reader: ThePoolBehindTheGate<'_> = ThePoolBehindTheGate {
            pool,
        };
        // Step 15's own read keeps a snapshot it cannot read as the mark's
        // unreadable answer, and the sentence it carries says which read
        // refused, so no absence and no mark is restated here.
        return Reading::Read(origin_mark(&reader, origin_snapshot));
    }

    fn accounting(
        &self,
        object: &str,
    ) -> Reading<AccountingFacts> {
        let pool: &LiveRemovalReads = match self.the_pool() {
            Ok(read) => read,
            Err(why) => {
                return Reading::Unreadable {
                    why,
                };
            }
        };
        return match pool.identity(object) {
            Ok(held) => Reading::Read(AccountingFacts {
                object: String::from(object),
                used: value_of(&held.properties, USED_PROPERTY),
                referenced: value_of(&held.properties, REFERENCED_PROPERTY),
                logical_referenced: value_of(&held.properties, LOGICAL_REFERENCED_PROPERTY),
                written: value_of(&held.properties, WRITTEN_PROPERTY),
            }),
            Err(why) => Reading::Unreadable {
                why,
            },
        };
    }

    fn holder_scan(
        &self,
        clone: &str,
        clone_guid: DatasetGuid,
        last_request: Option<&RequestNonce>,
    ) -> Result<TheHoldersOfOneClone, String> {
        // What: the holders root's scan file filed for this clone, read through the proved file reader.
        // Why:  the report names what root found across every namespace and says plainly when its file is absent,
        //  unreadable or older.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return theHoldersTheRootScanFileAnswers(ScanFile.live(), clone, cloneGuid, lastRequest);
        // ```
        return the_holders_the_root_scan_file_answers(
            &ScanFile::live(),
            clone,
            clone_guid,
            last_request,
        );
    }

    fn in_the_callers_session(
        &self,
        tasks: &[u32],
    ) -> Vec<u32> {
        return the_tasks_in_the_callers_session(tasks);
    }

    fn the_forced_arm_is_measured(&self) -> bool {
        return TimeoutWindow::of_the_constants().is_ok()
            && the_stop_wait().is_ok()
            && the_release_wait().is_ok();
    }
}

#[cfg(test)]
#[path = "the_forced_removal_warning_for_this_build_tests.rs"]
mod tests;
