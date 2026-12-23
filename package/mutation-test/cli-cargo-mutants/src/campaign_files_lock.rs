//! What:
//!  The right to run one campaign on an evidence directory:
//!  a numbered owner claim plus the earlier release's kernel lock on that directory.
//! Why:
//!  A second run is refused at once with the live owner named,
//!  a killed run's claim is replaced by the next generation,
//!  and an old-release run holding the kernel lock still excludes this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { acquireCampaignLock } from './campaign-lock.ts';
//! ```

/// Import the typed refusals and error type.
use crate::campaign_files_errors::{
    CampaignFilesError,
    CampaignFilesToolingError,
};
/// Import the legacy kernel-lock hold.
use crate::campaign_files_legacy_lock::{
    LegacyHold,
    hold_legacy_lock,
};
/// Import the owner claim acquisition and handle.
use crate::campaign_files_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim,
};
/// Import filesystem metadata for the directory check.
use std::fs;
/// Import the open file description that carries the legacy kernel lock.
use std::fs::File;

/// What:
///  `CAMPAIGN_CLAIM_PREFIX` is the series name of campaign claim files.
/// Why:
///  Claim files are named `campaign.owner.<generation>` in the evidence directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const campaignClaimPrefix = 'campaign.owner';
/// ```
pub const CAMPAIGN_CLAIM_PREFIX: &str = "campaign.owner";

/// What:
///  `CampaignLock` holds the claim and optional legacy kernel lock for one evidence directory.
/// Why:
///  Releasing drops the kernel lock first and then rewrites the claim as released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// AsyncDisposable;
/// ```
#[derive(Debug)]
pub struct CampaignLock {
    /// The claim handle,
    /// present until release.
    claim: Option<OwnerClaim>,
    /// Open directory descriptor carrying the legacy kernel lock,
    /// when one was taken.
    legacy_lock: Option<File>,
    /// Whether release already ran.
    released: bool,
}

/// What:
///  `is_directory(path)` reports whether a path is an existing directory.
/// Why:
///  A missing or non-directory evidence path has nothing to claim and is refused before a claim file exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return (await stat(path)).isDirectory(); } catch { return false; }
/// ```
fn is_directory(path: &str) -> bool {
    // What: Read metadata and test the directory bit.
    // Why:  Any stat failure is treated as not a directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return (await stat(path)).isDirectory(); } catch { return false; }
    // ```
    return match fs::metadata(path) {
        Ok(metadata) => metadata.is_dir(),
        Err(_error) => false,
    };
}

/// What:
///  `impl CampaignLock` releases the claim and legacy kernel lock of one campaign.
/// Why:
///  Callers give the campaign directory back exactly once through this method or drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await hold.lock[Symbol.asyncDispose]();
/// ```
impl CampaignLock {
    /// What:
    ///  `release(&mut self)` drops the kernel lock and rewrites the claim as released.
    /// Why:
    ///  The kernel lock goes first so a run that sees the released claim also finds the lock free.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await hold.lock[Symbol.asyncDispose]();
    /// await release();
    /// ```
    pub fn release(&mut self) -> Result<(), CampaignFilesError> {
        if self.released {
            // What: Do nothing when release already ran.
            // Why:  Giving the lock back twice is harmless.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (released) return;
            // ```
            return Ok(());
        }
        // What: Mark the lock released before doing the steps.
        // Why:  A drop after an explicit release must not run the steps again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // released = true;
        // ```
        self.released = true;
        // What: Drop the legacy open descriptor first.
        // Why:  Closing it releases the kernel advisory lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await hold.lock[Symbol.asyncDispose]();
        // ```
        drop(self.legacy_lock.take());
        // What: Take the claim handle if one is still held.
        // Why:  Only a held claim needs its tombstone rewrite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const claim = this.claim;
        // ```
        let Some(mut claim) = self.claim.take() else {
            return Ok(());
        };
        // What: Rewrite the claim file as released.
        // Why:  The next run takes the next generation without judging this process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await claim.release();
        // ```
        return claim.release();
    }
}

/// What:
///  Releases a still-held campaign lock when the value leaves scope.
/// Why:
///  Every early return gives the claim back like TypeScript `await using`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async [Symbol.asyncDispose]() { await release(); }
/// ```
impl Drop for CampaignLock {
    /// What:
    ///  Releases a still-held campaign lock when the value leaves scope.
    /// Why:
    ///  Every early return releases the claim like TypeScript `await using` does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async [Symbol.asyncDispose]() { await release(); }
    /// ```
    fn drop(&mut self) {
        // What: Run release and ignore a failure a destructor cannot report.
        // Why:  Explicit release returns errors; Drop is the cleanup fallback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await release().catch((error) => console.error(...));
        // ```
        let outcome: Result<(), CampaignFilesError> = self.release();
        drop(outcome);
    }
}

/// What:
///  `acquire_campaign_lock(evidence)` takes the claim and the legacy kernel lock on one directory.
/// Why:
///  No second run of the same campaign may write the same evidence directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await acquireCampaignLock(evidence);
/// ```
pub fn acquire_campaign_lock(evidence: &str) -> Result<CampaignLock, CampaignFilesError> {
    if !is_directory(evidence) {
        // What: Refuse a path that is not an existing directory.
        // Why:  There is nothing to claim and refusing is not a busy campaign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new CargoMutantsToolingError(`${evidence} is not a directory, so there is nothing to claim.`);
        // ```
        return Err(CampaignFilesToolingError::NotADirectoryToClaim {
            evidence: evidence.to_owned(),
        }
        .into());
    }
    // What: Take the numbered owner claim in the evidence directory.
    // Why:  A live claim refuses a second run before any legacy lock probe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await takeClaim({ directory: evidence, prefix: campaignClaimPrefix });
    // ```
    let outcome: ClaimOutcome = take_claim(evidence, CAMPAIGN_CLAIM_PREFIX)?;
    let mut claim: OwnerClaim = match outcome {
        ClaimOutcome::Held {
            claim,
        } => claim,
        ClaimOutcome::Busy {
            owner,
        } => {
            return Err(CampaignFilesToolingError::CampaignOwnedByLiveRun {
                pid: owner.pid,
                path: owner.path,
            }
            .into());
        }
    };
    // What: Probe and hold the kernel lock an earlier release would take.
    // Why:  An old-release run never looks at a claim file,
    //  so both releases must take the same kernel lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hold = await holdLegacyLock({ path: evidence, create: false });
    // ```
    let hold: Result<LegacyHold, CampaignFilesError> = hold_legacy_lock(evidence, false);
    return match hold {
        Err(error) => {
            // What: Give the claim back when the legacy probe failed.
            // Why:  A refused run must not lock out the live run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await release(); throw error;
            // ```
            let _release: Result<(), CampaignFilesError> = claim.release();
            Err(error)
        }
        Ok(LegacyHold::Busy) => {
            // What: Give the claim back when an earlier release holds the kernel lock.
            // Why:  This run is refused and leaves no live claim behind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new CargoMutantsToolingError(`A run of this campaign started by the earlier release ...`);
            // ```
            let _release: Result<(), CampaignFilesError> = claim.release();
            Err(CampaignFilesToolingError::EarlierReleaseHoldsLock {
                evidence: evidence.to_owned(),
            }
            .into())
        }
        Ok(LegacyHold::Kept {
            lock,
        }) => Ok(CampaignLock {
            claim: Some(claim),
            legacy_lock: Some(lock),
            released: false,
        }),
        Ok(LegacyHold::Absent) => Ok(CampaignLock {
            claim: Some(claim),
            legacy_lock: None,
            released: false,
        }),
    };
}
