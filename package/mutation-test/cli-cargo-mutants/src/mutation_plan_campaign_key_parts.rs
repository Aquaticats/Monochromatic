//! What:
//!  Finds a campaign's evidence directory from its image,
//!  command and product conditions,
//!  and opens it with an injected campaign lock.
//! Why:
//!  The key binds kept outcomes to every condition they depend on,
//!  and a directory started in another condition or pass mode must be refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { openCampaign, prepareAttempt } from './campaign-attempt.ts';
//! ```

/// What:
///  `CampaignRecordError` is the shared failure with JavaScript names and Node codes.
/// Why:
///  Identity refusals and filesystem failures must reach callers unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new CargoMutantsToolingError(message);
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `campaign_key` derives the shortened SHA-256 key from image,
///  command and product conditions.
/// Why:
///  The evidence directory name uses this exact key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // campaignKey({ baseImage, command, keyParts });
/// ```
use crate::campaign_record_ledger::campaign_key;
/// What:
///  `record_campaign_identity` writes or checks `campaign.json`.
/// Why:
///  A shortened key clash must not resume another campaign's outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recordCampaignIdentity({ evidence, baseImage, command, keyParts, passes });
/// ```
use crate::campaign_record_ledger::record_campaign_identity;
/// What:
///  `CampaignPasses` distinguishes one-pass from two-pass campaign identity.
/// Why:
///  A directory started in one mode refuses a run in the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passes?: 2
/// ```
use crate::campaign_record_passes::CampaignPasses;
/// What:
///  `join_path` joins the evidence root and directory name the way Node's `path.join` does.
/// Why:
///  The evidence path must match the TypeScript path bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
use crate::campaign_record_path::join_path;
/// What:
///  `open_attempt` creates the next numbered attempt and seeds earlier scored names.
/// Why:
///  Preparing an attempt opens the campaign and then opens its report attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await openAttempt({ evidence });
/// ```
use crate::campaign_record_resume::{
    OpenedAttempt,
    open_attempt,
};
/// What:
///  `ScoredNames` holds the names earlier attempts scored by outcome.
/// Why:
///  A prepared attempt returns the names it read before opening the next attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScoredNames = { caught: string[]; missed: string[]; timeout: string[]; unviable: string[] };
/// ```
use crate::campaign_record_scored_names::ScoredNames;
/// What:
///  `std::fs` creates the evidence directory before the lock and identity checks.
/// Why:
///  A campaign directory must exist before its claim can be taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { mkdir } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `tracing`'s `error` macro records a claim release failure.
/// Why:
///  A lock that could not be given back is logged without changing the caller's result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`The claim ${path} could not be released: ${String(error)}`);
/// ```
use tracing::error;

/// What:
///  `CampaignLockGuard` is the typed integration point for the campaign lock helper.
///       Its method borrows `&mut self` (sibling consuming `self` would make release impossible from a drop guard),
///  and it returns the shared record error when the claim cannot be given back.
/// Why:
///  The claim and legacy kernel lock modules are shared helpers not ported in this group,
///  so the opener takes any guard and never pretends a lock succeeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignLockGuard = { [Symbol.asyncDispose](): Promise<void> };
/// ```
pub trait CampaignLockGuard {
    /// Give the campaign claim back.
    fn release(&mut self) -> Result<(), CampaignRecordError>;
}

/// What:
///  `CampaignEvidence` holds the campaign key and evidence directory path.
///       Both are owned `String` values (sibling borrowed `&str` would borrow temporary key text).
/// Why:
///  Openers return both values to callers and use them for identity files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignEvidence = { readonly key: string; readonly evidence: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignEvidence {
    /// Shortened campaign key naming the evidence directory.
    pub key: String,
    /// Full evidence directory path under the evidence root.
    pub evidence: String,
}

