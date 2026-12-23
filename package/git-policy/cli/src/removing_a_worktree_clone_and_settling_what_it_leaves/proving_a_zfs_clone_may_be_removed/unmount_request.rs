//! What:
//!  The removal's `unmount` intent and the answer that proves it:
//!  one fresh nonce,
//!  the durable property step 7's writer files,
//!  step 7's wait for the receipt,
//!  and the verification this removal makes of the answer's own fields.
//! Why:
//!  The removal intent is the durable `unmount` property on the clone and nothing else this route writes on its own
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The removal intent"),
//!  and the plan is written after the intent's answer is verified,
//!  with its `unmountNonce` naming the request it was verified under.
//!  Step 9's code on `main` is what carries the request and the mount work,
//!  and this module calls it:
//!  the property write is `CloneIntentWriter`,
//!  the wait is `wait_for_recorded_answer`,
//!  and no mount call,
//!  staging folder or receipt format is written here.
//!  A busy unmount blocks destruction even when the slot is clear,
//!  so a receipt that names a step or an errno is a refusal and never a proof.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const intent = RemovalIntent.fresh();
//! const answer = LiveRemovalUnmount.open(common, clone).requestTheUnmount(intent.mountIntent(), values, guid);
//! const proof = verifyTheAnswer(answer, expected);
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptMountIdentity,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_request_wait::{PROVISIONAL_MOUNT_REQUEST_DEADLINE,wait_for_recorded_answer};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::the_request_a_clone_receipt_answers::{MountRequest};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_during_a_wait::RecordedWait;
use std::path::{Path,PathBuf};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::the_root_scan_for_the_receipt;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::is_the_handlers_rollback;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_the_handles::BOOT_ID_PATH;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::time::Duration;

fn the_receipt_mount_id(mount: &ReceiptMountIdentity) -> u64 {
    return mount.mount_id;
}

fn the_answer_outcome_word() -> String {
    return String::from("answer-outcome");
}

fn no_errno_word() -> String {
    return String::from("none");
}

/// What:
///  One removal's own request:
///  a fresh nonce and the `unmount` operation.
/// Why:
///  The intent is what a receipt is matched on,
///  so the nonce is made here,
///  once,
///  and both the property and the plan take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const intent = RemovalIntent.fresh();
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovalIntent {
    /// The nonce the request and its receipt carry.
    pub nonce: RequestNonce,
}

impl RemovalIntent {
    /// A fresh intent,
    /// under a nonce the operating system's random source gave.
    ///
    /// # Throws
    /// The random source failed,
    /// so no request can be told from another.
    pub fn fresh() -> Result<RemovalIntent, RemovalStop> {
        let nonce: RequestNonce = match RequestNonce::fresh() {
            Ok(nonce) => nonce,
            Err(refusal) => {
                return Err(RemovalStop::UnmountFailed {
                    step: String::from("nonce"),
                    said: refusal.message(),
                });
            }
        };
        return Ok(RemovalIntent {
            nonce,
        });
    }

    /// The property value's own value:
    /// the operation and the nonce.
    pub fn mount_intent(&self) -> MountIntent {
        return MountIntent {
            operation: MountOperation::Unmount,
            nonce: self.nonce.clone(),
        };
    }
}

/// What:
///  What the handler answered,
///  in the fields this removal verifies.
/// Why:
///  The receipt's own shape is step 7's,
///  and this value keeps a control from having to build one:
///  the verification reads four fields and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { dataset; operation; nonce; outcome; mountId?; failedStep?; errno? };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnmountAnswer {
    /// The dataset the receipt is filed for.
    pub dataset: DatasetGuid,
    /// The operation the receipt answers.
    pub operation: MountOperation,
    /// The request's nonce.
    pub nonce: RequestNonce,
    /// What the handler did.
    pub outcome: ReceiptOutcome,
    /// The mount number the answer named,
    /// when it named one.
    pub mount_id: Option<u64>,
    /// The step a refusal or failure names.
    pub failed_step: Option<String>,
    /// The errno a failure names.
    pub errno: Option<String>,
    /// The handler's own sentence for its refusal or failure,
    /// when the receipt carried one.
    pub said: Option<String>,
}

