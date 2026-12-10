//! What:
//!  The four facts of `RouteFacts` that plan steps 19 and 20 own:
//!  the checkout's covered entry and the boot setup,
//!  which this file is handed,
//!  the cancel command's word and usage line,
//!  read from the build's own grammar,
//!  and Sanoid's coverage comparison,
//!  which is the one of the four still stated as not read.
//! Why:
//!  Plan step 20 owns the coverage comparison,
//!  and its round needs a `sanoid.conf` and a measured tree (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 20),
//!  so one value of `RouteFacts` needs it and this file answers it the way a report must read such a fact:
//!  as not read,
//!  with the reason naming the step that owns it.
//!  The other three are handed through rather than read again:
//!  `super::the_covered_entry_read` reads the entry at the checkout path,
//!  `super::the_boot_setup_read` reads the plan's files,
//!  the machine's key-loading unit and the datasets under the checkout,
//!  and the cancel command's fact is the build's own grammar,
//!  read here from the command's `usage`.
//!  A fact already read is handed in,
//!  so no line can judge a state another line already read,
//!  and no control standing in one of them by hand is needed any more:
//!  each is what the gather answered.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theFactsALaterStepOwns({ protection, bootSetup }); // [bootProtection, bootSetup, cancelCommand, sanoid]
//! ```

/// What the checkout's covered entry answered,
/// and the account the route requires it to belong to.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::boot_protection_checks::BootProtectionFacts;
/// The boot setup's facts,
/// which the gather read from this machine's places and pool.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::boot_setup_facts::BootSetupFacts;
/// The cancel command's word and its usage line.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::cancel_command_checks::CancelCommandFacts;
/// The three states a report keeps apart.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
/// Sanoid's coverage comparison as the coverage folder answered it.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::sanoid_report::SanoidReport;
/// The command's own grammar,
/// which is the one fact its line reads.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::{
    CANCEL_COMMAND_WORD,
    usage,
};

/// Why the coverage comparison is not made here.
const THE_COMPARISON_IS_A_LATER_STEPS_FACT: &str = "this gather reads the machine's own route facts, and Sanoid's coverage is plan step 20's to compare";

/// What:
///  Everything this file is handed:
///  the covered entry's facts and the boot setup's,
///  each of which another read of this folder answered.
/// Why:
///  Both are read through the places and seams the gather already holds,
///  so they travel in rather than being read a second time here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFactsALaterStepOwns = { protection: BootProtectionFacts; bootSetup: BootSetupFacts };
/// ```
pub(crate) struct TheFactsALaterStepOwns {
    /// The checkout's covered entry,
    /// read at the checkout path the route's layout names.
    pub protection: BootProtectionFacts,
    /// The boot setup's facts,
    /// read from this machine's places and pool.
    pub boot_setup: BootSetupFacts,
}

/// What:
///  The four facts plan steps 19 and 20 own:
///  the entry and the boot setup the caller read,
///  the cancel command's read from the build's own grammar,
///  and the coverage comparison stated as not read.
/// Why:
///  One `RouteFacts` value is what the report takes,
///  so the gather answers all four rather than leaving a value its checks cannot read,
///  and each fact already read is handed through rather than read twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theFactsALaterStepOwns({ protection, bootSetup });
/// ```
pub(crate) fn the_facts_a_later_step_owns(
    input: TheFactsALaterStepOwns
) -> (
    BootProtectionFacts,
    BootSetupFacts,
    CancelCommandFacts,
    SanoidReport,
) {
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
    // What:     the four facts in the order `RouteFacts` takes them, two of them the values this call was handed.
    // Why:      The report prints these in one order, and a second reading here would let a line judge a state another
    //           line already read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [protection, bootSetup, cancel, sanoid];
    // ```
    return (input.protection, input.boot_setup, cancel, sanoid);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_facts_a_later_step_owns_tests.rs"]
mod tests;
