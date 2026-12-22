//! The create,
//! prepare,
//! build,
//! arm and destroy steps of the ZFS doctor driver.

use crate::check_guest_doctor_commands::{
    build_doctor_snapshot,
    complete_detached_doctor_script,
    facts_of_chosen,
    run_recipe_step,
    start_detached_doctor_script,
};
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
use crate::check_guest_doctor_context::CheckGuestDoctorRunContext;
use crate::check_guest_doctor_stdout::CheckGuestDoctorStdout;
use crate::check_guest_shutdown_unmount_listing_bridge::ProgramRunnerRemoteMachine;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    missing_markers,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::remote_machine_listing::{
    MachineListing,
    machine_listing,
    refusal_of_a_listing_that_could_not_be_read,
};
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