impl UnmountAnswer {
    /// One whole receipt as the fields this removal verifies.
    pub fn of_receipt(receipt: &CloneMountReceipt) -> UnmountAnswer {
        return UnmountAnswer {
            dataset: receipt.dataset,
            operation: receipt.operation,
            nonce: receipt.nonce.clone(),
            outcome: receipt.outcome,
            mount_id: receipt.mount.as_ref().map(the_receipt_mount_id),
            failed_step: receipt.failed_step.clone(),
            errno: receipt.errno.clone(),
            said: receipt.said.clone(),
        };
    }
}

/// What:
///  The proof the plan records,
///  once the answer is verified.
/// Why:
///  The plan's two fields are exactly this value's,
///  and no other code path can write them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Proof = { nonce; mountId? };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnmountProof {
    /// The nonce the verified answer carried.
    pub nonce: RequestNonce,
    /// The mount number the answer named absent,
    /// and nothing when it named none,
    /// which the plan writes as `none`.
    pub mount_id: Option<u64>,
}

/// What:
///  The request one answer must answer.
/// Why:
///  A receipt of another dataset,
///  another operation or another nonce is another request's answer,
///  and settling a removal on it would authorize a destroy nobody asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expected = { cloneGuid; nonce };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectedUnmount {
    /// The clone the request names.
    pub clone_guid: DatasetGuid,
    /// The request's nonce.
    pub nonce: RequestNonce,
}

/// What:
///  The unmount request,
/// as the removal makes it.
/// Why:
///  A control answers this seam,
///  and the release answers it with step 7's writer and wait,
///  so the removal's verification is the only behavior this module adds to the mount route.
///  The dataset the answer is filed under is the one the handler verified in the pool,
///  which is the pool's answer for the name the add's record holds,
///  and never the record's own GUID:
///  a name that was reused makes the two differ,
///  and the handler opens its staging folder and files its receipt from the pool's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RemovalUnmount { requestTheUnmount(intent: MountIntent, values: NvList, thePoolsAnswer: DatasetGuid): Answer }
/// ```
pub trait RemovalUnmount {
    /// File the `unmount` intent on the clone and wait for its receipt,
    /// which is filed under the GUID the handler will name.
    /// The values a forced removal writes before its intent travel in this call,
    /// so the clone's own property list carries them and the intent together.
    ///
    /// # Throws
    ///
    /// The property write that was refused,
    /// the wait that ended without an answer,
    /// or the deadline that passed.
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        values: &NvList,
        the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop>;

