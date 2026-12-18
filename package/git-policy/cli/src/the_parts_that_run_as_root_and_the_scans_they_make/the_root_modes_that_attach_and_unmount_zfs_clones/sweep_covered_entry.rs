//! What:
//!  The checkout's covered entry as a sweep's head reads it:
//!  one read of the entry,
//!  the account the entry must belong to,
//!  the verdict those two make,
//!  and the refusal an answer that proves the entry unprotected answers with.
//! Why:
//!  The project's answers make the kernel's immutable flag a prerequisite of automated attach,
//!  and the plan's step 19 builds the verdict for exactly that
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 19,
//!  "The immutable covered entry of the checkout underlay,
//!  verified before automated attach and after reimport or rollback";
//!  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Checkout boot mount protection").
//!  A sweep that attached a clone under a checkout path the account may rename,
//!  while it is unmounted,
//!  would serve that clone wherever the path points once the substitution is made,
//!  which is the hazard the decision names.
//!  The account the route requires the entry to belong to is the account of the folder that holds the checkout,
//!  because the design's measured condition is that the entry is the account's
//!  and every folder above the entry's parent is one the account cannot write
//!  (`/home/user` is that account's directory,
//!  and `/home` is root's).
//!  No configuration key pins a user id in this build,
//!  and the sweep runs as root,
//!  so the folder holding the checkout is the one live answer to whose account it is.
//!  Which answers refuse,
//!  and why:
//!
//! - `Protected` admits the attach.
//! - An entry that is no directory,
//!   one whose flag is clear,
//!   one another account owns,
//!   and a proof the filesystem cannot make all refuse it with the verdict's own sentence:
//!   the design's `unknown` admits nothing,
//!   which is what the pool's and the checkout's three states already do.
//! - A mount standing at the checkout path only reports.
//!   A mount holds the path,
//!   so the account can neither rename nor remove it while the mount stands,
//!   and the verdict says of the flag that it is read while the checkout is unmounted.
//!   The sweep walks the mounted checkout to reach its slots,
//!   so the mount answer is the one a sweep meets whenever its own prerequisites hold,
//!   and refusing it would refuse every attach the route exists for.
//!   The limit that leaves is stated as
//!   "The checkout's covered entry verified before the first attach" in `package/git-policy/cli/SPEC.md`:
//!   the sweep cannot prove the flag while the checkout is mounted,
//!   so a boot's gate reports the reading,
//!   and the protection is due before the checkout's own mount.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ok = theSweepChecksTheCoveredEntry('/home/user/Monochromatic', entry); // throws a refusal, or nothing
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_read::{
    CoveredEntryFacts,
    EntryReader,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_verdict::{
    UnderlayVerdict,
    UnprotectedReason,
    verify,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_refusals::ProbeRefusal;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Module tag for diagnostics.
const TAG: &str = "sweepCoveredEntry";

/// What:
///  The account the checkout's covered entry must belong to:
///  the account of the folder that holds the checkout.
/// Why:
///  the verdict compares the entry's owner with this one,
///  and a check that compared it with the reading process's own account would compare root with the account,
///  so it would refuse the account-owned entry the route serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const account = theRequiredOwner('/home/user/Monochromatic'); // 1000
/// ```
///
/// # Errors
/// The checkout path has no folder holding it,
/// or that folder cannot be read.
pub(crate) fn the_required_owner(checkout: &Path) -> Result<u32, ProbeRefusal> {
    let holder: &Path = match checkout.parent() {
        Some(holder) => holder,
        None => {
            return Err(ProbeRefusal::TheAccountHoldingTheCheckout {
                checkout: checkout.to_path_buf(),
                reason: String::from("the path has no folder holding it"),
            });
        }
    };
    return match std::fs::metadata(holder) {
        Ok(facts) => Ok(facts.uid()),
        Err(error) => Err(ProbeRefusal::TheAccountHoldingTheCheckout {
            checkout: checkout.to_path_buf(),
            reason: error.to_string(),
        }),
    };
}

/// What:
///  The refusal one verdict answers an attach with,
///  or nothing when it admits one.
/// Why:
///  the three answers are the verdict's and not this file's,
///  and the one that speaks about nothing is neither a pass nor a failure:
///  it is kept apart here,
///  so a reader sees which answer stops an attach and which only reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = whyTheEntryRefusesAnAttach(verify(facts, account), facts); // a refusal | null
/// ```
fn why_the_entry_refuses_an_attach(
    verdict: &UnderlayVerdict,
    facts: &CoveredEntryFacts,
) -> Option<ProbeRefusal> {
    return match verdict {
        UnderlayVerdict::Protected => None,
        // A mount at the path holds it, so the account can neither rename nor remove it while the mount stands. The
        // verdict says the flag is read while the checkout is unmounted, so this answer reports rather than refuses.
        UnderlayVerdict::Unprotected(UnprotectedReason::MountedOver) => None,
        UnderlayVerdict::Unprotected(_) | UnderlayVerdict::Unproven(_) => {
            Some(ProbeRefusal::TheCoveredEntryIs {
                sentence: verdict.message(facts),
            })
        }
    };
}

/// What:
///  Read the covered entry at this checkout path,
///  and refuse the attach when the reading does not prove the entry protected.
/// Why:
///  A sweep reads no clone's mount intent and attaches nothing until this answers,
///  so a boot whose protection is gone files no receipt and publishes no readiness,
///  and a person reads the verdict's own sentence in the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theSweepChecksTheCoveredEntry('/home/user/Monochromatic', liveEntryReader);
/// ```
///
/// # Errors
/// The entry could not be read,
/// the account holding the checkout could not be read,
/// or the reading proves the entry unprotected.
pub(super) fn the_sweep_checks_the_covered_entry(
    checkout: &Path,
    entry: &dyn EntryReader,
) -> Result<(), ProbeRefusal> {
    let facts: CoveredEntryFacts = match entry.read(checkout) {
        Ok(facts) => facts,
        Err(refusal) => {
            let sentence: String = refusal.message();
            warn(TAG, sentence.as_str());
            return Err(ProbeRefusal::TheCoveredEntryIs {
                sentence,
            });
        }
    };
    let account: u32 = match the_required_owner(checkout) {
        Ok(account) => account,
        Err(refusal) => {
            warn(TAG, refusal.message().as_str());
            return Err(refusal);
        }
    };
    let verdict: UnderlayVerdict = verify(&facts, account);
    let line: String = verdict.line(&facts);
    if let Some(refusal) = why_the_entry_refuses_an_attach(&verdict, &facts) {
        warn(TAG, line.as_str());
        return Err(refusal);
    }
    // The answers that admit an attach still say what the reading was, so a journal holds the comparison whenever a
    // sweep read the entry rather than only when it refused.
    debug(TAG, line.as_str());
    return Ok(());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "sweep_covered_entry_tests.rs"]
mod tests;
