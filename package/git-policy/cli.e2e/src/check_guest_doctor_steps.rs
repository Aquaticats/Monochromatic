//! The create,
//! prepare,
//! build,
//! arm and destroy steps of the ZFS doctor driver.

/// Import the doctor bindings the five steps call.
/// What:
///     `build_doctor_snapshot` pushes and archives the snapshot;
///     `start_detached_doctor_script` starts a long script detached;
///     `complete_detached_doctor_script` waits for it and pulls its log;
///     `facts_of_chosen` builds the guest facts record;
///     and `run_recipe_step` runs one ZFS recipe step.
/// Why:
///     The create and destroy steps call the first and last,
///     and the build and arm steps start and complete their detached scripts through the other three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildDoctorSnapshot, completeDetachedDoctorScript, factsOfChosen, runRecipeStep, startDetachedDoctorScript } from './check-guest-doctor-commands.ts';
/// ```
use crate::check_guest_doctor_commands::{
    build_doctor_snapshot,
    complete_detached_doctor_script,
    facts_of_chosen,
    run_recipe_step,
    start_detached_doctor_script,
};
/// Import the doctor script text,
/// marker list and time bounds.
/// What:
///     `build_script` and `arm_script(hostname)` are the two guest scripts;
///     `BUILD_LOG` and `ARM_LOG` name their logs;
///     `CRATE_BUILD_TIMEOUT_MS` and `ARM_TIMEOUT_MS` are their bounds;
///     `BUILD_FINISH_MARGIN_MS` and `ARM_FINISH_MARGIN_MS` are the extra host waits;
///     `GREEN_MARKERS` are the 32 claim lines a green arm prints;
///     and `green_markers_owned` copies them for the shared checker.
/// Why:
///     The build step starts and completes the build script under its bound and margin,
///     and the arm step runs the arm script,
///     then requires every marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_FINISH_MARGIN_MS, ARM_LOG, ARM_TIMEOUT_MS, BUILD_FINISH_MARGIN_MS, BUILD_LOG, CRATE_BUILD_TIMEOUT_MS, GREEN_MARKERS, armScript, buildScript, greenMarkersOwned } from './check-guest-doctor-constants.ts';
/// ```
use crate::check_guest_doctor_constants::{
    ARM_FINISH_MARGIN_MS,
    ARM_LOG,
    ARM_TIMEOUT_MS,
    BUILD_FINISH_MARGIN_MS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MS,
    GREEN_MARKERS,
    arm_script,
    build_script,
    green_markers_owned,
};
/// Import the borrowed facts every step of one run reads.
/// What:
///     `CheckGuestDoctorRunContext` holds the selected backend,
///     the package root and the host environment record.
/// Why:
///     Each of the five steps takes one and reads its backend,
///     package root and environment through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestDoctorRunContext } from './check-guest-doctor-context.ts';
/// ```
use crate::check_guest_doctor_context::CheckGuestDoctorRunContext;
/// Import the shared standard-output writer the arm step prints its claim line through.
/// What:
///     `CheckGuestDoctorStdout` wraps one mutable writer so a `&self` caller can write a whole text to it,
///     answering a plain refusal when the write fails.
/// Why:
///     The arm step writes its `doctor route arm passed <count> claim(s)` line through it,
///     and the destroy step writes the kept line through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestDoctorStdout } from './check-guest-doctor-stdout.ts';
/// ```
use crate::check_guest_doctor_stdout::CheckGuestDoctorStdout;
/// Import the typed bridge from the runner seam to the machine listing.
/// What:
///     `ProgramRunnerRemoteMachine` borrows a `ProgramRunner` and presents it as the
///     `RemoteMachineProgramRunner` the shared listing module takes.
/// Why:
///     The create step asks the shared listing whether its guest name already stands,
///     through that bridge over its own runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramRunnerRemoteMachine } from './check-guest-shutdown-unmount-listing-bridge.ts';
/// ```
use crate::check_guest_shutdown_unmount_listing_bridge::ProgramRunnerRemoteMachine;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries;
///     a production runner starts real `mvm`,
///     and a scripted runner records the commands instead.
/// Why:
///     The create,
///     prepare,
///     build,
///     arm and destroy steps are generic in `Runner: ProgramRunner` so tests run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the guest facts record the listing and the recipe take.
/// What:
///     `GuestFacts` holds the guest's name and log folder,
///     which a host command and the machine listing name the guest by.
/// Why:
///     The create step builds one from the chosen guest for the listing question and the recipe step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the two pulled-log scans the arm step runs.
/// What:
///     `holds_line_starting_with` tells whether a line begins with a given word,
///     which is how a `SKIP` line is noticed;
///     `missing_markers` lists the markers a log lacks in the order asked.
/// Why:
///     The arm step refuses a log whose arm printed `SKIP` and lists every green marker the pulled log is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, missingMarkers } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    missing_markers,
};
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder,
///     the values every step names its guest and logs by.
/// Why:
///     Each of the five steps takes one to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every guest helper returns.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Each step answers `Result<(), GuestScriptRefusal>`,
///     so a listed name,
///     an unreadable listing or a missing marker reaches the driver with its class and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('a guest named zfs-step19-arms is already listed; name another with --name');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the choice of whether a started script's hostname check runs.
/// What:
///     `GuestNameCheck` says whether a detached guest script checks the guest's hostname before running its words.
/// Why:
///     The build and arm steps start their detached scripts with the check off,
///     because the scripts check their own exported guest variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestNameCheck } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made,
///     so a later push skips preparing it again.
/// Why:
///     The build and arm steps pass a borrowed preparation state to the snapshot and detached-script helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the shared machine-listing question and its refusal sentence.
/// What:
///     `machine_listing(bridge, facts, backend)` asks the backend for its machine list and answers listed,
///     not listed or unreadable;
///     `MachineListing` is that answer;
///     `refusal_of_a_listing_that_could_not_be_read(name, unreadable)` builds the refusal sentence for the unreadable
///     case.
/// Why:
///     The create step asks the listing before it creates a guest,
///     and refuses both a read listing and an unreadable one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MachineListing, machineListing, refusalOfAListingThatCouldNotBeRead } from './remote-machine-listing.ts';
/// ```
use git_policy_cli_container_tests::remote_machine_listing::{
    MachineListing,
    machine_listing,
    refusal_of_a_listing_that_could_not_be_read,
};
/// Import the shared output trait the arm and destroy steps' writer is bound by.
/// What:
///     `Write` is the standard library trait a byte sink implements;
///     `stdout` is its usual implementation and `Vec<u8>` in tests is another.
/// Why:
///     The arm and destroy steps are generic in `Writer: Write`,
///     so tests read their printed lines from an in-memory buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Write { writeAll(bytes: Uint8Array): void }
/// ```
use std::io::Write;

