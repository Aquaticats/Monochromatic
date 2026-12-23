//! What:
//!  Shows what each value of the guest's `snapdir` property does.
//! Why:
//!  The matrix runs the shared snapdir script and judges its markers,
//!  as the TypeScript arm does.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the words the snapdir script reads.
/// Why:
///     the snapdir matrix runs its script through the target's backend and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the one-shot guest script runner this arm uses.
///
/// What:
///     `guest_script` runs a guest script through `mvm exec` and answers its host log;
///     its sibling `detached_step` would start a script that outlives the command and needs a shared folder.
/// Why:
///     the snapdir matrix finishes inside one bounded command and needs no shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestScript } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::guest_script;
/// Import the snapdir arm's fixture constants and markers.
///
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` bounds the arm and `expected_snapdir_markers` the lines the arm log must hold;
///     their sibling literals here would drift from the adoption fixture.
/// Why:
///     the snapdir script's bound and the pulled log's markers come from these fixture values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_TIMEOUT_MILLISECONDS, expectedSnapdirMarkers } from './check-guest-adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    expected_snapdir_markers,
};
/// Import the shared builder of the snapdir guest script.
///
/// What:
///     `snapdir_script` builds the snapdir property matrix script the guest and its unit control both run;
///     its sibling writing the script here would let the two drift apart.
/// Why:
///     the arm runs the matrix through the shared builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { snapdirScript } from './check-guest-adoption-scripts.ts';
/// ```
use crate::check_guest_adoption_scripts::snapdir_script;
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the arm untestable without a guest.
/// Why:
///     the matrix's guest script runs through the passed runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the check that refuses a log lacking an expected line.
///
/// What:
///     `require_markers` refuses a log that misses an expected line;
///     its sibling a substring search anywhere in the log would accept a marker in the wrong place.
/// Why:
///     the pulled snapdir log must prove every property value ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the arm's guest script reads the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the refusal type this arm answers on a failed step or a bad log.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the arm's errors leave this function in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// The log the snapdir arm writes inside the run's log folder.
pub const SNAPDIR_LOG: &str = "guest-snapdir.log";

/// Run the property matrix and refuse a log that does not prove it.
pub fn snapdir_matrix<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    let script: String = snapdir_script();
    let pulled: String = guest_script(
        runner,
        target,
        chosen,
        script.as_str(),
        SNAPDIR_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_markers(
        pulled.as_str(),
        &expected_snapdir_markers(),
        "the snapdir log",
        "the guest ran the arm without proving it",
    )?;
    return Ok(pulled);
}
