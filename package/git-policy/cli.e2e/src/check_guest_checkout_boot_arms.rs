//! What:
//!  The step 19 arms other than the boot,
//!  migration and shutdown sequences:
//!  units,
//!  refusals,
//!  immutable entry,
//!  snapdir,
//!  enclosed unit,
//!  refused removal,
//!  built removal and claim owner.
//! Why:
//!  Each arm runs its captured script or library test and judges its marker lines through one shared checker.

/// Import the five arm inputs the step 19 script module builds.
/// What:
///     `units_environment` returns the five `export` lines that name the checkout path,
///     nested dataset,
///     nested mountpoint,
///     nested slug and key provider for the units arm;
///     `refusals_script` is the shell text that runs the two offline `systemd-analyze verify` questions;
///     `underlay_environment` is the one export line naming the immutable entry folder;
///     `underlay_prelude_script` cleans that folder and its mount before the immutable entry arm reads it;
///     `snapdir_script` sets `snapdir=disabled` on the checkout and container,
///     snapshots,
///     clones,
///     reads the inherited value and destroys the clone again.
/// Why:
///     Each arm runs the captured shell text of a TypeScript arm module,
///     so this file never spells shell commands itself and every arm's script stays in one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { refusalsScript, snapdirScript, underlayEnvironment, underlayPreludeScript, unitsEnvironment } from './arm-scripts.ts';
/// ```
use crate::check_guest_checkout_boot_arm_scripts::{
    refusals_script,
    snapdir_script,
    underlay_environment,
    underlay_prelude_script,
    units_environment,
};
/// Import the two boot-plan steps the refusals arm wraps.
/// What:
///     `install_the_plan` writes the boot plan into the guest and runs the install phase,
///     returning the pulled log;
///     `remove_the_plan` runs the remove phase so the installed units and drop-ins are taken away again.
/// Why:
///     The refusals arm verifies the installed units with `systemd-analyze verify`,
///     so it installs the plan first and removes it afterwards to leave the guest as it found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installThePlan, removeThePlan } from './boot.ts';
/// ```
use crate::check_guest_checkout_boot_boot::{
    install_the_plan,
    remove_the_plan,
};
/// Import the timeout,
/// test names and marker lines the arms share.
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` is the 900-second bound one guest arm may take;
///     `BOOT_TEST` and `UNDERLAY_TEST` are the exact guest test names the units and immutable entry arms run;
///     `EXPECTED_UNIT_MARKERS`,
///     `EXPECTED_UNDERLAY_MARKERS` and `EXPECTED_SNAPDIR_MARKERS` are the captured marker lines each of those arms must print;
///     `owned_markers` copies a borrowed static marker list into the owned strings `require_markers` takes.
/// Why:
///     The arms judge their pulled logs against the same captured words the TypeScript arms printed,
///     and `require_markers` takes owned strings while the marker constants are borrowed slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armTimeoutMilliseconds, bootTest, expectedSnapdirMarkers, expectedUnderlayMarkers, expectedUnitMarkers, underlayTest } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    ARM_TIMEOUT_MILLISECONDS,
    BOOT_TEST,
    EXPECTED_SNAPDIR_MARKERS,
    EXPECTED_UNDERLAY_MARKERS,
    EXPECTED_UNIT_MARKERS,
    UNDERLAY_TEST,
    owned_markers,
};
/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the resolved backend target,
///     the chosen guest name and log folder,
///     the prepared-folder state,
///     the package root and the reporter;
///     its methods run a script through `mvm exec`,
///     run one named library test in the guest and push the tree.
/// Why:
///     Every arm function here takes one `CheckoutBootGuest` handle and runs its script or test through it,
///     so all arms share the driver's backend and settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CheckoutBootGuest {
///   guest(script: string, log: string, timeoutMilliseconds: number): Promise<string>;
///   runOneGuestTest(test: string, environment: readonly string[], log: string, timeoutMilliseconds: number): Promise<string>;
/// }
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the scripts,
/// test names and markers of the enclosed-unit,
/// refused-removal,
/// built-removal and claim-owner arms.
/// What:
///     `enclosed_unit_script` and `refused_removal_script` build their shell text from the guest's hostname;
///     `built_removal_script` is the script that removes a clone through root's installed copy;
///     `ENCLOSED_UNIT_TEST` and `CLAIM_OWNER_TEST` are the two exact guest test names;
///     `REFUSED_REMOVAL_TESTS` lists the tests the refused-removal log must name;
///     `ENCLOSED_UNIT_MARKER`,
///     `BUILT_REMOVAL_MARKER` and `REFUSED_REMOVAL_MARKERS` are the marker lines those arms must print.
/// Why:
///     This file runs those four arms and checks their pulled logs,
///     so it reads each script and its expected lines from the module that captured them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { builtRemovalScript, enclosedUnitScript, refusedRemovalScript } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_guest_test_arms::{
    BUILT_REMOVAL_MARKER,
    CLAIM_OWNER_TEST,
    ENCLOSED_UNIT_MARKER,
    ENCLOSED_UNIT_TEST,
    REFUSED_REMOVAL_MARKERS,
    REFUSED_REMOVAL_TESTS,
    built_removal_script,
    enclosed_unit_script,
    refused_removal_script,
};
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     The arm functions are generic in `Runner: ProgramRunner` so tests pass a recording stand-in and run no guest,
///     while the driver passes its real runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the two pulled-log questions the arms ask.
/// What:
///     `holds_line_starting_with` answers whether any line of a log begins with a given word,
///     which is how the driver notices the `SKIPPED` line of a guest test that did not run;
///     `require_markers` returns a `GuestScriptRefusal` naming the first captured marker a log lacks,
///     its subject and the reason a missing marker matters.
/// Why:
///     The enclosed-unit and refused-removal arms refuse a skipped log,
///     and every arm proves its named markers appeared with the shared sentence the TypeScript helper printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, requireMarkers } from '../../bin/mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Every arm function answers `Result<String, GuestScriptRefusal>`,
///     so a failed pull or a log missing its markers reaches the caller with the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pulled units log lacks ...; the guest ran the arm without proving what it is named for');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///     `fn require_static_markers(text: &str, markers: &[&str], subject: &str, because: &str) -> Result<(), GuestScriptRefusal>`
///     copies a borrowed static marker list and asks the shared checker whether `text` holds every marker.
/// Why:
///     The captured marker lists are `&'static [&'static str]` while the shared checker takes owned strings,
///     so this adapter lets each arm check its static markers in one call;
///     it refuses with the shared sentence naming the first missing marker when the log lacks one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireStaticMarkers(text: string, markers: readonly string[], subject: string, because: string): void {
///   requireMarkers({ text, markers: markers.slice(), subject, because });
/// }
/// ```
fn require_static_markers(
    text: &str,
    markers: &[&str],
    subject: &str,
    because: &str,
) -> Result<(), GuestScriptRefusal> {
    return require_markers(text, owned_markers(markers).as_slice(), subject, because);
}