/// Create the guest after asking whether its name is already listed.
pub fn run_check_guest_doctor_create_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    context: &CheckGuestDoctorRunContext<'_>,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let facts: GuestFacts = facts_of_chosen(chosen);
    let mut bridge = ProgramRunnerRemoteMachine {
        runner,
    };
    let listing: MachineListing = machine_listing(&mut bridge, &facts, context.backend);
    match listing {
        MachineListing::Unreadable(unreadable) => {
            let message: String = refusal_of_a_listing_that_could_not_be_read(
                chosen.name.as_str(),
                &unreadable,
            );
            return Err(GuestScriptRefusal::plain(message));
        }
        MachineListing::Listed => {
            let message: String = format!(
                "a guest named {} is already listed; name another with --name",
                chosen.name
            );
            return Err(GuestScriptRefusal::plain(message));
        }
        MachineListing::NotListed => {}
    }
    return run_recipe_step(runner, context.backend, chosen, "create");
}

/// Prepare the guest's tools through the shared recipe.
pub fn run_check_guest_doctor_prepare_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    context: &CheckGuestDoctorRunContext<'_>,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    return run_recipe_step(runner, context.backend, chosen, "prepare");
}

/// Push the snapshot and build the crate's test binaries in the guest.
pub fn run_check_guest_doctor_build_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    context: &CheckGuestDoctorRunContext<'_>,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    build_doctor_snapshot(
        runner,
        prepared,
        context.backend,
        chosen,
        context.package_root,
    )?;
    let words = context
        .environment
        .backend_words_for(context.backend, chosen.name.as_str());
    let script: String = build_script();
    start_detached_doctor_script(
        runner,
        prepared,
        context.backend,
        &words,
        chosen,
        script.as_str(),
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS,
        GuestNameCheck::None,
    )?;
    let _pulled: String = complete_detached_doctor_script(
        runner,
        &words,
        chosen,
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS,
    )?;
    return Ok(());
}

/// Run all three doctor arms and judge the printed claim markers.
pub fn run_check_guest_doctor_arm_step<Runner: ProgramRunner, Writer: Write>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    context: &CheckGuestDoctorRunContext<'_>,
    chosen: &GuestChosen,
    stdout: &CheckGuestDoctorStdout<'_, Writer>,
) -> Result<(), GuestScriptRefusal> {
    let words = context
        .environment
        .backend_words_for(context.backend, chosen.name.as_str());
    let hostname: String = words.hostname_of(chosen.name.as_str());
    let script: String = arm_script(hostname.as_str());
    start_detached_doctor_script(
        runner,
        prepared,
        context.backend,
        &words,
        chosen,
        script.as_str(),
        ARM_LOG,
        ARM_TIMEOUT_MS,
        GuestNameCheck::None,
    )?;
    let pulled: String = complete_detached_doctor_script(
        runner,
        &words,
        chosen,
        ARM_LOG,
        ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS,
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIP") {
        return Err(GuestScriptRefusal::plain(String::from(
            "the arm printed SKIP inside the guest: its variables did not reach it",
        )));
    }
    let markers: Vec<String> = green_markers_owned();
    let missing: Vec<String> = missing_markers(pulled.as_str(), markers.as_slice());
    if !missing.is_empty() {
        let message: String = format!("the arm did not print: {}", missing.join(", "));
        return Err(GuestScriptRefusal::plain(message));
    }
    let claim_line: String = format!(
        "doctor route arm passed {} claim(s)\n",
        GREEN_MARKERS.len()
    );
    return stdout.write_text(claim_line.as_str());
}

/// Destroy the guest unless the run asked to keep it.
pub fn run_check_guest_doctor_destroy_step<
    Runner: ProgramRunner,
    Writer: Write,
>(
    runner: &mut Runner,
    context: &CheckGuestDoctorRunContext<'_>,
    chosen: &GuestChosen,
    keep_guest: bool,
    stdout: &CheckGuestDoctorStdout<'_, Writer>,
) -> Result<(), GuestScriptRefusal> {
    if keep_guest {
        let kept_line: String = format!("kept {}\n", chosen.name);
        return stdout.write_text(kept_line.as_str());
    }
    return run_recipe_step(runner, context.backend, chosen, "destroy");
}
