//! Reading backend listings and the sentences a failed listing earns.

/// Import the host command bound the listing runs under,
/// also quoted when a listing timed out.
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the guest facts record naming the machine a listing asks about.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the listing readers that tell whether a guest name or a round prefix appears in the listing text.
use crate::guest_options_listing::{
    holds_guest_name,
    names_of_the_prefix_in_a_listing,
};
/// Import the command outcome record whose status,
/// streams and timeout the listing readers inspect.
use crate::release_smoke_running_a_command::CommandOutcome;
/// Import the guest backend record that spells a list command and its words.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the last-lines reader that turns failed command output into the sentences a refusal quotes.
use git_policy_rented_try::guest_script_step_ending::last_lines;
/// Import the injectable program runner trait the listing command runs through.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the JavaScript-compatible trimmer that tells an empty standard error from a written one.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// A listing whose command failed,
/// so which machines stand is unknown.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnreadableListing {
    /// The command line that listed the machines when it failed.
    pub command: String,
    /// The last lines the command printed,
    /// or the reason it wrote nothing.
    pub said: String,
}

/// What one backend's listing says about the machine a call names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MachineListing {
    /// The listing named the machine this call asked about.
    Listed,
    /// The listing answered and did not name the machine,
    /// so the call may create it.
    NotListed,
    /// The listing could not be read,
    /// so whether the machine stands is unknown.
    Unreadable(
        /// The failed command and what it said,
        /// worded for the refusal sentence.
        UnreadableListing,
    ),
}

/// What one backend's listing says about the machines of one round prefix.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MachinesOfThePrefixListing {
    /// The listing was read and gave the names of every machine carrying the round's prefix.
    Read {
        /// The machine names the listing gave for the round's prefix.
        names: Vec<String>,
    },
    /// The listing could not be read,
    /// so nothing is known about which machines of the prefix stand.
    Unreadable(
        /// The failed command and what it said,
        /// worded for the refusal sentence.
        UnreadableListing,
    ),
}

/// What:
///  `fn what_the_command_said` answers the last lines a failed listing printed,
///  preferring standard error when it wrote any text over standard output.
/// Why:
///  a refusal sentence quotes what the backend said,
///  and an empty output must still say why nothing was printed:
///  a timeout,
///  a start problem or an exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheCommandSaid(answer: CommandOutcome): string { ... }
/// ```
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
        "could not read the machines of the round's prefix '{prefix}', so nothing is known about which of them stand: {} failed and said:\n{}\nRun the same call again when that listing answers: it ends the machines this destroy names and reads the listing again before it says none of them is left standing.",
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
    let answer: CommandOutcome =
        runner.run_command("mvm", args.as_slice(), HOST_COMMAND_TIMEOUT_MS);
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
    let answer: CommandOutcome =
        runner.run_command("mvm", args.as_slice(), HOST_COMMAND_TIMEOUT_MS);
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
