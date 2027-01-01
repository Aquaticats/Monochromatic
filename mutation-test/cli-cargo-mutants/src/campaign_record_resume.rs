//! What:
//!  The resume records of a campaign attempt.
//! Why:
//!  The captured TypeScript has no `campaign-resume.ts`;
//!  its resume record reader and writer is exported `openAttempt` in `campaign-attempt.ts`,
//!  which reads earlier scored names,
//!  creates the next attempt,
//!  records the protocol and seeds the names cargo-mutants must leave out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const attempt = await openAttempt({ evidence, inherited });
//! ```

/// What:
///  `CampaignRecordError` is the shared failure type returned while opening an attempt.
/// Why:
///  A missing or stale evidence entry must keep its Node error code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  The ledger reads earlier scored names,
///  merges inherited names,
///  creates the attempt directory and seeds the next attempt.
/// Why:
///  Opening an attempt combines those record steps in the documented order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // createAttemptDirectory, mergeScoredNames, readScoredNames, seedScoredNames
/// ```
use crate::campaign_record_ledger::{
    create_attempt_directory,
    read_scored_names,
    seed_scored_names,
};
/// What:
///  `record_started_marker_protocol` writes the per-attempt protocol record before seeding starts.
/// Why:
///  The protocol record tells a later reader which runner started this attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recordStartedMarkerProtocol(attempt.path);
/// ```
use crate::campaign_record_protocol::record_started_marker_protocol;
/// What:
///  `ScoredNames` and `scored_count` are the scored record and its total.
/// Why:
///  The opened attempt reports how many earlier names it leaves out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ScoredNames
/// ```
use crate::campaign_record_scored_names::{
    ScoredNames,
    merge_scored_names,
    scored_count,
};

/// What:
///  `OpenedAttempt` is the resume record of the next attempt directory.
///       Its `report_directory` owns the path text because callers keep it for the container mount,
///  and `number` and `seeded_mutants` are `usize` because they count list positions (siblings `u32`,
///  `i64`).
/// Why:
///  The campaign runner needs the attempt number,
///  report directory,
///  earlier scored names and seeded count before starting a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedAttempt = {
///   readonly number: number;
///   readonly reportDirectory: string;
///   readonly scoredBefore: ScoredNames;
///   readonly seededMutants: number;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenedAttempt {
    /// What:
    ///  `number: usize` is the attempt number counted from one.
    /// Why:
    ///  The exit record names which attempt ran.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number: 1
    /// ```
    pub number: usize,
    /// What:
    ///  `report_directory: String` owns the attempt's report path.
    ///       `String` owns the joined path because the container bind-mounts it after the call (sibling `&str` borrows).
    /// Why:
    ///  The container writes cargo-mutants output through this bind-mounted directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportDirectory: '<root>/attempt-001'
    /// ```
    pub report_directory: String,
    /// What:
    ///  `scored_before: ScoredNames` owns the names earlier attempts scored by outcome.
    /// Why:
    ///  A new attempt seeds every earlier scored name so none is scored again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scoredBefore: ScoredNames
    /// ```
    pub scored_before: ScoredNames,
    /// What:
    ///  `seeded_mutants: usize` is the number of names this attempt leaves out.
    /// Why:
    ///  The exit record and resume message report how many mutants were skipped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seededMutants: number
    /// ```
    pub seeded_mutants: usize,
}

/// What:
///  `open_attempt(evidence: &str, inherited: Option<&ScoredNames>) -> Result<OpenedAttempt, CampaignRecordError>` opens and seeds the next attempt.
///       `&str` borrows the evidence path,
///  `Option<&ScoredNames>` borrows optional pass-one names and the returned record owns the attempt data.
/// Why:
///  The campaign runner opens its next attempt before creating a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = await openAttempt({ evidence, inherited });
/// ```
pub fn open_attempt(
    evidence: &str,
    inherited: Option<&ScoredNames>,
) -> Result<OpenedAttempt, CampaignRecordError> {
    // What: Read the names earlier attempts scored.
    // Why:  Every already scored mutant must be left out of this attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scoredBefore = await readScoredNames(evidence);
    // ```
    let scored_before = read_scored_names(evidence)?;
    // What: Create the list of name records to merge for seeding.
    // Why:  Earlier attempt names and optional inherited names form the seed union.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [scoredBefore];
    // ```
    let mut parts: Vec<ScoredNames> = Vec::new();
    // What: Clone the earlier scored record into the merge parts.
    // Why:  The opened attempt also returns the original scored record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(scoredBefore);
    // ```
    parts.push(scored_before.clone());
    // What: Check whether the caller supplied names from another pass.
    // Why:  Pass two also leaves out pass one's caught and unviable names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (inherited !== undefined) parts.push(inherited);
    // ```
    if let Some(inherited_names) = inherited {
        parts.push(inherited_names.clone());
    }
    // What: Merge every part into the seeded name record.
    // Why:  Each mutant name appears once regardless of how many lists held it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seeded = mergeScoredNames(parts);
    // ```
    let seeded = merge_scored_names(&parts);
    // What: Create the next numbered attempt directory.
    // Why:  The container bind-mounts this attempt's report directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await createAttemptDirectory(evidence);
    // ```
    let attempt = create_attempt_directory(evidence)?;
    // What: Write the started-marker protocol record into the new attempt directory.
    // Why:  It must exist before seeding or anything can start,
    //  so the attempt is told from one an older runner made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recordStartedMarkerProtocol(attempt.path);
    // ```
    record_started_marker_protocol(&attempt.path)?;
    // What: Count the mutants this attempt leaves out.
    // Why:  Only a nonzero count creates the report directory and seed file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seededMutants = scoredCount(seeded);
    // ```
    let seeded_mutants = scored_count(&seeded);
    // What: Check whether any earlier or inherited names exist.
    // Why:  A first attempt has no seeded list and leaves its report directory to the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (scoredCount(seeded) > 0) await seedScoredNames({ attemptDirectory: attempt.path, names: seeded });
    // ```
    if seeded_mutants > 0 {
        seed_scored_names(&attempt.path, &seeded)?;
    }
    // What: `Ok(OpenedAttempt { ... })` wraps the next attempt record in the success variant.
    // Why:  The runner uses these fields to start and record the attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { number: attempt.number, reportDirectory: attempt.path, scoredBefore, seededMutants };
    // ```
    return Ok(OpenedAttempt {
        number: attempt.number,
        report_directory: attempt.path,
        scored_before,
        seeded_mutants,
    });
}