/// The units arm:
/// the plan written,
/// parsed and read back from the manager.
pub fn the_units_read_back<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let pulled: String = guest.run_one_guest_test(
        BOOT_TEST,
        units_environment().as_slice(),
        "guest-step19-units.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_static_markers(
        pulled.as_str(),
        EXPECTED_UNIT_MARKERS,
        "the pulled units log",
        "the guest ran the arm without proving what it is named for",
    )?;
    return Ok(pulled);
}

/// The two offline-verifier refusals that changed the units arm.
pub fn the_refusals<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let _installed: String = install_the_plan(guest)?;
    let pulled: String = guest.guest(
        refusals_script().as_str(),
        "guest-step19-refusals.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    let _removed: String = remove_the_plan(guest)?;
    return Ok(pulled);
}

/// The immutable covered-entry arm.
pub fn the_immutable_entry<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let _prelude: String = guest.guest(
        underlay_prelude_script().as_str(),
        "guest-step19-underlay-prelude.log",
        300_000,
    )?;
    let pulled: String = guest.run_one_guest_test(
        UNDERLAY_TEST,
        underlay_environment().as_slice(),
        "guest-step19-underlay.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_static_markers(
        pulled.as_str(),
        EXPECTED_UNDERLAY_MARKERS,
        "the pulled immutable entry log",
        "the guest ran the arm without reading a real immutable folder",
    )?;
    return Ok(pulled);
}

/// The snapdir value and inheritance arm.
pub fn the_snapdir_inheritance<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let pulled: String = guest.guest(
        snapdir_script().as_str(),
        "guest-step19-snapdir.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_static_markers(
        pulled.as_str(),
        EXPECTED_SNAPDIR_MARKERS,
        "the pulled snapdir log",
        "the guest ran the arm without setting the value or reading an inheritance",
    )?;
    return Ok(pulled);
}

/// The enclosed-unit arm.
pub fn the_enclosed_unit_arm<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let pulled: String = guest.guest(
        enclosed_unit_script(hostname.as_str()).as_str(),
        "guest-step19-enclosed-unit.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "the pulled enclosed-unit log holds a SKIPPED line, so the arm did not run",
        )));
    }
    if !pulled.contains(ENCLOSED_UNIT_TEST) {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "the pulled enclosed-unit log lacks the test {ENCLOSED_UNIT_TEST}"
        )));
    }
    require_static_markers(
        pulled.as_str(),
        &[ENCLOSED_UNIT_MARKER],
        "the pulled enclosed-unit log",
        "the guest ran the arm without removing the worktree while the enclosed unit held its copy",
    )?;
    return Ok(pulled);
}

/// The refused-removal arm.
pub fn the_refused_removal_arm<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let pulled: String = guest.guest(
        refused_removal_script(hostname.as_str()).as_str(),
        "guest-step19-refused-removal.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "the pulled refused-removal log holds a SKIPPED line, so the arms did not run",
        )));
    }
    for test in REFUSED_REMOVAL_TESTS {
        if !pulled.contains(test) {
            return Err(GuestScriptRefusal::guest_driver(format!(
                "the pulled refused-removal log lacks the test {test}"
            )));
        }
    }
    require_static_markers(
        pulled.as_str(),
        REFUSED_REMOVAL_MARKERS,
        "the pulled refused-removal log",
        "the guest ran the arms without leaving the worktree mounted or reversing the killed removal",
    )?;
    return Ok(pulled);
}

/// The real-pool removal arm through root's installed copy.
pub fn the_built_removal_arm<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let pulled: String = guest.guest(
        built_removal_script().as_str(),
        "guest-step19-built-removal.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_static_markers(
        pulled.as_str(),
        &[BUILT_REMOVAL_MARKER],
        "the pulled built-removal log",
        "the removal through root's installed copy did not finish with the clone gone and the slot unmounted",
    )?;
    return Ok(pulled);
}

/// The account-owned-claim control.
pub fn the_claim_owner_control<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    return guest.run_one_guest_test(
        CLAIM_OWNER_TEST,
        &[],
        "guest-step19-claim-owner.log",
        ARM_TIMEOUT_MILLISECONDS,
    );
}
