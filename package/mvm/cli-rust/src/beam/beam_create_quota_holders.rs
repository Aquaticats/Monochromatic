//! What:
//!     Counts the running processors Beam's listing holds and names that listing's failure.
//! Why:
//!     A Beam create waiting for room prints both counts,
//!     or why they could not be read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/quota-wait.ts: beamQuotaWaitHolders
//! ```

/// Import one Beam command answer.
/// What:
///     `ProgramAnswer` holds a call's exit status,
/// streams and deadline flag.
///     Its sibling is the parsed machine listing this module counts.
/// Why:
///     Quota holder reading runs one listing and words its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_create_text::{
    listing_machines,
    machine_is_running,
    machine_vcpus,
    unprefixed_name,
};
/// Import the listing row type and its readers.
/// What:
///     `Machine` holds one readable mvm-owned Beam row,
///     and these functions read a listing answer or one row's fields.
///     Their sibling is the quota wording that prints the counts.
/// Why:
///     Quota holder counting iterates over these rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamMachine } from './backend/beam/records.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::Machine;

/// Import the quota types and caller prefix from the wording module.
/// What:
///     `QuotaWaitHolders` and `QuotaWaitHolderPart` hold the counts this module builds,
///     and `caller_prefix_of` names the prefix the caller count uses.
///     Their sibling is the waiting line that prints them.
/// Why:
///     The wording module owns these types and this module fills them from one listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { callerPrefixOf } from './backend/beam/create-failure.ts';
/// ```
use crate::beam::beam_create_quota::{
    QuotaWaitHolderPart,
    QuotaWaitHolders,
    caller_prefix_of,
};

/// Count running processors for the account and for one caller prefix.
/// What:
///     `pub(crate) fn quota_wait_holders_from_machines` sums vCPUs of running machines.
///     Its sibling is today's `beamQuotaWaitHolders`.
/// Why:
///     The waiting line names both processor counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdersFromMachines({ machines, name }) { ... }
/// ```
pub(crate) fn quota_wait_holders_from_machines(
    machines: &[Machine],
    name: &str,
) -> QuotaWaitHolders {
    // What: caller's machine-name prefix.
    // Why:  caller-processor count only includes machines whose unprefixed name begins it.
    let caller_prefix: String = caller_prefix_of(name);
    // What: processors all running mvm machines hold.
    // Why:  the line names the account total.
    let mut mvm_vcpus: f64 = 0.0;
    // What: processors running machines under the caller's prefix hold.
    // Why:  the line names the caller's part of the account total.
    let mut caller_vcpus: f64 = 0.0;
    for machine in machines {
        if !machine_is_running(machine) {
            continue;
        }
        let vcpus: f64 = machine_vcpus(machine);
        mvm_vcpus += vcpus;
        if unprefixed_name(machine).starts_with(caller_prefix.as_str()) {
            caller_vcpus += vcpus;
        }
    }
    return QuotaWaitHolders {
        caller_prefix,
        parts: vec![QuotaWaitHolderPart::Known {
            provider: String::from("Beam"),
            mvm_vcpus,
            caller_vcpus,
        }],
    };
}

/// Read Beam's machine listing answer and count running processors,
/// naming a failure as unknown.
/// What:
///     `pub(crate) fn read_quota_holders` runs one listing through the given runner,
///     answers the known counts or today's unknown clause.
///     Its sibling is today's `beamQuotaWaitHolders`.
/// Why:
///     A waiting line never fails because the listing could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function beamQuotaWaitHolders(name) { ... }
/// ```
pub(crate) fn read_quota_holders(
    name: &str,
    run_listing: &dyn Fn() -> Result<ProgramAnswer, String>,
) -> QuotaWaitHolders {
    // What: the caller's prefix, used even when the listing fails.
    // Why:  today's unknown answer still carries the prefix.
    let caller_prefix: String = caller_prefix_of(name);
    // What: the listing answer, or today's start-failure sentence.
    // Why:  both failures become the unknown reason.
    let answer: ProgramAnswer = match run_listing() {
        Ok(found) => found,
        Err(sentence) => {
            return QuotaWaitHolders {
                caller_prefix,
                parts: vec![QuotaWaitHolderPart::Unknown {
                    provider: String::from("Beam"),
                    why: sentence,
                }],
            };
        }
    };
    return match listing_machines(&answer) {
        Ok(machines) => quota_wait_holders_from_machines(machines.as_slice(), name),
        Err(why) => QuotaWaitHolders {
            caller_prefix,
            parts: vec![QuotaWaitHolderPart::Unknown {
                provider: String::from("Beam"),
                why,
            }],
        },
    };
}
