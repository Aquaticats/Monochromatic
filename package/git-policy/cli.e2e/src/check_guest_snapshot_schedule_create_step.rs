//! What:
//!  The create step of the guest snapshot schedule driver.
//! Why:
//!  The step reads the backend's guest listing first,
//!  refuses an unreadable listing or a name another guest holds,
//!  and asks the shared ZFS guest recipe to create the guest only when the listing was read and names another guest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function create({ chosen }) {
//!   const listing = await machineListing({ chosen, backend });
//!   if (listing.kind === 'unreadable') throw new GuestDriverError(refusalOfAListingThatCouldNotBeRead(...));
//!   if (listing.kind === 'listed') throw new GuestDriverError(`a guest named ${chosen.name} is already listed; name another with --name`);
//!   await recipe({ chosen, step: 'create' });
//! }
//! ```

/// Import the machine listing reader and its refusal sentence builder.
/// What:
///     `machine_listing` runs `mvm list` through the injected runner and returns listed,
/// not listed or unreadable with the command and what it said;
///     `refusal_of_a_listing_that_could_not_be_read` formats the create refusal;
///     the sibling `holds_guest_name` reads only the text answer.
/// Why:
///     The driver must tell a failed listing from a listing naming no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machineListing } from './native-rented-machine-listing.ts';
/// ```
use git_policy_cli_container_tests::remote_machine_listing::{
    MachineListing,
    machine_listing,
    refusal_of_a_listing_that_could_not_be_read,
};

/// Import the shared guest recipe step helper.
/// What:
///     `recipe` runs the ZFS binding's guest recipe driver visibly and refuses a nonzero step;
///     the sibling `run_guest_recipe_step` speaks the remote machine outcome.
/// Why:
///     The recipe owns guest creation and its argument order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;

/// Import the program runner trait.
/// What:
///     `ProgramRunner` is the injected seam every guest step starts commands through;
///     the sibling `SupervisorProgramRunner` is its concrete production type.
/// Why:
///     The create step is reusable with recorded or real runners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// Import the chosen guest record and refusal type.
/// What:
///     `GuestChosen` names the guest and its log folder;
///     `GuestScriptRefusal` carries a GuestDriverError refusal.
/// Why:
///     The step reports every refusal in the shared typed error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverError } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every step answers with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The create step reports an unreadable listing or a taken name as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(`a guest named ${chosen.name} is already listed; name another with --name`);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the borrowed run context,
/// environment helpers and listing adapter.
/// What:
///     `CheckGuestSnapshotScheduleRunContext` carries the backend and paths,
///     `facts_of_chosen` builds the recipe facts,
///     `CheckGuestSnapshotScheduleHostRunner` bridges the guest runner to the listing trait;
///     the sibling stdout writer is unused by create.
/// Why:
///     These shared values connect the step to the rest of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // module-level backend and chosen values are used here.
/// ```
use crate::check_guest_snapshot_schedule_context::CheckGuestSnapshotScheduleRunContext;
/// Import the environment helpers the create step calls.
/// What:
///     `facts_of_chosen` converts the chosen guest to `GuestFacts` for the recipe,
///     and `CheckGuestSnapshotScheduleHostRunner` adapts the guest runner to the listing reader's trait.
/// Why:
///     The create step reads the machine listing through the adapter and runs the recipe with the facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { name: chosen.name, logDir: chosen.logDir };
/// ```
use crate::check_guest_snapshot_schedule_environment::{
    CheckGuestSnapshotScheduleHostRunner,
    facts_of_chosen,
};

/// What:
///  Run the create step for one chosen guest.
///  `runner` is borrowed mutably for the listing and recipe commands,
///  `context` and `chosen` are borrowed for this step,
///  and the result reports success or the first refusal.
/// Why:
///  A readable listing that names no guest lets the recipe create the guest,
///  while an unreadable listed state creates nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function create({ chosen }) { ... }
/// ```
pub fn run_check_guest_snapshot_schedule_create_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    context: &CheckGuestSnapshotScheduleRunContext<'_>,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    // What: `facts` holds the guest name and log folder for shared helpers.
    // Why: The listing and recipe functions take `GuestFacts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosenFacts = { name: chosen.name, logDir: chosen.logDir };
    // ```
    let facts = facts_of_chosen(chosen);
    // What: `listing` is the backend's answer about this guest's name.
    // Why: A failed listing says nothing about which guests stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = await machineListing({ chosen, backend });
    // ```
    // What: `host_runner` adapts the guest runner to the listing trait.
    // Why: `machine_listing` runs through the shared remote machine runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // no adapter needed in TypeScript
    // ```
    let mut host_runner = CheckGuestSnapshotScheduleHostRunner {
        runner,
    };
    // What: Ask the backend's listing about this guest's name.
    // Why: The answer decides whether a create may run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = await machineListing({ chosen, backend });
    // ```
    let listing: MachineListing = machine_listing(&mut host_runner, &facts, context.backend);
    // What: Match the three listing answers and act on each.
    // Why: Only a readable listing naming no such guest may create one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (listing.kind === 'unreadable') ... else if (listing.kind === 'listed') ... else await recipe(...);
    // ```
    match listing {
        MachineListing::Unreadable(unreadable) => {
            // What: Build the refusal naming the command, its last lines and
            // the safe retry.
            // Why: A failed listing must not be read as "no guest of that name".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new GuestDriverError(refusalOfAListingThatCouldNotBeRead({ name: chosen.name, listing }));
            // ```
            let message: String = refusal_of_a_listing_that_could_not_be_read(
                chosen.name.as_str(),
                &unreadable,
            );
            return Err(GuestScriptRefusal::guest_driver(message));
        }
        MachineListing::Listed => {
            // What: Refuse the name and tell the caller to choose another.
            // Why: Creating over another run's guest risks adopting it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new GuestDriverError(`a guest named ${chosen.name} is already listed; name another with --name`);
            // ```
            let message: String = format!(
                "a guest named {} is already listed; name another with --name",
                chosen.name
            );
            return Err(GuestScriptRefusal::guest_driver(message));
        }
        MachineListing::NotListed => {}
    }
    // What: Ask the shared recipe to create the guest.
    // Why: The recipe owns machine kind words and failure text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recipe({ chosen, step: 'create', backend });
    // ```
    return recipe(runner, &facts, "create", &[], context.backend);
}
