//! What:
//!  The shutdown stop-line arm and its holder cleanup.
//! Why:
//!  The scene is built,
//!  the guest reboots,
//!  and the reading judges the previous boot's stop line and holder end.

/// Import the two boot plan steps the shutdown arm runs around its scene.
/// What:
///     `install_the_plan` writes and installs the boot plan in the guest;
///     `reboot_the_guest` asks the guest to reboot and proves the boot id changed.
/// Why:
///     The shutdown scene needs the installed units and a real reboot before the stop line is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installThePlan, rebootTheGuest } from './boot.ts';
/// ```
use crate::check_guest_checkout_boot_boot::{
    install_the_plan,
    reboot_the_guest,
};
/// Import the two build steps the shutdown arm reuses.
/// What:
///     `build_in_guest(guest, fresh)` pushes the snapshot and runs the guest build detached;
///     `install_the_program(guest, release_binary)` installs a built binary at the root-owned path.
/// Why:
///     The shutdown arm rebuilds the release without removing the crate directory and installs it before the scene runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildInGuest, installTheProgram } from './build.ts';
/// ```
use crate::check_guest_checkout_boot_build::{
    build_in_guest,
    install_the_program,
};
/// Import the shutdown arm's bounds,
/// binary path and owned-marker copier.
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` is the 900-second bound one shutdown phase may take;
///     `REBOOT_TIMEOUT_MILLISECONDS` is the 600-second bound its reboot wait gets;
///     `RELEASE_BINARY` is the built binary's path inside the guest;
///     `owned_markers` copies a borrowed marker list into the owned strings the shared checker takes.
/// Why:
///     Each phase's guest command runs under the arm bound,
///     the redouble uses the reboot bound,
///     and the reading checks its pulled log against the captured markers as owned strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armTimeoutMilliseconds, rebootTimeoutMilliseconds, releaseBinary } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    ARM_TIMEOUT_MILLISECONDS,
    REBOOT_TIMEOUT_MILLISECONDS,
    RELEASE_BINARY,
    owned_markers,
};
/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the target,
///     the chosen guest name and log folder,
///     and the reporter;
///     its `guest` method runs a script and pulls its log back.
/// Why:
///     The shutdown arm runs every phase and the holder cleanup through that handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the shutdown arm's scripts and captured marker lists.
/// What:
///     `stop_phase_script(hostname, phase)` builds the guest script that runs the one stop-line test for a phase;
///     `end_holder_script` builds the shell lines that stop and reset the holder unit;
///     `STOP_SCENE_MARKERS` are the lines the scene phase must print;
///     `STOP_READING_MARKERS` are the lines the reading phase must print.
/// Why:
///     `run_the_phase` runs one phase's script and checks its matching marker list,
///     and `end_the_holder` runs the holder cleanup script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endHolderScript, stopPhaseScript, stopReadingMarkers, stopSceneMarkers } from './shutdown.ts';
/// ```
use crate::check_guest_checkout_boot_guest_test_arms::{
    STOP_READING_MARKERS,
    STOP_SCENE_MARKERS,
    end_holder_script,
    stop_phase_script,
};
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     Every function here is generic in `Runner: ProgramRunner` so tests pass a recording stand-in and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared pulled-log questions.
/// What:
///     `holds_line_starting_with` tells whether any line of a log begins with a given word,
///     which is how a `SKIPPED` line is noticed;
///     `require_markers` refuses with a `GuestScriptRefusal` naming the first captured marker a log lacks.
/// Why:
///     `run_the_phase` refuses a phase log that holds a `SKIPPED` line and proves the phase printed its named markers.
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
///     Every step here answers `Result<_, GuestScriptRefusal>`,
///     so a skipped phase or a missing marker reaches the caller with the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pulled scene log holds a SKIPPED line, so the arm did not run');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// End the holder the arm started,
/// wherever the run stopped.
pub fn end_the_holder<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    return guest.guest(
        end_holder_script().as_str(),
        "guest-step19-stop-holder-end.log",
        REBOOT_TIMEOUT_MILLISECONDS,
    );
}

/// What:
///     `fn run_the_phase(guest, phase)` runs one shutdown phase's guest script under `ARM_TIMEOUT_MILLISECONDS`,
///     then refuses a log that holds a `SKIPPED` line or lacks the marker list of that phase (scene or reading).
/// Why:
///     The two phases are one library test run twice;
///     a skipped test exits zero,
///     so the pulled log is read rather than the status,
///     and each phase's own marker list proves it did what it is named for before its log is returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runThePhase({ guest, phase }): Promise<string> { /* run phase script; refuse SKIPPED; require its markers */ }
/// ```
fn run_the_phase<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    phase: &str,
) -> Result<String, GuestScriptRefusal> {
    let log: String = format!("guest-step19-stop-{phase}.log");
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let pulled: String = guest.guest(
        stop_phase_script(hostname.as_str(), phase).as_str(),
        log.as_str(),
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "the pulled {phase} log holds a SKIPPED line, so the arm did not run"
        )));
    }
    let markers = if phase == "scene" {
        STOP_SCENE_MARKERS
    } else {
        STOP_READING_MARKERS
    };
    require_markers(
        pulled.as_str(),
        owned_markers(markers).as_slice(),
        format!("the pulled {phase} log").as_str(),
        "the guest ran the arm without performing the claim that line is named for",
    )?;
    return Ok(pulled);
}

/// Build the scene,
/// reboot,
/// and read the previous boot's stop line.
pub fn the_stops_pass_in_a_real_shutdown<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let outcome: Result<String, GuestScriptRefusal> = (|| {
        let _built: String = build_in_guest(guest, false)?;
        let _installed: String = install_the_program(guest, RELEASE_BINARY)?;
        let _plan: String = install_the_plan(guest)?;
        reboot_the_guest(guest)?;
        let _scene: String = run_the_phase(guest, "scene")?;
        reboot_the_guest(guest)?;
        return run_the_phase(guest, "reading");
    })();
    let holder_result = end_the_holder(guest);
    return match outcome {
        Ok(reading) => {
            let _ended: String = holder_result?;
            Ok(reading)
        }
        Err(error) => {
            let _ended = holder_result;
            Err(error)
        }
    };
}
