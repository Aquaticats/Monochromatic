//! One round's create:
//! reuse its machine,
//! refuse a sibling,
//! or make it.

/// Import the guest backend record and its kind,
/// which decide the machine size words and the provider listing.
use git_policy_rented_try::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    kind_word,
};
/// Import the guest driver refusal a recipe step answers with when the machine's recipe fails.
use crate::guest_options_error::GuestDriverError;
/// Import the guest facts record naming the guest and log folder this create call works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the rented machine refusal that a failed listing or create command answers with.
use crate::remote_machine_error::RentedMachineError;
/// Import the listing reader and its refusals,
/// which tell whether a machine of the round or a sibling already stands.
use crate::remote_machine_listing::{
    MachinesOfThePrefixListing,
    machines_of_the_prefix_listed,
    refusal_of_a_listing_that_could_not_be_read,
};
/// Import the prefix helpers that cut a machine's name to its round prefix and refuse a standing machine of that prefix.
use crate::remote_machine_machines_of_a_round::{
    machines_of_the_prefix_other_than,
    prefix_of_the_machines_name,
    refusal_of_a_machine_of_the_prefix_standing,
};
/// Import the injectable program runner trait the machine commands run through.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the recipe step runner that prepares the freshly created machine.
use crate::remote_machine_recipe_step::run_guest_recipe_step;
/// Import the deletion words builder,
/// the sum of this action's bounds and the bounds themselves,
/// so Google Cloud deletes a machine nobody is left to destroy.
use crate::rented_machine_delete_after::{
    RENTED_ACTION_BOUNDS,
    delete_after_words_of,
    rented_action_delete_after_milliseconds_of,
};
/// Import the machine size words builder that the create command's argument words begin with.
use crate::rented_options_machine_size::gate_machine_size_words;

/// Why a create call made no machine.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RemoteMachineCreateFailure {
    /// A refusal from the listing or create command,
    /// keeping its own class name.
    Refusal(
        /// The refusal a create step's machine listing or recipe answered with.
        RentedMachineError,
    ),
    /// A guest driver refusal from the recipe step that prepared the new machine.
    Recipe(
        /// The guest driver refusal a recipe step returned.
        GuestDriverError,
    ),
}

/// Answers the stable JavaScript class name and refusal sentence for whichever cause a create failed with.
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

/// Prints the failure's refusal sentence.
impl std::fmt::Display for RemoteMachineCreateFailure {
    /// Writes the failure's refusal sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// Marks the failure as a standard error so error bounds and `?` accept it;
/// every method has its default.
impl std::error::Error for RemoteMachineCreateFailure {}

/// What:
///  `fn create_words_for` translates the guest backend kind into the rented backend kind and returns that backend's machine-size words,
///  followed on Google Cloud by the time after which it deletes the machine.
/// Why:
///  the create call spells the machine with the same size words as the gate for that backend,
///  and a program that dies leaves a machine only Google can still end.
///  The time is fixed here:
///  a later call that finds the machine listed cannot move it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createWordsFor(backend: GuestBackend): string[] {
///   const total = rentedActionDeleteAfterMillisecondsOf(RENTED_ACTION_BOUNDS);
///   return [...gateMachineSizeWords(kindOf(backend)), ...deleteAfterWordsOf(kindOf(backend), total)];
/// }
/// ```
fn create_words_for(backend: &GuestBackend) -> Vec<String> {
    let kind = match backend.kind {
        GuestBackendKind::Beam => crate::rented_options_guest_backend_kind::GuestBackendKind::Beam,
        GuestBackendKind::Gcloud => {
            crate::rented_options_guest_backend_kind::GuestBackendKind::Gcloud
        }
        GuestBackendKind::Libvirt => {
            crate::rented_options_guest_backend_kind::GuestBackendKind::Libvirt
        }
        GuestBackendKind::AsksEachPlaceInTurn => {
            crate::rented_options_guest_backend_kind::GuestBackendKind::AsksEachPlaceInTurn
        }
        GuestBackendKind::Ovh => crate::rented_options_guest_backend_kind::GuestBackendKind::Ovh,
    };
    // What: `let mut` declares a list that may grow, TS's `const words = [...]` then `push`.
    // Why:  the size words come first, then the deletion words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = gateMachineSizeWords(kind);
    // ```
    let mut words: Vec<String> = gate_machine_size_words(kind);
    // What: `as f64` turns the integer sum into TS's `number`, which the words builder takes.
    //  `.extend(...)` is TS's `push(...list)`.
    // Why:  the builder adds nothing for a provider other than Google Cloud.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(...deleteAfterWordsOf(kind, rentedActionDeleteAfterMillisecondsOf(RENTED_ACTION_BOUNDS)));
    // ```
    let milliseconds: f64 = rented_action_delete_after_milliseconds_of(RENTED_ACTION_BOUNDS) as f64;
    words.extend(delete_after_words_of(kind, milliseconds));
    return words;
}

/// Make the machine when no machine of the round's prefix stands.
pub fn make_the_machine_when_none_is_listed<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    create_words: Option<&[String]>,
    report: &mut dyn FnMut(&str),
) -> Result<bool, RemoteMachineCreateFailure> {
    // `None` is an absent optional:
    // no other machine may stand.
    return make_the_machine_beside(runner, chosen, backend, create_words, None, report);
}

/// What:
///  `make_the_machine_beside` makes the machine as the function above does,
///  and lets one other machine of the prefix stand when its name is given.
///  `Option<&str>` is a lent name or nothing.
/// Why:
///  a gate keeps a second machine for its checks,
///  and only that call may find the gate machine standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheMachineBeside(runner, chosen, backend, createWords, beside: string | undefined, report): boolean
/// ```
pub fn make_the_machine_beside<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    create_words: Option<&[String]>,
    beside: Option<&str>,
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
        MachinesOfThePrefixListing::Read {
            names,
        } => names,
    };
    // `mut` because the machine beside this one is taken out of the list.
    let mut other_machines: Vec<String> =
        machines_of_the_prefix_other_than(names.as_slice(), chosen.name.as_str());
    // `retain` keeps the items the closure `|other| ...` says yes to;
    // `Some(...)` is the present optional.
    other_machines.retain(|other| return Some(other.as_str()) != beside);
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
    return make_the_machine_after_a_listing(runner, chosen, backend, create_words, report);
}

/// What:
///  `make_the_machine_after_a_listing` creates one machine when the call already read
///  a prefix listing that named no machine of this round.
/// Why:
///  the gate's own listing that found only its gate machine lets its checks call create
///  the second machine without asking the provider for the same listing a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheMachineAfterAListing(runner, chosen, backend, createWords, report): boolean
/// ```
pub fn make_the_machine_after_a_listing<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
    create_words: Option<&[String]>,
    report: &mut dyn FnMut(&str),
) -> Result<bool, RemoteMachineCreateFailure> {
    let backend_word: &str = kind_word(backend.kind);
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
        report,
    )
    .map_err(RemoteMachineCreateFailure::Recipe)?;
    return Ok(true);
}
