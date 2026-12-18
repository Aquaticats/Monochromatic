//! What:
//! Keep the request the waiting command published before writing its mount or unmount intent.
//! Why:
//! The wait and the next Git command must contend for the very same attempt.
//! A command that exits early leaves the original file for recovery.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const wait = publish(request); writeIntent(); if (waitForAnswer(wait)) wait.answered();
//! ```

#[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
use super::{
    clone_mount_receipts_folder::ReceiptsFolder,
    unanswered_requests_before_a_command::the_receipt_answers,
    unanswered_requests_nudge::{
        TheGaps,
        claim_for_wait,
        the_gaps,
    },
};
#[cfg(all(test, target_os = "linux", feature = "zfs-lost-event-nudge"))]
use super::unanswered_requests_nudge::offer_the_claim;
use super::{
    unanswered_request_entry::RequestEntry,
    unanswered_request_names::EntryName,
    unanswered_requests_folder::UnansweredRequests,
    unanswered_requests_refusals::RequestsRefusal,
};
use super::{
    clone_mount_intent::MountIntent,
    dataset_guid::DatasetGuid,
    unanswered_request_entry::RequestOutcome,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use std::path::Path;
use std::time::Duration;

/// Only a verified answer retires the entry.
/// Dropping the object deliberately leaves the on-disk request intact.
pub(crate) struct RecordedWait {
    folder: UnansweredRequests,
    entry: RequestEntry,
    #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
    pending: Option<EntryName>,
}

impl RecordedWait {
    /// What:
    /// File an unmount or reversing mount before the intent can reach the handler.
    /// Why:
    /// A refused recovery record must leave the ordinary receipt wait intact.
    /// The caller can still retry the operation or ask for a sweep.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pending = publishOrWarn(common, {dataset, guid, ...intent, writtenAt: now()});
    /// ```
    pub(crate) fn for_intent(
        common: &Path,
        dataset: &str,
        guid: DatasetGuid,
        intent: &MountIntent,
    ) -> Option<Self> {
        let entry = RequestEntry {
            guid,
            nonce: intent.nonce.clone(),
            operation: intent.operation,
            written_at: now_iso(),
            outcome: RequestOutcome::Waiting,
            dataset: dataset.to_owned(),
        };
        return match Self::publish(common, entry) {
            Ok(pending) => Some(pending),
            Err(refusal) => {
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                    "mountRequestWait",
                    &format!(
                        "the {} request for {dataset} could not be recorded under {} ({}). The wrapper will still wait for a receipt. If no answer arrives, inspect the mount service and run a sweep. A later Git command cannot retry this request from the missing record.",
                        intent.operation.word(),common.display(),refusal.message()
                    ),
                );
                None
            }
        };
    }

    /// Publish the request before its corresponding intent can generate an event.
    pub(crate) fn publish(
        common: &Path,
        entry: RequestEntry,
    ) -> Result<Self, RequestsRefusal> {
        let folder = UnansweredRequests::in_the_common_dir(common);
        let name: EntryName = folder.record_the_request(&entry)?;
        #[cfg(not(all(target_os = "linux", feature = "zfs-lost-event-nudge")))]
        let _only_the_record = name;
        return Ok(Self {
            folder,
            entry,
            #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
            pending: Some(name),
        });
    }

    /// An answering receipt or a verified mount retires only the matching request.
    pub(crate) fn answered(self) {
        self.folder.remove_answered(&self.entry);
    }

    /// What:
    /// Check the delay only after an unsuccessful observation and before sleeping again.
    /// Why:
    /// Once a receipt answers the request there is no reason to ask the server to retry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wait.whenDue(elapsed, gaps, receipts, offer);
    /// ```
    pub(crate) fn still_waiting(
        &mut self,
        elapsed: Duration,
    ) {
        #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
        {
            let gaps = the_gaps();
            if self.pending.is_none() || elapsed < gaps.wait_delay {
                return;
            }
            self.when_due_for_service(elapsed, &gaps, &ReceiptsFolder::live());
        }
        #[cfg(not(all(target_os = "linux", feature = "zfs-lost-event-nudge")))]
        let _no_retry = elapsed;
    }

    /// What:
    /// After its delay a wait may ask once for the attempt it published.
    /// Why:
    /// A matching receipt prevents a redundant write even if this mount namespace still needs the mount.
    /// A competing winner leaves no second opportunity on this wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (elapsed >= delay && pending) offerIfWon(take(pending));
    /// ```
    #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
    fn take_due_offer(
        &mut self,
        elapsed: Duration,
        gaps: &TheGaps,
        receipts: &ReceiptsFolder,
    ) -> Option<EntryName> {
        if elapsed < gaps.wait_delay {
            return None;
        }
        let name = self.pending.take()?;
        if the_receipt_answers(receipts, &self.entry) {
            self.folder.remove_answered(&self.entry);
            return None;
        }
        return claim_for_wait(&self.folder, name, &self.entry);
    }

    #[cfg(all(test, target_os = "linux", feature = "zfs-lost-event-nudge"))]
    pub(crate) fn when_due(
        &mut self,
        elapsed: Duration,
        gaps: &TheGaps,
        receipts: &ReceiptsFolder,
        offer: &mut dyn FnMut(String, String),
    ) {
        let Some(winner) = self.take_due_offer(elapsed, gaps, receipts) else {
            return;
        };
        offer_the_claim(winner, &self.entry, offer);
    }

    #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
    fn when_due_for_service(
        &mut self,
        elapsed: Duration,
        gaps: &TheGaps,
        receipts: &ReceiptsFolder,
    ) {
        if self.pending.is_none() || elapsed < gaps.wait_delay {
            return;
        }
        let Some(common) = self.folder.path().parent().map(Path::to_path_buf) else {
            return;
        };
        let Some(winner) = self.take_due_offer(elapsed, gaps, receipts) else {
            return;
        };
        let claim = RequestEntry {
            outcome: RequestOutcome::Claimed,
            ..self.entry.clone()
        };
        crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_zfs_retry_request::offer(
            common.as_path(),
            winner.file_name(),
            claim.text(),
        );
    }
}
