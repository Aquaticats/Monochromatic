//! What:
//!  The two facts of `RouteFacts` that are no machine fact of this route:
//!  the checkout's covered entry,
//!  and Sanoid's coverage comparison,
//!  beside the cancel command's one fact and the boot setup's,
//!  which are read.
//! Why:
//!  Plan steps 19 and 20 own the entry and the comparison,
//!  and their own rounds read them:
//!  the underlay entry is step 19's arm,
//!  and the coverage comparison needs a `sanoid.conf` and a measured tree
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  steps 19 and 20).
//!  One value of `RouteFacts` needs all of them,
//!  so this file answers the two nobody gathered the way a report must read
//!  such a fact:
//!  as not read,
//!  with the reason naming the step that owns it.
//!  The boot setup is no longer one of those:
//!  `super::the_boot_setup_read` reads the plan's files,
//!  the machine's key-loading unit and the datasets under the checkout,
//!  and this file hands the value it answered into the tuple.
//!  The cancel command's fact is the build's own grammar,
//!  read here from the command's `usage`.
//!  A control that stood in the entry's facts by hand would claim a reading of
//!  a machine nobody made,
//!  which is why the guest arm states the same two as not read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theFactsALaterStepOwns({ account, bootSetup }); // [bootProtection, bootSetup, cancelCommand, sanoid]
//! ```

/// Where the underlay entry stands,
/// which is the gate's own file.
use crate::checkout_boot_units::BOOT_GATE_UNIT_PATH;
/// The refusal a read of the entry answers.
use crate::checkout_underlay_entry::underlay_entry_read::EntryReadRefusal;
/// What the checkout's covered entry answered,
/// and what the route requires of it.
use crate::doctor_zfs_route::boot_protection_checks::BootProtectionFacts;
/// The boot setup's facts,
/// which the gather read from this machine's places and pool.
use crate::doctor_zfs_route::boot_setup_facts::BootSetupFacts;
/// The cancel command's word and its usage line.
use crate::doctor_zfs_route::cancel_command_checks::CancelCommandFacts;
/// The three states a report keeps apart.
use crate::doctor_zfs_route::check_outcome::CheckOutcome;
/// Sanoid's coverage comparison as the coverage folder answered it.
use crate::doctor_zfs_route::sanoid_report::SanoidReport;
/// The command's own grammar,
/// which is the one fact its line reads.
use crate::worktree_clone_removal_cancel::cancel_arguments::{
    CANCEL_COMMAND_WORD,
    usage,
};
/// An owned path,
/// which the entry's facts name.
use std::path::PathBuf;

/// Why the covered entry is not read here.
const THE_ENTRY_IS_A_LATER_STEPS_FACT: &str = "this gather reads the machine's own route facts, and the checkout's covered entry is plan step 19's to read";

/// Why the coverage comparison is not made here.
const THE_COMPARISON_IS_A_LATER_STEPS_FACT: &str = "this gather reads the machine's own route facts, and Sanoid's coverage is plan step 20's to compare";

/// What:
///  Everything this file is handed:
///  the account a report is about,
///  and the boot setup's facts,
///  which the gather read.
/// Why:
///  The account is what the kernel judges a delegation against,
///  and the boot setup travels in because its read needs the pool,
///  the places and the layout the gather already holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFactsALaterStepOwns = { account: number; bootSetup: BootSetupFacts };
/// ```
pub(crate) struct TheFactsALaterStepOwns {
    /// The account this report is about.
    pub account: u32,
    /// The boot setup's facts,
    /// read from this machine's places and pool.
    pub boot_setup: BootSetupFacts,
}

/// What:
///  The four facts plan steps 19 and 20 own:
///  two stated as not read,
///  the cancel command's read from the build's own grammar,
///  and the boot setup the caller read.
/// Why:
///  One `RouteFacts` value is what the report takes,
///  so the gather answers all four rather than leaving a value its checks
///  cannot read,
///  and each fact already read is handed through rather than read twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theFactsALaterStepOwns({ account, bootSetup });
/// ```
pub(crate) fn the_facts_a_later_step_owns(
    input: TheFactsALaterStepOwns
) -> (
    BootProtectionFacts,
    BootSetupFacts,
    CancelCommandFacts,
    SanoidReport,
) {
    // What:     the covered entry as not read, with the step that owns the read named.
    // Why:      A pass on an entry nobody read would tell a person the checkout is protected.
    let protection: BootProtectionFacts = BootProtectionFacts {
        entry: Err(EntryReadRefusal::Call {
            what: "the entry",
            path: PathBuf::from(BOOT_GATE_UNIT_PATH),
            reason: String::from(THE_ENTRY_IS_A_LATER_STEPS_FACT),
        }),
        wanted_owner: input.account,
    };
    // What:     the cancel command's word and usage line, which the build carries.
    // Why:      The line's only fact is the built command, so a value stating another word would report a command nobody ships.
    let cancel: CancelCommandFacts = CancelCommandFacts {
        word: String::from(CANCEL_COMMAND_WORD),
        usage_line: String::from(usage().lines().next().unwrap_or(CANCEL_COMMAND_WORD)),
    };
    // What:     the coverage comparison as not made, with the step that owns it named.
    // Why:      An empty comparison would pass a machine nobody compared.
    let sanoid: SanoidReport = SanoidReport::new(
        CheckOutcome::Unknown {
            reason: String::from(THE_COMPARISON_IS_A_LATER_STEPS_FACT),
        },
        Vec::new(),
    );
    return (protection, input.boot_setup, cancel, sanoid);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_facts_a_later_step_owns_tests.rs"]
mod tests;
