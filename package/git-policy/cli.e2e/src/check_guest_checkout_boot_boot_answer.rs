//! What:
//!  The boot questions a guest driver asks and the reboot answer.
//! Why:
//!  A reboot is proved by a changed boot id rather than by the request's
//!  status,
//!  and the clone and module questions share one answer reader.

use crate::check_guest_checkout_boot_boot_scripts::{
    BOOT_QUESTION_MILLISECONDS,
    CLONE_STANDS_WORD,
    MODULES_WORD,
    REBOOT_POLL_MILLISECONDS,
    clone_and_module_line,
};
use crate::check_guest_checkout_boot_constants::REBOOT_TIMEOUT_MILLISECONDS;
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::answer_of_host_command;
use git_policy_cli_container_tests::guest_options_command_line::guest_command_line;
use git_policy_cli_container_tests::guest_options_reboot_request::{
    reboot_request_line,
    shown_boot_id,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestStepCommandRequest,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

fn now_milliseconds() -> i64 {
    return match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
        Err(_) => 0,
    };
}

fn boot_id_in(answer: &str) -> Result<String, GuestScriptRefusal> {
    return match git_policy_cli_container_tests::guest_options_reboot_request::boot_id_in(
        answer,
    ) {
        Ok(found) => Ok(found),
        Err(error) => Err(GuestScriptRefusal::guest_driver(
            error.message().to_owned(),
        )),
    };
}

fn host_question_request<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    script: &str,
) -> GuestHostCommandRequest {
    let line: String = guest_command_line(
        guest.chosen.name.as_str(),
        BOOT_QUESTION_MILLISECONDS,
        script,
        &guest.target.backend,
    );
    let mut args: Vec<String> = guest.target.backend.mvm_argument_words.clone();
    args.extend([
        String::from("exec"),
        guest.chosen.name.clone(),
        String::from("--"),
        line,
    ]);
    return GuestHostCommandRequest {
        program: String::from("mvm"),
        args,
        timeout_milliseconds: BOOT_QUESTION_MILLISECONDS,
    };
}

fn current_boot_id<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let request: GuestHostCommandRequest =
        host_question_request(guest, "cat /proc/sys/kernel/random/boot_id");
    let asked = answer_of_host_command(guest.runner, &request)?;
    if asked.status != 0 {
        let said: &str = trim_javascript(asked.stderr.as_str());
        return Err(GuestScriptRefusal::guest_driver(format!(
            "guest '{}' answered no boot id before its reboot (mvm exec exited {}): {said}",
            guest.chosen.name, asked.status
        )));
    }
    return boot_id_in(asked.stdout.as_str());
}

fn wait_for_a_new_boot<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    before: &str,
    deadline: i64,
) -> Result<String, GuestScriptRefusal> {
    loop {
        let request: GuestHostCommandRequest =
            host_question_request(guest, "cat /proc/sys/kernel/random/boot_id");
        let asked = answer_of_host_command(guest.runner, &request)?;
        let after: String = if asked.status == 0 {
            boot_id_in(asked.stdout.as_str()).unwrap_or_default()
        } else {
            String::new()
        };
        if !after.is_empty() && after != before {
            return Ok(after);
        }
        if now_milliseconds() > deadline {
            if !after.is_empty() {
                let error =
                    git_policy_cli_container_tests::guest_options_reboot_request::same_boot_refusal(
                        guest.chosen.name.as_str(),
                        before,
                        after.as_str(),
                    );
                return Err(GuestScriptRefusal::guest_driver(
                    error.message().to_owned(),
                ));
            }
            let said: &str = trim_javascript(asked.stderr.as_str());
            return Err(GuestScriptRefusal::guest_driver(format!(
                "guest '{}' did not answer within {REBOOT_TIMEOUT_MILLISECONDS} ms of its reboot: {said}",
                guest.chosen.name
            )));
        }
        std::thread::sleep(Duration::from_millis(
            u64::try_from(REBOOT_POLL_MILLISECONDS).unwrap_or(0),
        ));
    }
}

fn read_clone_and_module_answer(answer: &str) -> (bool, String) {
    let lines: Vec<&str> = answer.split('\n').collect();
    let modules: String = match lines
        .iter()
        .rev()
        .find(|line| return line.starts_with(MODULES_WORD))
    {
        Some(line) => (*line).to_owned(),
        None => String::new(),
    };
    let clone_stands: bool = lines.contains(&CLONE_STANDS_WORD);
    return (clone_stands, modules);
}

fn the_boots_modules<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let request: GuestHostCommandRequest =
        host_question_request(guest, clone_and_module_line(true).as_str());
    let asked = answer_of_host_command(guest.runner, &request)?;
    return Ok(read_clone_and_module_answer(asked.stdout.as_str()).1);
}

/// Whether a managed clone stands in the guest.
pub fn a_managed_clone_stands<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<bool, GuestScriptRefusal> {
    let request: GuestHostCommandRequest =
        host_question_request(guest, clone_and_module_line(false).as_str());
    let asked = answer_of_host_command(guest.runner, &request)?;
    if asked.status != 0 {
        let said: &str = trim_javascript(asked.stderr.as_str());
        return Err(GuestScriptRefusal::guest_driver(format!(
            "guest '{}' could not be asked whether a managed clone stands (mvm exec exited {}): {said}",
            guest.chosen.name, asked.status
        )));
    }
    return Ok(read_clone_and_module_answer(asked.stdout.as_str()).0);
}

/// Ask the guest to reboot and print the two boot ids and loaded modules.
pub fn answer_of_the_boot<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<(), GuestScriptRefusal> {
    let before: String = current_boot_id(guest)?;
    let mut args: Vec<String> = guest.target.backend.mvm_argument_words.clone();
    args.extend([
        String::from("exec"),
        guest.chosen.name.clone(),
        String::from("--"),
        reboot_request_line(guest.chosen.name.as_str(), &guest.target.backend),
    ]);
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: guest.chosen.log_dir.clone(),
        program: String::from("mvm"),
        argument_words: args,
        log: String::from("guest-step19-reboot.log"),
        timeout_milliseconds: REBOOT_TIMEOUT_MILLISECONDS,
    };
    let asked: i32 = guest.runner.run_step(&request)?;
    let after: String = wait_for_a_new_boot(
        guest,
        before.as_str(),
        now_milliseconds() + REBOOT_TIMEOUT_MILLISECONDS,
    )?;
    guest.reporter.line(
        format!(
            "STEP19-REBOOT asked-exit={asked} before={} after={}",
            shown_boot_id(before.as_str()),
            shown_boot_id(after.as_str())
        )
        .as_str(),
    );
    let modules: String = the_boots_modules(guest)?;
    guest.reporter.line(format!("STEP19-REBOOT {modules}").as_str());
    return Ok(());
}
