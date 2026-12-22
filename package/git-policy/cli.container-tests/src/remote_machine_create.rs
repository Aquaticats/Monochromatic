//! One round's create:
//! reuse its machine,
//! refuse a sibling,
//! or make it.

use crate::guest_options_backend::{GuestBackend, GuestBackendKind, kind_word};
use crate::guest_options_error::GuestDriverError;
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_machine_error::RentedMachineError;
use crate::remote_machine_listing::{
    MachinesOfThePrefixListing, refusal_of_a_listing_that_could_not_be_read,
    machines_of_the_prefix_listed,
};
use crate::remote_machine_machines_of_a_round::{
    machines_of_the_prefix_other_than, prefix_of_the_machines_name,
    refusal_of_a_machine_of_the_prefix_standing,
};
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
use crate::remote_machine_recipe_step::run_guest_recipe_step;
use crate::rented_options_machine_size::gate_machine_size_words;

/// Why a create call made no machine.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RemoteMachineCreateFailure {
    Refusal(RentedMachineError),
    Recipe(GuestDriverError),
}

impl RemoteMachineCreateFailure {
    /// The stable JavaScript class name this failure corresponds to.
    pub fn name(&self) -> &'static str {
        return match self {
            RemoteMachineCreateFailure::Refusal(error) => error.name(),
            RemoteMachineCreateFailure::Recipe(_) => "GuestDriverError",
        };
    }

    /// The refusal sentence.
    pub fn message(&self) -> &str {
        return match self {
            RemoteMachineCreateFailure::Refusal(error) => error.message(),
            RemoteMachineCreateFailure::Recipe(error) => error.message(),
        };
    }
}

impl std::fmt::Display for RemoteMachineCreateFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return formatter.write_str(self.message());
    }
}

impl std::error::Error for RemoteMachineCreateFailure {}

fn create_words_for(backend: &GuestBackend) -> Vec<String> {
    let kind = match backend.kind {
        GuestBackendKind::Beam => crate::rented_options_guest_backend_kind::GuestBackendKind::Beam,
        GuestBackendKind::Gcloud => {
            crate::rented_options_guest_backend_kind::GuestBackendKind::Gcloud
        }
        GuestBackendKind::Libvirt => {
            crate::rented_options_guest_backend_kind::GuestBackendKind::Libvirt
        }
        GuestBackendKind::LocalBeamGcloud => {
            crate::rented_options_guest_backend_kind::GuestBackendKind::LocalBeamGcloud
        }
        GuestBackendKind::Ovh => crate::rented_options_guest_backend_kind::GuestBackendKind::Ovh,
    };
    return gate_machine_size_words(kind);
}

/// Make the machine when no machine of the round's prefix stands.
pub fn make_the_machine_when_none_is_listed<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    create_words: Option<&[String]>,
    report: &mut dyn FnMut(&str),
) -> Result<bool, RemoteMachineCreateFailure> {
    let prefix: String = prefix_of_the_machines_name(chosen.name.as_str())
        .map_err(RemoteMachineCreateFailure::Refusal)?;
    let listing: MachinesOfThePrefixListing =
        machines_of_the_prefix_listed(runner, prefix.as_str(), backend);
    let names: Vec<String> = match listing {
        MachinesOfThePrefixListing::Unreadable(unreadable) => {
            return Err(RemoteMachineCreateFailure::Refusal(
                RentedMachineError::new(refusal_of_a_listing_that_could_not_be_read(
                    chosen.name.as_str(),
                    &unreadable,
                )),
            ));
        }
        MachinesOfThePrefixListing::Read { names } => names,
    };
    let other_machines: Vec<String> =
        machines_of_the_prefix_other_than(names.as_slice(), chosen.name.as_str());
    let backend_word: &str = kind_word(backend.kind);
    if !other_machines.is_empty() {
        return Err(RemoteMachineCreateFailure::Refusal(
            RentedMachineError::new(refusal_of_a_machine_of_the_prefix_standing(
                other_machines.as_slice(),
                prefix.as_str(),
                backend.mvm_argument_words.as_slice(),
                backend_word,
            )),
        ));
    }
    if names.iter().any(|name| return name == &chosen.name) {
        let listed: String = format!(
            "git-policy rented machine: '{}' is listed already on the {backend_word} backend, so this call uses it",
            chosen.name
        );
        report(listed.as_str());
        return Ok(false);
    }
    let making: String = format!(
        "git-policy rented machine: making '{}' on the {backend_word} backend",
        chosen.name
    );
    report(making.as_str());
    let computed: Vec<String> = match create_words {
        Some(words) => words.to_vec(),
        None => create_words_for(backend),
    };
    run_guest_recipe_step(
        runner,
        chosen.name.as_str(),
        chosen.log_dir.as_str(),
        "create",
        computed.as_slice(),
        backend,
    )
    .map_err(RemoteMachineCreateFailure::Recipe)?;
    return Ok(true);
}
