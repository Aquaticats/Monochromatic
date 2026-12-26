//! One destroy call over the named round's machines or every machine of its prefix.

/// Import the guest backend record and its kind word,
/// which decide how the backend's destroy and list commands are spelled.
use crate::guest_options_backend::{
    GuestBackend,
    kind_word,
};
/// Import the guest facts record naming the guest the destroy call works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the rented machine refusal type a failed destroy answers with.
use crate::remote_machine_error::RentedMachineError;
/// Import the prefix listing reader and its refusal,
/// which tell which machines of the round still stand.
use crate::remote_machine_listing::{
    MachinesOfThePrefixListing,
    machines_of_the_prefix_listed,
    refusal_of_a_destroys_listing_that_could_not_be_read,
};
/// Import the report line builders and the prefix cutter that spell what a destroy did to each machine of the round.
use crate::remote_machine_machines_of_a_round::{
    line_of_a_machine_of_the_round_already_gone,
    line_of_a_machine_of_the_round_that_failed_to_end,
    line_of_a_machine_that_failed_to_end,
    line_of_ending_a_machine,
    line_of_ending_every_machine_of_the_prefix,
    line_of_machines_of_the_round_still_standing,
    line_of_machines_still_standing,
    line_of_nothing_left_after_a_step_that_failed,
    line_of_nothing_of_the_prefix_left,
    line_of_nothing_of_the_round_left,
    line_of_nothing_of_the_round_left_after_a_step_that_failed,
    prefix_of_the_machines_name,
};
/// Import the builder that names the checks machine belonging to one gate machine.
use crate::remote_verdict_checks_machine::checks_machine_name_of;
/// Import the injectable program runner trait the destroy commands run through.
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the recipe step runner that a destroy call runs after the machines are ended.
use crate::remote_machine_recipe_step::run_guest_recipe_step;

/// What:
///  `const MACHINES_STILL_STANDING_STATUS: i32 = 1` is the `i32` exit status a destroy call answers when machines of the round's prefix still stand afterwards.
///  Its siblings `u8` and `u32` cannot carry a status through the callers' `i32` seam.
/// Why:
///  callers and tests read this status to tell a clean end from a machine that outlived its destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINES_STILL_STANDING_STATUS = 1;
/// ```
const MACHINES_STILL_STANDING_STATUS: i32 = 1;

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

/// Read the round's listed names,
/// or a sentence saying the listing could not be read.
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

/// Destroy the one machine a gate call drove and prove it gone.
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

/// What:
///  `struct FailedDestroy` holds the name of one machine whose destroy did not prove it gone and the reason its destroy gave.
/// Why:
///  the destroy loop reports every failed machine by name after it tried each one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FailedDestroy = { name: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct FailedDestroy {
    /// The machine name the provider gave that the destroy could not prove gone.
    name: String,
    /// The sentence the destroy command or provider answered for that machine.
    reason: String,
}

/// What:
///  `fn read_names` lists the machines of one round prefix through the runner and turns an unreadable listing into a refusal naming the prefix.
/// Why:
///  destroy never treats an unreadable listing as "none standing";
///  it refuses before ending anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readNames(runner, prefix, backend): string[] { ... }
/// ```
fn read_names<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    prefix: &str,
    backend: &GuestBackend,
) -> Result<Vec<String>, RentedMachineError> {
    match machines_of_the_prefix_listed(runner, prefix, backend) {
        MachinesOfThePrefixListing::Read {
            names,
        } => return Ok(names),
        MachinesOfThePrefixListing::Unreadable(unreadable) => {
            return Err(RentedMachineError::new(
                refusal_of_a_destroys_listing_that_could_not_be_read(prefix, &unreadable),
            ));
        }
    }
}

/// Which machines a destroy call ends.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DestroyChoice {
    /// The named gate machine and the checks machine named after it,
    /// and nothing else of the prefix.
    Named(
        /// The gate machine's name.
        String,
    ),
    /// Every machine whose name begins the round's prefix,
    /// selected only by the explicit `--all` word.
    AllOfPrefix(
        /// The round's two letters and the hyphen.
        String,
    ),
}

/// End one target machine when the listing holds it,
/// or say that it never was or is already gone.
fn end_a_named_target<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    target: &str,
    round_name: &str,
    prefix: &str,
    listed_before: &[String],
    backend: &GuestBackend,
    backend_word: &str,
    chosen: &GuestFacts,
    report: &mut dyn FnMut(&str),
    failed: &mut Vec<FailedDestroy>,
) -> usize {
    if !listed_before.iter().any(|name| return name == target) {
        report(
            line_of_a_machine_of_the_round_already_gone(
                target,
                round_name,
                prefix,
                backend_word,
            )
            .as_str(),
        );
        return 0;
    }
    report(line_of_ending_a_machine(target, prefix, backend_word).as_str());
    if let Err(error) = run_guest_recipe_step(
        runner,
        target,
        chosen.log_dir.as_str(),
        "destroy",
        &[],
        backend,
        report,
    ) {
        let reason: String = String::from(error.message());
        failed.push(FailedDestroy {
            name: target.to_owned(),
            reason: reason.clone(),
        });
        report(
            line_of_a_machine_of_the_round_that_failed_to_end(
                target,
                reason.as_str(),
                backend_word,
            )
            .as_str(),
        );
        return 0;
    }
    return 1;
}

