//! One round's destroy over every machine of its prefix.

use crate::guest_options_backend::{GuestBackend, kind_word};
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_machine_error::RentedMachineError;
use crate::remote_machine_listing::{
    MachinesOfThePrefixListing, refusal_of_a_destroys_listing_that_could_not_be_read,
    machines_of_the_prefix_listed,
};
use crate::remote_machine_machines_of_a_round::{
    line_of_a_machine_that_failed_to_end, line_of_ending_a_machine,
    line_of_machines_still_standing, line_of_nothing_left_after_a_step_that_failed,
    line_of_nothing_of_the_prefix_left, prefix_of_the_machines_name,
};
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
use crate::remote_machine_recipe_step::run_guest_recipe_step;

const MACHINES_STILL_STANDING_STATUS: i32 = 1;

#[derive(Clone, Debug, Eq, PartialEq)]
struct FailedDestroy {
    name: String,
    reason: String,
}

fn read_names<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    prefix: &str,
    backend: &GuestBackend,
) -> Result<Vec<String>, RentedMachineError> {
    match machines_of_the_prefix_listed(runner, prefix, backend) {
        MachinesOfThePrefixListing::Read { names } => return Ok(names),
        MachinesOfThePrefixListing::Unreadable(unreadable) => {
            return Err(RentedMachineError::new(
                refusal_of_a_destroys_listing_that_could_not_be_read(prefix, &unreadable),
            ));
        }
    }
}

/// End every machine of the round's prefix and read the listing again.
pub fn destroy_the_machines_of_the_round<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    report: &mut dyn FnMut(&str),
) -> Result<i32, RentedMachineError> {
    let prefix: String = prefix_of_the_machines_name(chosen.name.as_str())?;
    let names: Vec<String> = read_names(runner, prefix.as_str(), backend)?;
    let backend_word: &str = kind_word(backend.kind);
    let mut failed: Vec<FailedDestroy> = Vec::new();
    for name in &names {
        report(line_of_ending_a_machine(
            name.as_str(),
            prefix.as_str(),
            backend_word,
        ).as_str());
        if let Err(error) = run_guest_recipe_step(
            runner,
            name.as_str(),
            chosen.log_dir.as_str(),
            "destroy",
            &[],
            backend,
        ) {
            let reason: String = String::from(error.message());
            failed.push(FailedDestroy {
                name: name.clone(),
                reason: reason.clone(),
            });
            report(line_of_a_machine_that_failed_to_end(
                name.as_str(),
                reason.as_str(),
                backend_word,
            ).as_str());
        }
    }
    let names_after: Vec<String> = read_names(runner, prefix.as_str(), backend)?;
    let ended: usize = names.len().saturating_sub(failed.len());
    if !names_after.is_empty() {
        report(line_of_machines_still_standing(
            prefix.as_str(),
            names_after.as_slice(),
            ended,
            backend.mvm_argument_words.as_slice(),
            backend_word,
        ).as_str());
        return Ok(MACHINES_STILL_STANDING_STATUS);
    }
    if !failed.is_empty() {
        let failed_names: Vec<String> = failed.iter().map(|entry| return entry.name.clone()).collect();
        report(line_of_nothing_left_after_a_step_that_failed(
            prefix.as_str(),
            failed_names.as_slice(),
            ended,
            backend_word,
        ).as_str());
        return Ok(MACHINES_STILL_STANDING_STATUS);
    }
    report(line_of_nothing_of_the_prefix_left(
        prefix.as_str(),
        ended,
        backend_word,
    ).as_str());
    return Ok(0);
}
