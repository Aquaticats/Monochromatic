//! What:
//!  Opening a campaign evidence directory and preparing its next inert local attempt.
//! Why:
//!  The directory key binds the campaign to one image,
//!  command and set of conditions,
//!  its lock is taken before the identity is read or written,
//!  and the next attempt seeds every mutant earlier attempts scored.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { openCampaign, prepareAttempt } from './campaign-attempt.ts';
//! ```

/// Import the typed error.
use crate::campaign_files_errors::CampaignFilesError;
/// Import the campaign lock and its release method.
use crate::campaign_files_lock::{
    CampaignLock,
    acquire_campaign_lock,
};
/// Import the evidence directory key and identity writer.
use crate::campaign_record_ledger::{
    campaign_key,
    record_campaign_identity,
};
/// Import the pass mode and scored names record.
use crate::campaign_record_passes::CampaignPasses;
/// Import the path join helper.
use crate::campaign_record_path::join_path;
/// Import the already ported attempt opener.
use crate::campaign_record_resume::open_attempt;
/// Import the scored mutant names seeded from earlier attempts.
use crate::campaign_record_scored_names::ScoredNames;
/// Import recursive directory creation.
use std::fs;

/// What:
///  `OpenCampaignInput` carries the values that identify one campaign directory.
/// Why:
///  The key binds the image,
///  complete command and product conditions in one deterministic name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { evidenceRoot: string; evidencePrefix: string; baseImage: string; command: readonly string[];
///   keyParts?: readonly string[]; passes?: 2 }
/// ```
#[derive(Debug)]
pub struct OpenCampaignInput<'a> {
    /// Directory that keeps every campaign's evidence directories.
    pub evidence_root: &'a str,
    /// Name prefix of this product's evidence directories.
    pub evidence_prefix: &'a str,
    /// Full content-addressed id of the tested image.
    pub base_image: &'a str,
    /// Complete campaign command whose key binds the directory.
    pub command: &'a [String],
    /// Further product conditions that kept outcomes depend on.
    pub key_parts: &'a [String],
    /// Whether the campaign runs in one-pass or two-pass mode.
    pub passes: CampaignPasses,
}

/// What:
///  `PrepareAttemptInput` carries the values that identify one campaign run's next attempt.
/// Why:
///  The prepared attempt form always opens a one-pass campaign identity before opening its attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { evidenceRoot: string; evidencePrefix: string; baseImage: string; command: readonly string[];
///   keyParts?: readonly string[] }
/// ```
#[derive(Debug)]
pub struct PrepareAttemptInput<'a> {
    /// Directory that keeps every campaign's evidence directories.
    pub evidence_root: &'a str,
    /// Name prefix of this product's evidence directories.
    pub evidence_prefix: &'a str,
    /// Full content-addressed id of the tested image.
    pub base_image: &'a str,
    /// Complete campaign command whose key binds the directory.
    pub command: &'a [String],
    /// Further product conditions that kept outcomes depend on.
    pub key_parts: &'a [String],
}

/// What:
///  `OpenedCampaign` is one campaign directory whose lock this process holds.
/// Why:
///  The caller keeps the lock for the campaign's whole run and releases it through this value or drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedCampaign = AsyncDisposable & { readonly key: string; readonly evidence: string };
/// ```
#[derive(Debug)]
pub struct OpenedCampaign {
    /// Campaign key naming the evidence directory.
    pub key: String,
    /// Evidence directory path.
    pub evidence: String,
    /// Held campaign lock.
    lock: CampaignLock,
}

/// What:
///  `impl OpenedCampaign` gives the held campaign lock back.
/// Why:
///  A caller releases the evidence directory before the value leaves scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await opened[Symbol.asyncDispose]();
/// ```
impl OpenedCampaign {
    /// What:
    ///  `release(&mut self)` gives the campaign lock back.
    /// Why:
    ///  A prepared attempt releases the lock when its scope ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await opened[Symbol.asyncDispose]();
    /// ```
    pub fn release(&mut self) -> Result<(), CampaignFilesError> {
        // What: Release the held campaign claim and kernel lock.
        // Why:  The next run may then take the next generation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await lock[Symbol.asyncDispose]();
        // ```
        return self.lock.release();
    }
}

/// What:
///  `PreparedAttempt` is one campaign directory and its opened next attempt.
/// Why:
///  Callers receive the key,
///  evidence,
///  attempt number,
///  report directory and seeded name count together with the held lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedAttempt = AsyncDisposable & {
///   key: string; evidence: string; number: number; reportDirectory: string;
///   scoredBefore: ScoredNames; seededMutants: number;
/// };
/// ```
#[derive(Debug)]
pub struct PreparedAttempt {
    /// Campaign key naming the evidence directory.
    pub key: String,
    /// Evidence directory path.
    pub evidence: String,
    /// Attempt number counted from one.
    pub number: usize,
    /// Report directory of this attempt.
    pub report_directory: String,
    /// Mutants earlier attempts scored.
    pub scored_before: ScoredNames,
    /// Count of mutants this attempt leaves out.
    pub seeded_mutants: usize,
    /// Held campaign lock.
    lock: CampaignLock,
}