/// What:
///  `OpenCampaignInput` holds the inputs that find and identify one campaign directory.
///       Slices borrow caller command and condition lists (sibling owned `Vec<String>` would copy them),
///  and `passes` selects one-pass or two-pass identity.
/// Why:
///  Both `open_campaign` and `prepare_attempt` take the same typed input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenCampaignInput = {
///   evidenceRoot: string; evidencePrefix: string; baseImage: string;
///   command: readonly string[]; keyParts?: readonly string[]; passes?: 2;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct OpenCampaignInput<'text> {
    /// Directory that keeps the evidence of every campaign.
    pub evidence_root: &'text str,
    /// Name prefix of this product's evidence directories.
    pub evidence_prefix: &'text str,
    /// Full content-addressed ID of the tested image.
    pub base_image: &'text str,
    /// Complete campaign command.
    pub command: &'text [String],
    /// Product conditions that join the image and command in the key.
    pub key_parts: &'text [String],
    /// One-pass or two-pass identity the directory records.
    pub passes: CampaignPasses,
}

/// What:
///  `campaign_evidence_for` computes the key and evidence directory path without touching the filesystem.
///       `&OpenCampaignInput` borrows the inputs and the result owns both strings.
/// Why:
///  Callers and tests can name the directory a campaign will use before opening it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const key = campaignKey({ baseImage, command, keyParts });
/// const evidence = join(evidenceRoot, `${evidencePrefix}${key}`);
/// ```
pub fn campaign_evidence_for(input: &OpenCampaignInput<'_>) -> CampaignEvidence {
    // What: Derive the shortened campaign key from the image,
    //  command and product conditions.
    // Why:  The same conditions always find the same evidence directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = campaignKey({ baseImage, command, keyParts });
    // ```
    let key: String = campaign_key(input.base_image, input.command, input.key_parts);
    // What: Build the evidence directory path from root,
    //  prefix and key.
    // Why:  The directory name is the prefix followed by the key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = join(evidenceRoot, `${evidencePrefix}${key}`);
    // ```
    let directory_name: String = format!("{}{}", input.evidence_prefix, key);
    let evidence: String = join_path(input.evidence_root, &directory_name);
    // What: Return the key and joined evidence path as one record.
    // Why:  Callers keep both after the input borrow ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { key, evidence };
    // ```
    return CampaignEvidence {
        key,
        evidence,
    };
}

/// What:
///  `release_lock` gives a guard back and logs any failure.
///       `&mut Box<dyn CampaignLockGuard>` borrows the boxed guard so it stays usable after the call.
/// Why:
///  Release failures are logged like the TypeScript lock's `console.error` and do not replace the caller's error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function release(claim) { try { await claim.release(); } catch (error) { console.error(...); } }
/// ```
fn release_lock(guard: &mut Box<dyn CampaignLockGuard>) {
    // What: Ask the guard to give the claim back.
    // Why:  A released claim lets the next run open the directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await claim.release(); }
    // ```
    if let Err(release_error) = guard.release() {
        // What: Log the caught release failure with its message.
        // Why:  The claim then names this process until the process ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`The claim could not be released: ${String(error)}`);
        // ```
        error!(
            error = %release_error,
            "the campaign claim could not be released"
        );
    }
}