    /// File the unmount intent and wait,
    /// calling `after_the_intent` once the intent stands and before the wait begins.
    /// Why:
    ///  A caller that must stop or record with the request already durable
    ///  reaches that moment between the write and the wait.
    ///
    /// # Throws
    /// The hook's own refusal,
    /// the property write that was refused,
    /// or the wait that ended without an answer.
    fn request_the_unmount_after_the_intent(
        &self,
        intent: &MountIntent,
        values: &NvList,
        the_pools_answer: DatasetGuid,
        after_the_intent: &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<UnmountAnswer, RemovalStop> {
        if let Err(said) = after_the_intent() {
            return Err(RemovalStop::UnmountFailed {
                step: String::from("intent"),
                said,
            });
        }
        return self.request_the_unmount(intent, values, the_pools_answer);
    }
}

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
    /// calling the hook once the intent stands before the wait.
    /// Why:
    ///  A caller that carries state tied to the request's nonce can stop or record
    ///  once the request is durable and before the handler answers.
    ///
    /// # Throws
    /// The hook's own refusal,
    /// the property write that was refused,
    /// or the wait that ended without an answer.
    pub fn request_the_unmount_with_the_intent_recorded(
        &self,
        intent: &MountIntent,
        values: &NvList,
        the_pools_answer: DatasetGuid,
        after_the_intent: impl FnOnce() -> Result<(), String>,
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
        if let Err(said) = after_the_intent() {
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
        let receipt: CloneMountReceipt = match run_on_runtime(wait_for_recorded_answer(
            &folder,
            &request,
            self.deadline,
            pending,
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
            || Ok(()),
        );
    }
    fn request_the_unmount_after_the_intent(
        &self,
        intent: &MountIntent,
        values: &NvList,
        the_pools_answer: DatasetGuid,
        after_the_intent: &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<UnmountAnswer, RemovalStop> {
        return self.request_the_unmount_with_the_intent_recorded(
            intent,
            values,
            the_pools_answer,
            || after_the_intent(),
        );
    }
}

/// What:
///  Verify one answer against the request it must answer.
/// Why:
///  Only an observed absence proves the unmount:
///  another dataset's,
///  another operation's or another nonce's answer authorizes nothing,
///  and a refusal,
///  a failure,
///  or a receipt that puts the clone back at its slot is a stop before the plan is written.
///
/// # Throws
/// The field that differs or the step the answer names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = verifyTheAnswer(answer, expected);
/// ```
pub fn verify_the_answer(
    answer: &UnmountAnswer,
    expected: &ExpectedUnmount,
) -> Result<UnmountProof, RemovalStop> {
    if answer.dataset != expected.clone_guid {
        return Err(RemovalStop::UnmountFailed {
            step: String::from("answer-dataset"),
            said: format!(
                "the receipt is filed for GUID {} and this removal asked for {}",
                answer.dataset.file_name(),
                expected.clone_guid.file_name()
            ),
        });
    }
    if answer.operation != MountOperation::Unmount {
        return Err(RemovalStop::UnmountFailed {
            step: String::from("answer-operation"),
            said: format!("the receipt answers `{}`", answer.operation.word()),
        });
    }
    if answer.nonce != expected.nonce {
        return Err(RemovalStop::UnmountFailed {
            step: String::from("answer-nonce"),
            said: format!(
                "the receipt carries nonce {} and this removal asked under {}",
                answer.nonce.as_str(),
                expected.nonce.as_str()
            ),
        });
    }
    if answer.outcome != ReceiptOutcome::Done {
        let step: String = answer
            .failed_step
            .clone()
            .unwrap_or_else(the_answer_outcome_word);
        let errno: String = answer.errno.clone().unwrap_or_else(no_errno_word);
        let sentence: String = match &answer.said {
            Some(handler_said) => format!(
                "the handler answered `{}` with errno {errno}: {handler_said}",
                answer.outcome.word()
            ),
            None => format!(
                "the handler answered `{}` with errno {errno}",
                answer.outcome.word()
            ),
        };
        return Err(RemovalStop::UnmountFailed {
            step,
            said: sentence,
        });
    }
    return Ok(UnmountProof {
        nonce: answer.nonce.clone(),
        mount_id: answer.mount_id,
    });
}

/// Controls stay out of the release executable.
/// What:
///  Verify the receipt before looking up the matching holder report.
/// Why:
///  Both a new removal and a retry need the same dataset,
///  operation and nonce checks.
///  Only the specific holder refusal can lead to a read of the handler's scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = verifyTheAnswer(answer, expected);
/// if (result.step === holderHeld) result.detail = theRootScanForTheReceipt(files, expected, source);
/// ```
pub(super) fn verify_the_clone_unmount(
    answer: &UnmountAnswer,
    expected: &ExpectedUnmount,
    source: &str,
    files: &ScanFile,
) -> Result<UnmountProof, RemovalStop> {
    return match verify_the_answer(answer, expected) {
        Err(RemovalStop::UnmountFailed {
            step,
            ..
        }) if step == RefusalWord::HolderHeld.word() || is_the_handlers_rollback(step.as_str()) => {
            let said =
                the_root_scan_for_the_receipt(files, expected.clone_guid, &expected.nonce, source);
            Err(RemovalStop::UnmountFailed {
                step,
                said,
            })
        }
        other => other,
    };
}

#[cfg(test)]
#[path = "unmount_request_tests.rs"]
mod tests;