/// What:
///  `impl PreparedAttempt` gives the prepared attempt's lock back.
/// Why:
///  The locked directory stays refused until the attempt's run ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await prepared[Symbol.asyncDispose]();
/// ```
impl PreparedAttempt {
    /// What:
    ///  `release(&mut self)` gives the campaign lock back.
    /// Why:
    ///  The locked directory stays refused until the attempt's run ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await prepared[Symbol.asyncDispose]();
    /// ```
    pub fn release(&mut self) -> Result<(), CampaignFilesError> {
        // What: Release the campaign lock held for this prepared attempt.
        // Why:  The next run then takes the next claim generation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await opened[Symbol.asyncDispose]();
        // ```
        return self.lock.release();
    }
}

/// What:
///  `open_campaign(input)` finds or creates the campaign directory,
///  takes its lock and records its identity.
/// Why:
///  The lock is taken before the identity is read so two openers never overwrite each other's campaign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await openCampaign({ evidenceRoot, evidencePrefix, baseImage, command, keyParts, passes });
/// ```
pub fn open_campaign(input: &OpenCampaignInput<'_>) -> Result<OpenedCampaign, CampaignFilesError> {
    // What: Derive the deterministic campaign key.
    // Why:  The same image,
    //  command and conditions always find the same evidence directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = campaignKey({ baseImage, command, keyParts });
    // ```
    let key: String = campaign_key(input.base_image, input.command, input.key_parts);
    // What: Join the evidence root,
    //  prefix and key into the campaign directory.
    // Why:  The directory keeps outcomes across attempts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = join(evidenceRoot, `${evidencePrefix}${key}`);
    // ```
    let directory_name: String = format!("{}{}", input.evidence_prefix, key);
    let evidence: String = join_path(input.evidence_root, directory_name.as_str());
    // What: Create the evidence directory recursively.
    // Why:  A first campaign has no directory yet while a rerun finds the existing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(evidence, { recursive: true });
    // ```
    fs::create_dir_all(evidence.as_str())?;
    // What: Take the campaign claim and legacy kernel lock.
    // Why:  Two runs must never share one evidence directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = await acquireCampaignLock(evidence);
    // ```
    let mut lock: CampaignLock = acquire_campaign_lock(evidence.as_str())?;
    // What: Record or check the campaign identity while holding the lock.
    // Why:  A directory belonging to another campaign must refuse this run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recordCampaignIdentity({ evidence, baseImage, command, keyParts, passes });
    // ```
    let recorded = record_campaign_identity(
        evidence.as_str(),
        input.base_image,
        input.command,
        input.key_parts,
        input.passes,
    );
    if let Err(error) = recorded {
        // What: Give the lock back when the directory belongs to another campaign.
        // Why:  Its owner must not be locked out by a refused opener.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await lock[Symbol.asyncDispose](); throw error;
        // ```
        let _release: Result<(), CampaignFilesError> = lock.release();
        return Err(error.into());
    }
    return Ok(OpenedCampaign {
        key,
        evidence,
        lock,
    });
}

/// What:
///  `prepare_attempt(input)` opens the campaign,
///  opens its next attempt and seeds earlier scored mutants.
/// Why:
///  A campaign runner takes one prepared attempt before starting any container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await prepareAttempt({ evidenceRoot, evidencePrefix, baseImage, command, keyParts });
/// ```
pub fn prepare_attempt(
    input: &PrepareAttemptInput<'_>
) -> Result<PreparedAttempt, CampaignFilesError> {
    // What: Open the one-pass campaign identity and its lock.
    // Why:  Prepared attempts never take the two-pass option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = await openCampaign({ evidenceRoot, evidencePrefix, baseImage, command, keyParts });
    // ```
    let campaign_input = OpenCampaignInput {
        evidence_root: input.evidence_root,
        evidence_prefix: input.evidence_prefix,
        base_image: input.base_image,
        command: input.command,
        key_parts: input.key_parts,
        passes: CampaignPasses::One,
    };
    let mut opened: OpenedCampaign = open_campaign(&campaign_input)?;
    // What: Open and seed the next attempt while the lock is held.
    // Why:  Another run cannot create the same attempt directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await openAttempt({ evidence: opened.evidence });
    // ```
    let opened_attempt = match open_attempt(opened.evidence.as_str(), None) {
        Ok(attempt) => attempt,
        Err(error) => {
            // What: Give the lock back when opening the attempt failed.
            // Why:  A failed attempt open leaves no held campaign claim.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await opened[Symbol.asyncDispose](); throw error;
            // ```
            let _release: Result<(), CampaignFilesError> = opened.release();
            return Err(error.into());
        }
    };
    return Ok(PreparedAttempt {
        key: opened.key,
        evidence: opened.evidence,
        number: opened_attempt.number,
        report_directory: opened_attempt.report_directory,
        scored_before: opened_attempt.scored_before,
        seeded_mutants: opened_attempt.seeded_mutants,
        lock: opened.lock,
    });
}