/// What:
///  `open_with_lock` creates the directory,
///  takes the injected lock and records the campaign identity.
/// Why:
///  Both openers need the lock held before the identity file is read or written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(evidence, { recursive: true });
/// const lock = await acquireCampaignLock(evidence);
/// try { await recordCampaignIdentity(...); } catch (error) { await lock.dispose(); throw error; }
/// ```
fn open_with_lock<Acquire>(
    input: &OpenCampaignInput<'_>,
    acquire_lock: Acquire,
) -> Result<(CampaignEvidence, Box<dyn CampaignLockGuard>), CampaignRecordError>
where
    Acquire: FnOnce(&str) -> Result<Box<dyn CampaignLockGuard>, CampaignRecordError>,
{
    // What: Compute the campaign key and evidence path.
    // Why:  Creation,
    //  locking and the identity file all use this directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = campaignKey(...); const evidence = join(...);
    // ```
    let location: CampaignEvidence = campaign_evidence_for(input);
    // What: Create the evidence directory tree.
    // Why:  A first campaign in a fresh root has no directory yet,
    //  and a claim needs an existing directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(evidence, { recursive: true });
    // ```
    fs::create_dir_all(&location.evidence).map_err(CampaignRecordError::Io)?;
    // What: Take the injected campaign lock before reading or writing the identity file.
    // Why:  Two openers sharing a shortened key must not overwrite each other's identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = await acquireCampaignLock(evidence);
    // ```
    let mut guard: Box<dyn CampaignLockGuard> = acquire_lock(&location.evidence)?;
    // What: Record or check the identity file.
    // Why:  A directory belonging to another campaign must be refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recordCampaignIdentity({ evidence, baseImage, command, keyParts, passes });
    // ```
    if let Err(identity_error) = record_campaign_identity(
        &location.evidence,
        input.base_image,
        input.command,
        input.key_parts,
        input.passes,
    ) {
        // What: Give the lock back before returning the identity refusal.
        // Why:  A refused opener must not lock out the directory's real owner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await lock.dispose(); throw error;
        // ```
        release_lock(&mut guard);
        return Err(identity_error);
    }
    // What: Return the location and held guard to the opener wrapper.
    // Why:  The wrapper releases the guard when the campaign ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { location, guard };
    // ```
    return Ok((location, guard));
}

/// What:
///  `OpenedCampaign` holds a campaign's key,
///  evidence directory and held lock guard.
///       Fields own text (sibling borrowed `&str` would dangle after open),
///  and the guard releases the claim when the value drops.
/// Why:
///  Callers declare the opened campaign for the duration of a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedCampaign = { readonly key: string; readonly evidence: string; [Symbol.asyncDispose](): Promise<void> };
/// ```
pub struct OpenedCampaign {
    /// Shortened campaign key.
    pub key: String,
    /// Full evidence directory path.
    pub evidence: String,
    /// Held campaign lock guard,
    /// released on drop.
    guard: Option<Box<dyn CampaignLockGuard>>,
}

/// What:
///  `impl Drop for OpenedCampaign` gives the campaign lock back.
/// Why:
///  The lock must be held for as long as the campaign runs and released on every end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async [Symbol.asyncDispose]() { await this.lock.dispose(); }
/// ```
impl Drop for OpenedCampaign {
    /// Give the held campaign guard back and log any failure.
    fn drop(&mut self) {
        // What: Take the optional guard out of the opened campaign.
        // Why:  An opened campaign that already handed its guard on has nothing to release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.guard;
        // ```
        if let Some(mut guard) = self.guard.take() {
            // What: Release the taken guard and log a failure.
            // Why:  Dropping cannot return an error, so the failure is logged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await guard.dispose();
            // ```
            release_lock(&mut guard);
        }
    }
}

/// What:
///  `open_campaign` finds the evidence directory,
///  creates it,
///  takes the injected lock and records its identity.
///       `input` borrows campaign names and conditions,
///  `acquire_lock` is the typed integration point that returns the claim guard.
/// Why:
///  Every campaign run and pass needs the directory and the right to write it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await openCampaign({ evidenceRoot, evidencePrefix, baseImage, command, keyParts, passes });
/// ```
pub fn open_campaign<Acquire>(
    input: &OpenCampaignInput<'_>,
    acquire_lock: Acquire,
) -> Result<OpenedCampaign, CampaignRecordError>
where
    Acquire: FnOnce(&str) -> Result<Box<dyn CampaignLockGuard>, CampaignRecordError>,
{
    // What: Create the directory,
    //  take the lock and record the identity.
    // Why:  The returned campaign holds the guard until the run ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { location, guard } = await openWithLock(...);
    // ```
    let (location, guard) = open_with_lock(input, acquire_lock)?;
    // What: Wrap the location and guard in the opened campaign record.
    // Why:  Callers read key and evidence and release the lock by dropping it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { key: location.key, evidence: location.evidence, guard };
    // ```
    return Ok(OpenedCampaign {
        key: location.key,
        evidence: location.evidence,
        guard: Some(guard),
    });
}

