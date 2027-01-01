//! What:
//! A detached helper records the result of one retry in its own attempt file.
//! Why:
//! Losing an unsynced claim to a crash must leave a readable request.
//! Replace the claim with a synced result and sync the folder before retiring earlier attempts.
//! Keep the directory descriptor throughout so a replacement folder receives no part of the write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (isStillMyClaim(name, expected)) {
//!   publishSyncedResult(name, expected, outcome);
//!   removeLowerAttemptsOfThisRequest();
//! }
//! ```

/// The complete request and its recorded outcome.
use super::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
/// A published name belongs to one dataset and attempt.
/// A staging name belongs only to its writer.
use super::unanswered_request_names::{
    EntryName,
    fresh_staging_name,
};
/// The same folder and file mode as the request and claim.
use super::unanswered_requests_folder::{
    ENTRY_MODE,
    UnansweredRequests,
};
/// A verified empty attempt can be left by a crash.
/// No other failed read can stand for an empty attempt.
use super::unanswered_requests_one_entry_read::{
    open_requests,
    read_or_empty,
};
/// All entry operations are relative to the same open directory.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::publishing_entries_in_one_open_folder::{
    create_new_entry,
    fill_entry_and_sync,
    remove_entry,
    rename_entry_replacing,
    sync_folder,
};
/// Native names for operations on a held directory.
use std::ffi::OsStr;
/// A held directory anchors both publication and retirement.
use std::fs::File;

/// Operations specific to the helper that won one link.
impl UnansweredRequests {
    /// What:
    /// Read the newest valid attempt and accept only the requested claim.
    /// Why:
    /// A caller can inherit the same dataset and attempt number as an already answered request.
    /// It must check the nonce and every other field it received before using the claim.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const currentClaim = (folder, name) => latestReadable(folder, name.guid).claimedAt(name);
    /// ```
    fn current_claim_in(
        &self,
        held: &File,
        name: EntryName,
    ) -> Option<RequestEntry> {
        let attempts = Self::attempts_in(held, name.guid).ok()?;
        let (latest, entry, _) = self.latest_for_change(held, name.guid, &attempts)?;
        if latest != name || entry.outcome != RequestOutcome::Claimed {
            return None;
        }
        return Some(entry);
    }

    /// What:
    /// Verify the claim a command handed to the commit server.
    /// Why:
    /// A later attempt or a replaced request can have arrived by the time the server reads its message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return sameEntry(readLatestClaim(name), expected);
    /// ```
    pub(super) fn still_owns_the_claim(
        &self,
        name: EntryName,
        expected: &RequestEntry,
    ) -> bool {
        let Ok(held) = open_requests(self.path(), self.account()) else {
            return false;
        };
        return self.current_claim_in(&held, name).as_ref() == Some(expected);
    }

    /// What:
    /// Publish the helper's answer only for a still current claim.
    /// Why:
    /// Check again after the staged file is on disk.
    /// A receipt or a new wait may have arrived while that write blocked.
    /// A failed publication leaves every older attempt in place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const recordTheNudgeResult = (name, claim, result) => replaceIfStillClaimed(name, {...claim, outcome: result});
    /// ```
    pub(crate) fn record_the_nudge_result(
        &self,
        name: EntryName,
        claim: &RequestEntry,
        outcome: RequestOutcome,
    ) -> bool {
        if matches!(outcome, RequestOutcome::Waiting | RequestOutcome::Claimed) {
            return false;
        }
        let Ok(held) = open_requests(self.path(), self.account()) else {
            return false;
        };
        if self.current_claim_in(&held, name).as_ref() != Some(claim) {
            return false;
        }
        let Ok(staging) = fresh_staging_name() else {
            return false;
        };
        let staged = OsStr::new(&staging);
        let Ok(mut file) = create_new_entry(&held, staged, ENTRY_MODE) else {
            return false;
        };
        let result = RequestEntry {
            outcome,
            ..claim.clone()
        };
        let written = fill_entry_and_sync(&mut file, result.text().as_bytes(), ENTRY_MODE);
        if written.is_err()
            || self.current_claim_in(&held, name).as_ref() != Some(claim)
            || rename_entry_replacing(&held, staged, OsStr::new(&name.file_name())).is_err()
        {
            let _cleaned = remove_entry(&held, staged);
            return false;
        }
        if sync_folder(&held).is_err() {
            return false;
        }
        self.retire_lower_attempts(&held, name, &result);
        return true;
    }

    /// What:
    /// Retire only private lower attempts of the request whose result is now durable.
    /// Why:
    /// A damaged or foreign lower name must never become permission to remove it.
    /// A failed unlink is harmless because the next reader takes the highest readable attempt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const earlier of attemptsBefore(name)) if (isEmptyOrSameRequest(earlier, result)) unlinkAt(held, earlier);
    /// ```
    fn retire_lower_attempts(
        &self,
        held: &File,
        name: EntryName,
        result: &RequestEntry,
    ) {
        let Ok(attempts) = Self::attempts_in(held, name.guid) else {
            return;
        };
        let Some((latest, entry, _)) = self.latest_for_change(held, name.guid, &attempts) else {
            return;
        };
        if latest != name || entry != *result {
            return;
        }
        for attempt in attempts {
            if attempt >= name.attempt {
                break;
            }
            let earlier = EntryName {
                guid: name.guid,
                attempt,
            };
            let Ok(previous) = read_or_empty(held, self.path(), self.account(), earlier) else {
                continue;
            };
            if let Some((recorded, _)) = previous
                && (recorded.nonce != result.nonce
                    || recorded.operation != result.operation
                    || recorded.written_at != result.written_at
                    || recorded.dataset != result.dataset)
            {
                continue;
            }
            let _removed = remove_entry(held, OsStr::new(&earlier.file_name()));
        }
    }
}
