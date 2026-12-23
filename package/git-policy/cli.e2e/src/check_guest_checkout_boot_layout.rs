//! What:
//!  The layout step that lays the design's datasets and provider units.
//! Why:
//!  The first arms run after this guest script has built the layout.

/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the target,
///     the chosen guest name and log folder,
///     and the reporter;
///     its `guest` method runs a script and pulls its log back.
/// Why:
///     `guest_layout` takes that handle and runs the layout script in the arm's guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the shell script that lays the guest's layout.
/// What:
///     `guest_layout_script` answers the captured script that carves the pool and datasets out of a file-backed image,
///     writes the handler configuration and installs the provider units.
/// Why:
///     The layout step runs that script and its pulled log is the layout's evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestLayoutScript } from './layout.ts';
/// ```
use crate::check_guest_checkout_boot_layout_scripts::guest_layout_script;
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step and a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     `guest_layout` is generic in `Runner: ProgramRunner` so tests pass a recording stand-in and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `guest_layout` answers `Result<String, GuestScriptRefusal>`,
///     so a layout script that refuses reaches the caller with the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the guest layout script exited 1: ...');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Run the guest layout script.
pub fn guest_layout<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    return guest.guest(
        guest_layout_script().as_str(),
        "guest-step19-layout.log",
        600_000,
    );
}
