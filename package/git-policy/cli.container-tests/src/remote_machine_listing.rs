//! Reading backend listings and the sentences a failed listing earns.

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::guest_options_guest_facts::GuestFacts;
use crate::guest_options_listing::{holds_guest_name, names_of_the_prefix_in_a_listing};
use crate::guest_script_step_ending::last_lines;
use crate::release_smoke_running_a_command::CommandOutcome;
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// A listing whose command failed,
/// so which machines stand is unknown.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnreadableListing {
    pub command: String,
    pub said: String,
}

/// What one backend's listing says about the machine a call names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MachineListing {
    Listed,
    NotListed,
    Unreadable(UnreadableListing),
}

/// What one backend's listing says about the machines of one round prefix.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MachinesOfThePrefixListing {
    Read { names: Vec<String> },
    Unreadable(UnreadableListing),
}

fn what_the_command_said(answer: &CommandOutcome) -> String {
    let complained: &str = answer.stderr.as_str();
    let spoken: &str = if trim_javascript_whitespace(complained).is_empty() {
        answer.stdout.as_str()
    } else {
        complained
    };
    let said: Vec<String> = last_lines(spoken);
    if !said.is_empty() {
        return said.join("\n");
    }
    if answer.timed_out {
        return format!(
            "it was stopped at its {HOST_COMMAND_TIMEOUT_MS} ms bound and wrote nothing"
        );
    }
    if let Some(problem) = answer.problem.as_deref() {
        return format!("it never ran: {problem}");
    }
    return format!("it exited {} and wrote nothing", answer.status);
}

/// The refusal when the listing that names a machine could not be read.
pub fn refusal_of_a_listing_that_could_not_be_read(
    name: &str,
    listing: &UnreadableListing,
) -> String {
    return format!(
        "could not read whether '{name}' stands, so this call created nothing: {} failed and said:\n{}\nRun the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.",
        listing.command, listing.said
    );
}

/// The refusal when a destroy's prefix listing could not be read.
pub fn refusal_of_a_destroys_listing_that_could_not_be_read(
    prefix: &str,
    listing: &UnreadableListing,
) -> String {
    return format!(
        "could not read the machines of the round's prefix '{prefix}', so nothing is known about which of them stand: {} failed and said:\n{}\nRun the same call again when that listing answers: it ends every machine of the prefix the listing names and reads the listing again before it says nothing of the prefix is left standing.",
        listing.command, listing.said
    );
}

/// Ask whether one machine of this call's name is listed.
pub fn machine_listing<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> MachineListing {
    let mut words: Vec<String> = vec![String::from("mvm")];
    words.extend(backend.mvm_argument_words.iter().cloned());
    words.push(String::from("list"));
    let mut args: Vec<String> = backend.mvm_argument_words.clone();
    args.push(String::from("list"));
    let answer: CommandOutcome = runner.run_command(
        "mvm",
        args.as_slice(),
        HOST_COMMAND_TIMEOUT_MS,
    );
    if answer.status != 0 {
        return MachineListing::Unreadable(UnreadableListing {
            command: words.join(" "),
            said: what_the_command_said(&answer),
        });
    }
    if holds_guest_name(answer.stdout.as_str(), chosen.name.as_str()) {
        return MachineListing::Listed;
    }
    return MachineListing::NotListed;
}

/// List every machine of one round's prefix,
/// or report an unreadable listing.
pub fn machines_of_the_prefix_listed<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    prefix: &str,
    backend: &GuestBackend,
) -> MachinesOfThePrefixListing {
    let mut words: Vec<String> = vec![String::from("mvm")];
    words.extend(backend.mvm_argument_words.iter().cloned());
    words.push(String::from("list"));
    words.push(String::from("--prefix"));
    words.push(prefix.to_owned());
    let mut args: Vec<String> = backend.mvm_argument_words.clone();
    args.push(String::from("list"));
    args.push(String::from("--prefix"));
    args.push(prefix.to_owned());
    let answer: CommandOutcome = runner.run_command(
        "mvm",
        args.as_slice(),
        HOST_COMMAND_TIMEOUT_MS,
    );
    if answer.status != 0 {
        return MachinesOfThePrefixListing::Unreadable(UnreadableListing {
            command: words.join(" "),
            said: what_the_command_said(&answer),
        });
    }
    return MachinesOfThePrefixListing::Read {
        names: names_of_the_prefix_in_a_listing(answer.stdout.as_str(), prefix),
    };
}
