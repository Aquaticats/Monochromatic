//! What:
//! the boot-first timing arm,
//! its reboot command and its readiness polls.
//! Why:
//! the arm reboots the guest,
//! polls until it answers,
//! and then runs the
//! boot-first script;
//! the wait is injectable so tests do not sleep.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::guest_script;
use crate::check_guest_start_probe_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    REBOOT_POLL_PAUSE_MILLISECONDS,
    REBOOT_POLL_TIMEOUT_MILLISECONDS,
    REBOOT_POLLS,
    REBOOT_TIMEOUT_MILLISECONDS,
    TIMINGS_BOOT_FIRST_LOG,
};
use crate::check_guest_start_probe_scripts_timings::timings_boot_first_script;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::status_of;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;
use std::time::Duration;

/// Build one host request naming `mvm exec <guest> -- <tail words>`.
fn host_exec_request(
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    tail: &[&str],
    timeout_milliseconds: i64,
) -> GuestHostCommandRequest {
    let mut args: Vec<String> = target.backend.mvm_argument_words.clone();
    args.push(String::from("exec"));
    args.push(chosen.name.clone());
    args.push(String::from("--"));
    for word in tail {
        args.push((*word).to_owned());
    }
    return GuestHostCommandRequest {
        program: String::from("mvm"),
        args,
        timeout_milliseconds,
    };
}

/// Ask one rebooted guest whether it is back,
/// until it answers or attempts run out.
pub fn wait_for_the_guest_to_answer<Runner: ProgramRunner, Wait: FnMut(i64)>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    attempts_left: usize,
    wait: &mut Wait,
) -> Result<bool, GuestScriptRefusal> {
    let mut remaining: usize = attempts_left;
    while remaining > 0 {
        let request: GuestHostCommandRequest = host_exec_request(
            target,
            chosen,
            &["true"],
            REBOOT_POLL_TIMEOUT_MILLISECONDS,
        );
        let status: i32 = status_of(runner, &request)?;
        if status == 0 {
            return Ok(true);
        }
        wait(REBOOT_POLL_PAUSE_MILLISECONDS);
        remaining -= 1;
    }
    return Ok(false);
}

/// Reboot the guest,
/// poll for its answer and run the boot-first script.
pub fn timings_boot_first_with_waits<Runner: ProgramRunner, Wait: FnMut(i64)>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    wait: &mut Wait,
) -> Result<(), GuestScriptRefusal> {
    let reboot_request: GuestHostCommandRequest = host_exec_request(
        target,
        chosen,
        &["systemctl reboot"],
        REBOOT_TIMEOUT_MILLISECONDS,
    );
    let _reboot_status: i32 = status_of(runner, &reboot_request)?;
    let ready: bool = wait_for_the_guest_to_answer(
        runner,
        target,
        chosen,
        REBOOT_POLLS,
        wait,
    )?;
    if !ready {
        return Err(GuestScriptRefusal::plain(format!(
            "the guest {} did not answer after its reboot",
            chosen.name
        )));
    }
    let script: String = timings_boot_first_script();
    let _printed: String = guest_script(
        runner,
        target,
        chosen,
        script.as_str(),
        TIMINGS_BOOT_FIRST_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    return Ok(());
}

/// The boot-first arm with the process's real pause between polls.
pub fn timings_boot_first<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let mut wait = |milliseconds: i64| {
        let bounded: u64 = u64::try_from(milliseconds).unwrap_or_default();
        std::thread::sleep(Duration::from_millis(bounded));
    };
    return timings_boot_first_with_waits(runner, target, chosen, &mut wait);
}