/// What:
///  `PreparedAttempt` is an opened campaign together with the next prepared attempt.
///       Owned fields keep the path and scored lists after opening (sibling borrowed slices would dangle),
///  and the guard releases the campaign lock on drop.
/// Why:
///  A one-pass campaign run prepares the campaign and its next attempt in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedAttempt = OpenedCampaign & {
///   readonly number: number;
///   readonly reportDirectory: string;
///   readonly scoredBefore: ScoredNames;
///   readonly seededMutants: number;
/// };
/// ```
pub struct PreparedAttempt {
    /// Shortened campaign key.
    pub key: String,
    /// Full evidence directory path.
    pub evidence: String,
    /// Attempt number counted from one.
    pub number: usize,
    /// Report directory of this attempt.
    pub report_directory: String,
    /// Names earlier attempts scored by outcome.
    pub scored_before: ScoredNames,
    /// Number of names this attempt leaves out.
    pub seeded_mutants: usize,
    /// Held campaign lock guard,
    /// released on drop.
    guard: Option<Box<dyn CampaignLockGuard>>,
}

/// What:
///  `impl Drop for PreparedAttempt` gives the campaign lock back.
/// Why:
///  A prepared attempt owns the campaign's right to run until it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async [Symbol.asyncDispose]() { await this.lock.dispose(); }
/// ```
impl Drop for PreparedAttempt {
    /// Give the held campaign guard back and log any failure.
    fn drop(&mut self) {
        // What: Take the optional guard out of the prepared attempt.
        // Why:  Only a still-held guard needs releasing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.guard;
        // ```
        if let Some(mut guard) = self.guard.take() {
            // What: Release the guard and log any failure.
            // Why:  A failed release leaves the claim naming this process until it ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await guard.dispose();
            // ```
            release_lock(&mut guard);
        }
    }
}

/// What:
///  `prepare_attempt` opens the campaign directory,
///  takes its lock and opens the next numbered attempt.
///       `input` borrows campaign names,
///  `acquire_lock` supplies the claim guard.
/// Why:
///  A one-pass campaign run gets the same evidence directory,
///  lock and attempt record through one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await prepareAttempt({ evidenceRoot, evidencePrefix, baseImage, command, keyParts });
/// ```
pub fn prepare_attempt<Acquire>(
    input: &OpenCampaignInput<'_>,
    acquire_lock: Acquire,
) -> Result<PreparedAttempt, CampaignRecordError>
where
    Acquire: FnOnce(&str) -> Result<Box<dyn CampaignLockGuard>, CampaignRecordError>,
{
    // What: Open the campaign directory and hold its lock.
    // Why:  The attempt is written under this directory and protected by the same claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = await openCampaign({ ... });
    // ```
    let (location, guard) = open_with_lock(input, acquire_lock)?;
    // What: Open the next attempt under the evidence directory.
    // Why:  A first attempt has number one and no seeded names,
    //  later attempts seed every earlier scored name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await openAttempt({ evidence: opened.evidence });
    // ```
    let attempt: OpenedAttempt = match open_attempt(&location.evidence, None) {
        Ok(opened_attempt) => opened_attempt,
        Err(open_error) => {
            // What: Release the held guard when opening the attempt fails.
            // Why:  A refused attempt must not leave the campaign directory locked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await opened.dispose(); throw error;
            // ```
            let mut held_guard: Box<dyn CampaignLockGuard> = guard;
            release_lock(&mut held_guard);
            return Err(open_error);
        }
    };
    // What: Return the flattened prepared attempt holding the guard.
    // Why:  Callers read the attempt fields and release the lock by dropping it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { key: opened.key, evidence: opened.evidence, ...attempt, guard };
    // ```
    return Ok(PreparedAttempt {
        key: location.key,
        evidence: location.evidence,
        number: attempt.number,
        report_directory: attempt.report_directory,
        scored_before: attempt.scored_before,
        seeded_mutants: attempt.seeded_mutants,
        guard: Some(guard),
    });
}