/// End the named round's gate machine and its checks machine,
/// and prove neither is left standing.
fn destroy_the_named_round<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    name: &str,
    report: &mut dyn FnMut(&str),
) -> Result<i32, RentedMachineError> {
    let prefix: String = prefix_of_the_machines_name(name)?;
    let listed_before: Vec<String> = read_names(runner, prefix.as_str(), backend)?;
    let backend_word: &str = kind_word(backend.kind);
    let targets: Vec<String> = vec![name.to_owned(), checks_machine_name_of(name)];
    let mut failed: Vec<FailedDestroy> = Vec::new();
    let mut ended: usize = 0;
    for target in &targets {
        ended = ended.saturating_add(end_a_named_target(
            runner,
            target.as_str(),
            name,
            prefix.as_str(),
            listed_before.as_slice(),
            backend,
            backend_word,
            chosen,
            report,
            &mut failed,
        ));
    }
    let listed_after: Vec<String> = read_names(runner, prefix.as_str(), backend)?;
    let still_standing: Vec<String> = listed_after
        .iter()
        .filter(|listed| return targets.iter().any(|target| return target == *listed))
        .cloned()
        .collect();
    if !still_standing.is_empty() {
        report(
            line_of_machines_of_the_round_still_standing(
                name,
                prefix.as_str(),
                still_standing.as_slice(),
                ended,
                backend.mvm_argument_words.as_slice(),
                backend_word,
            )
            .as_str(),
        );
        return Ok(MACHINES_STILL_STANDING_STATUS);
    }
    if !failed.is_empty() {
        let failed_names: Vec<String> = failed
            .iter()
            .map(|entry| return entry.name.clone())
            .collect();
        report(
            line_of_nothing_of_the_round_left_after_a_step_that_failed(
                name,
                prefix.as_str(),
                failed_names.as_slice(),
                ended,
                backend_word,
            )
            .as_str(),
        );
        return Ok(MACHINES_STILL_STANDING_STATUS);
    }
    report(
        line_of_nothing_of_the_round_left(name, prefix.as_str(), ended, backend_word).as_str(),
    );
    return Ok(0);
}

/// End every machine of one prefix and read the listing again.
fn destroy_every_machine_of_the_prefix<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    prefix: &str,
    report: &mut dyn FnMut(&str),
) -> Result<i32, RentedMachineError> {
    let names: Vec<String> = read_names(runner, prefix, backend)?;
    let backend_word: &str = kind_word(backend.kind);
    report(
        line_of_ending_every_machine_of_the_prefix(prefix, names.as_slice(), backend_word)
            .as_str(),
    );
    let mut failed: Vec<FailedDestroy> = Vec::new();
    for name in &names {
        report(line_of_ending_a_machine(name.as_str(), prefix, backend_word).as_str());
        if let Err(error) = run_guest_recipe_step(
            runner,
            name.as_str(),
            chosen.log_dir.as_str(),
            "destroy",
            &[],
            backend,
            report,
        ) {
            let reason: String = String::from(error.message());
            failed.push(FailedDestroy {
                name: name.clone(),
                reason: reason.clone(),
            });
            report(
                line_of_a_machine_that_failed_to_end(name.as_str(), reason.as_str(), backend_word)
                    .as_str(),
            );
        }
    }
    let names_after: Vec<String> = read_names(runner, prefix, backend)?;
    let ended: usize = names.len().saturating_sub(failed.len());
    if !names_after.is_empty() {
        report(
            line_of_machines_still_standing(
                prefix,
                names_after.as_slice(),
                ended,
                backend.mvm_argument_words.as_slice(),
                backend_word,
            )
            .as_str(),
        );
        return Ok(MACHINES_STILL_STANDING_STATUS);
    }
    if !failed.is_empty() {
        let failed_names: Vec<String> = failed
            .iter()
            .map(|entry| return entry.name.clone())
            .collect();
        report(
            line_of_nothing_left_after_a_step_that_failed(
                prefix,
                failed_names.as_slice(),
                ended,
                backend_word,
            )
            .as_str(),
        );
        return Ok(MACHINES_STILL_STANDING_STATUS);
    }
    report(line_of_nothing_of_the_prefix_left(prefix, ended, backend_word).as_str());
    return Ok(0);
}

/// End the machines a destroy call selected and read the listing again.
pub fn destroy_the_machines_of_the_round<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    choice: &DestroyChoice,
    report: &mut dyn FnMut(&str),
) -> Result<i32, RentedMachineError> {
    return match choice {
        DestroyChoice::Named(name) => {
            destroy_the_named_round(runner, chosen, backend, name.as_str(), report)
        }
        DestroyChoice::AllOfPrefix(prefix) => {
            destroy_every_machine_of_the_prefix(runner, chosen, backend, prefix.as_str(), report)
        }
    };
}
