//! What:
//!  Destroy the one machine a gate call drove and prove it gone.
//! Why:
//!  A gate call that fails after making its machine must still end only that machine and report
//!  whether it destroyed it,
//!  found it already gone or could not prove it gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function destroyOneMachine(runner, chosen, backend): MachineDestroyOutcome { ... }
//! ```

/// Import the guest facts record naming the guest the destroy call works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the prefix listing reader and its listing union,
/// which tell which machines of the round still stand.
use crate::remote_machine_listing::{
    MachinesOfThePrefixListing,
    machines_of_the_prefix_listed,
};
/// Import the prefix cutter that reads the round's prefix from the machine's name.
use crate::remote_machine_machines_of_a_round::prefix_of_the_machines_name;
/// Import the recipe step runner that runs the machine's destroy step.
use crate::remote_machine_recipe_step::run_guest_recipe_step;
/// Import the guest backend record,
/// which decides how the backend's destroy and list commands are spelled.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the injectable program runner trait the destroy commands run through.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;

/// What happened when a gate call destroyed the one machine it drove.
/// Why:
///  A gate call must tell a machine it ended from one the provider already took back,
///  and from one whose destroy could not be proved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineDestroyOutcome = { kind: 'destroyed' } | { kind: 'already-gone' } | { kind: 'failed'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MachineDestroyOutcome {
    /// What:
    ///  `Destroyed` means the machine was listed,
    ///  its destroy step ran and the listing after it no longer names it.
    /// Why:
    ///  The call may stop billing and keep its own verdict.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'destroyed' };
    /// ```
    Destroyed,
    /// What:
    ///  `AlreadyGone` means the listing before the destroy named no machine of the call's name.
    /// Why:
    ///  A spot machine the provider took back costs nothing,
    ///  so it counts as destroyed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'already-gone' };
    /// ```
    AlreadyGone,
    /// What:
    ///  `Failed` names why the call could not prove the machine gone.
    /// Why:
    ///  The call must say the machine may still be billed and print the command that ends it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'failed'; reason: string };
    /// ```
    Failed {
        /// What:
        ///  `reason` is the sentence said about the listing or the destroy step.
        /// Why:
        ///  A person reads why the machine may still stand.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly reason: string;
        /// ```
        reason: String,
    },
}

/// What:
///  `fn names_of_the_round_or_reason` reads the round's listed names or builds a sentence saying the listing could not be read.
/// Why:
///  `destroy_one_machine` treats an unreadable listing as a failed destroy that names the machine and says what the listing command printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOfTheRoundOrReason(runner, prefix, chosen, backend): string[] | string { ... }
/// ```
fn names_of_the_round_or_reason<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    prefix: &str,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> Result<Vec<String>, String> {
    return match machines_of_the_prefix_listed(runner, prefix, backend) {
        MachinesOfThePrefixListing::Read {
            names,
        } => Ok(names),
        MachinesOfThePrefixListing::Unreadable(unreadable) => Err(format!(
            "could not read whether '{}' stands: {} failed and said:\n{}",
            chosen.name, unreadable.command, unreadable.said
        )),
    };
}

/// What:
///  `fn destroy_one_machine` ends the machine the gate call drove and reads the round's listing again to prove it gone.
/// Why:
///  a gate call must leave no machine billing when it stops early,
///  and must answer a failed destroy with the reason so it can print the delete command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function destroyOneMachine(runner, chosen, backend): MachineDestroyOutcome {
///   const prefix = prefixOfTheMachinesName(chosen.name);
///   const before = namesOfTheRoundOrReason(runner, prefix, chosen, backend);
///   if (!before.includes(chosen.name)) return { kind: 'already-gone' };
///   try { runGuestRecipeStep(runner, chosen.name, chosen.logDir, 'destroy', [], backend, () => {}); }
///   catch (error) { stepFailure = error.message; }
///   const after = namesOfTheRoundOrReason(runner, prefix, chosen, backend);
///   if (after.includes(chosen.name)) return { kind: 'failed', reason: stepFailure ?? '...' };
///   return { kind: 'destroyed' };
/// }
/// ```
pub fn destroy_one_machine<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> MachineDestroyOutcome {
    let prefix: String = match prefix_of_the_machines_name(chosen.name.as_str()) {
        Ok(found) => found,
        Err(error) => {
            return MachineDestroyOutcome::Failed {
                reason: String::from(error.message()),
            };
        }
    };
    let listed_before: Vec<String> =
        match names_of_the_round_or_reason(runner, prefix.as_str(), chosen, backend) {
            Ok(names) => names,
            Err(reason) => {
                return MachineDestroyOutcome::Failed {
                    reason,
                };
            }
        };
    if !listed_before.iter().any(|name| return name == &chosen.name) {
        return MachineDestroyOutcome::AlreadyGone;
    }
    let step_failure: Option<String> = match run_guest_recipe_step(
        runner,
        chosen.name.as_str(),
        chosen.log_dir.as_str(),
        "destroy",
        &[],
        backend,
        &mut |_line: &str| {},
    ) {
        Ok(()) => None,
        Err(error) => Some(String::from(error.message())),
    };
    let listed_after: Vec<String> =
        match names_of_the_round_or_reason(runner, prefix.as_str(), chosen, backend) {
            Ok(names) => names,
            Err(reason) => {
                let failed_reason: String = match step_failure {
                    Some(step) => format!("{step}; and then {reason}"),
                    None => reason,
                };
                return MachineDestroyOutcome::Failed {
                    reason: failed_reason,
                };
            }
        };
    if listed_after.iter().any(|name| return name == &chosen.name) {
        let reason: String = match step_failure {
            Some(step) => step,
            None => String::from("the listing read after the destroy still names the machine"),
        };
        return MachineDestroyOutcome::Failed {
            reason,
        };
    }
    return MachineDestroyOutcome::Destroyed;
}
