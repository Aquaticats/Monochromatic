//! What:
//!  The release answer to the removal's `unmount` intent:
//!  step 7's property writer,
//!  step 7's wait for the receipt,
//!  and this boot's identifier.
//! Why:
//!  Step 9's code on `main` is what carries the request and the mount work,
//!  and this module calls it:
//!  the property write is `CloneIntentWriter`,
//!  the wait is `wait_for_recorded_answer`,
//!  and no mount call,
//!  staging folder or receipt format is written here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = LiveRemovalUnmount.open(common, clone).requestTheUnmount(intent.mountIntent(), values, guid);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use super::removal_stop::RemovalStop;
use super::unmount_request::{
    NothingRunsBeforeTheWait,
    RemovalUnmount,
    RunsOnceTheIntentStands,
    UnmountAnswer,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountIntent;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_request_wait::{
    PROVISIONAL_MOUNT_REQUEST_DEADLINE,
    wait_for_recorded_answer_while_alive,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::whether_the_pool_or_the_root_half_still_works::{TheRequestsLiveness, the_pool_of_a_clone_dataset};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::the_request_a_clone_receipt_answers::MountRequest;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_during_a_wait::RecordedWait;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_the_handles::BOOT_ID_PATH;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  The release answer:
///  step 7's property writer,
///  step 7's wait and this boot's identifier.
/// Why:
///  The wait is the route's own and it is bounded,
///  and a deadline is not cancellation:
///  the durable request stays on the clone,
///  which the refusal's sentence says.
///  The receipt is filed by the handler under the GUID the pool answered,
///  so that is the file this wait reads and the removal names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = LiveRemovalUnmount.open(common, clone)?.requestTheUnmount(intent, values, thePoolsAnswer);
/// ```
pub struct LiveRemovalUnmount {
    common_dir: PathBuf,
    clone: String,
    boot: String,
    deadline: Duration,
    wait: Option<TheWaitForAHolderToLeave>,
}

impl LiveRemovalUnmount {
    /// What:
    ///  Open the release answer for one clone,
    ///  reading this boot's identifier.
    /// Why:
    ///  A receipt belongs to one boot,
    ///  and a receipt of an earlier boot is another request's answer.
    ///
    /// # Throws
    /// The boot identifier cannot be read,
    /// so no receipt could be matched.
    pub fn open(
        common_dir: &Path,
        clone: &str,
    ) -> Result<LiveRemovalUnmount, RemovalStop> {
        let boot: String = match std::fs::read_to_string(BOOT_ID_PATH) {
            Ok(text) => text.trim().to_string(),
            Err(error) => {
                return Err(RemovalStop::UnmountFailed {
                    step: String::from("boot-id"),
                    said: format!("{BOOT_ID_PATH} could not be read ({error})"),
                });
            }
        };
        return Ok(LiveRemovalUnmount {
            common_dir: common_dir.to_owned(),
            clone: String::from(clone),
            boot,
            deadline: PROVISIONAL_MOUNT_REQUEST_DEADLINE,
            wait: None,
        });
    }

    /// The deadline one wait takes,
    /// which the caller may narrow for a control.
    pub fn with_the_deadline(
        mut self,
        deadline: Duration,
    ) -> LiveRemovalUnmount {
        self.deadline = deadline;
        return self;
    }

    /// File the intent and wait for its receipt,
    /// running the caller's step once the intent stands before the wait.
    /// Why:
    ///  A caller that carries state tied to the request's nonce can stop or record
    ///  once the request is durable and before the handler answers.
    ///
    /// # Throws
    /// The step's own refusal,
    /// the property write that was refused,
    /// or the wait that ended without an answer.
    /// What:
    ///  The same unmount with the wait its removal makes on a holder,
    ///  and none for a removal that comes back later by itself.
    /// Why:
    ///  A person's command waits a short while,
    ///  and the commit service does not.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const unmount = open(commonDir, clone).withTheWait(wait);
    /// ```
    pub(crate) fn with_the_wait(
        mut self,
        wait: Option<TheWaitForAHolderToLeave>,
    ) -> LiveRemovalUnmount {
        self.wait = wait;
        return self;
    }

    pub fn request_the_unmount_with_the_intent_recorded(
        &self,
        intent: &MountIntent,
        values: &NvList,
        the_pools_answer: DatasetGuid,
        after_the_intent: &dyn RunsOnceTheIntentStands,
    ) -> Result<UnmountAnswer, RemovalStop> {
        let writer: CloneIntentWriter =
            match CloneIntentWriter::open(&LiveGate, self.clone.as_str()) {
                Ok(writer) => writer,
                Err(refusal) => {
                    return Err(RemovalStop::UnmountFailed {
                        step: String::from("intent"),
                        said: refusal.message(),
                    });
                }
            };
        let pending =
            RecordedWait::for_intent(&self.common_dir, &self.clone, the_pools_answer, intent);
        match writer.request_carrying(intent, values) {
            Ok(()) => {}
            Err(refusal) => {
                return Err(RemovalStop::UnmountFailed {
                    step: String::from("intent"),
                    said: refusal.message(),
                });
            }
        }
        if let Err(said) = after_the_intent.run() {
            return Err(RemovalStop::UnmountFailed {
                step: String::from("intent"),
                said,
            });
        }
        let folder: ReceiptsFolder = ReceiptsFolder::live();
        let request: MountRequest = MountRequest {
            dataset: the_pools_answer,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            boot: self.boot.clone(),
        };
        // The wait is the route's own bounded poll, so it runs on the process's runtime and not on a worker a command
        // holds.
        let receipt: CloneMountReceipt = match run_on_runtime(wait_for_recorded_answer_while_alive(
            &folder,
            &request,
            self.deadline,
            pending,
            &TheRequestsLiveness::live(the_pool_of_a_clone_dataset(self.clone.as_str())),
        )) {
            Ok(Ok(found)) => found,
            Ok(Err(refusal)) => {
                return Err(RemovalStop::UnmountFailed {
                    step: String::from("receipt"),
                    said: refusal.message(),
                });
            }
            Err(refusal) => {
                return Err(RemovalStop::UnmountFailed {
                    step: String::from("receipt"),
                    said: format!("the wait could not run ({refusal})"),
                });
            }
        };
        return Ok(UnmountAnswer::of_receipt(&receipt));
    }
}

impl RemovalUnmount for LiveRemovalUnmount {
    fn the_wait_for_a_holder(&self) -> Option<&TheWaitForAHolderToLeave> {
        return self.wait.as_ref();
    }

    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        values: &NvList,
        the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        return self.request_the_unmount_with_the_intent_recorded(
            intent,
            values,
            the_pools_answer,
            &NothingRunsBeforeTheWait,
        );
    }
    fn request_the_unmount_after_the_intent(
        &self,
        intent: &MountIntent,
        values: &NvList,
        the_pools_answer: DatasetGuid,
        after_the_intent: &dyn RunsOnceTheIntentStands,
    ) -> Result<UnmountAnswer, RemovalStop> {
        return self.request_the_unmount_with_the_intent_recorded(
            intent,
            values,
            the_pools_answer,
            after_the_intent,
        );
    }
}
