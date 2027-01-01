//! What:
//! the boot-first timing arm,
//! its reboot command and its readiness polls.
//! Why:
//! the arm reboots the guest,
//! polls until it answers,
//! and then runs the boot-first script;
//! the wait is injectable so tests do not sleep.

/// What:
///  `AdoptionGuestTarget` pairs one resolved backend record with the backend words the guest script helpers read.
///  Its sibling `GuestBackend` is the backend record alone.
/// Why:
///  the reboot command and the boot-first script below both run against this one record,
///  which carries the guest's `mvm` words and its backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// What:
///  `guest_script` runs one generated shell script inside the guest through `mvm exec`
///  and answers the text of the log the guest wrote.
///  Its sibling `detached_step` starts a script detached and waits for it to finish.
/// Why:
///  the boot-first script below runs only after the guest answers its reboot,
///  so this module sends it synchronously and reads its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestScript } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::guest_script;
/// What:
///  These constants are the boot-first arm's bounds and names:
///  `ARM_TIMEOUT_MILLISECONDS` the bound the boot-first script may take,
///  `REBOOT_POLLS` the number of readiness attempts,
///  `REBOOT_POLL_TIMEOUT_MILLISECONDS` the bound one attempt may take,
///  `REBOOT_POLL_PAUSE_MILLISECONDS` the pause between two attempts,
///  `REBOOT_TIMEOUT_MILLISECONDS` the bound the reboot command may take,
///  and `TIMINGS_BOOT_FIRST_LOG` the name of the guest log the script writes.
///  Their sibling `TIMINGS_LOG` in the same module names the timing arm's log.
/// Why:
///  every loop and command below takes its limit and its log name from these declarations,
///  so the arm waits the same way the captured TypeScript did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_TIMEOUT_MILLISECONDS, REBOOT_POLL_PAUSE_MILLISECONDS, REBOOT_POLL_TIMEOUT_MILLISECONDS, REBOOT_POLLS, REBOOT_TIMEOUT_MILLISECONDS, TIMINGS_BOOT_FIRST_LOG } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    REBOOT_POLL_PAUSE_MILLISECONDS,
    REBOOT_POLL_TIMEOUT_MILLISECONDS,
    REBOOT_POLLS,
    REBOOT_TIMEOUT_MILLISECONDS,
    TIMINGS_BOOT_FIRST_LOG,
};
/// What:
///  `timings_boot_first_script` builds the script that loads the ZFS modules and the pool,
///  then runs the probe once right after the import and then in alternating probe
///  and control rounds.
///  Its sibling `timings_script` in the same module builds the warm,
///  cold and namespace-scale timing script.
/// Why:
///  the rebooted guest runs exactly this script,
///  and its measurement lines are what the arm publishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { timingsBootFirstScript } from './check-guest-start-probe-scripts-timings.ts';
/// ```
use crate::check_guest_start_probe_scripts_timings::timings_boot_first_script;
/// What:
///  `ProgramRunner` is the injectable runner that starts one program with an argument array and answers how it ended.
///  Its sibling in the same module is the production implementation over the shared program supervisor.
/// Why:
///  both the poll loop and the script start below are generic over it so a test can
///  drive the reboot and its polls without starting `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-program-runner';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the reader of one host command's answer.
/// What:
///  `answer_of_host_command` runs a command on this computer
///  and answers its status with both of its streams.
/// Why:
///  the poll needs both streams to tell a gone machine from a guest that has not answered yet,
///  and the reboot command's status is the only thing the arm reads from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerOfHostCommand } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-step-commands';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::answer_of_host_command;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` is the same pair under a narrower name.
/// Why:
///  the request builder below names the guest through that record,
///  and the timeout refusal names it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the check for a rented machine that is gone.
/// What:
///  `guest_host_no_machine_words` recognizes the words of a host command that found no machine,
///  `ask_machine_twice` then asks for the machine itself,
///  `MachineAnswer` is what that says,
///  and `machine_gone_sentence` is the sentence of the refusal.
/// Why:
///  the wait for the reboot ends at once when the machine is gone,
///  instead of asking a machine that never answers until the time is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askMachineTwice, guestHostNoMachineWords, machineGoneSentence, type MachineAnswer } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-machine-gone';
/// ```
use git_policy_cli_container_tests::guest_script_machine_gone::{
    MachineAnswer,
    ask_machine_twice,
    guest_host_no_machine_words,
    machine_gone_sentence,
};
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  the poll and the arm return this type,
///  and the guest that never answers earns its plain kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// What:
///  `GuestHostCommandRequest` describes one host query run without a log:
///  the program,
///  its argument words and the bound it may take.
///  Its sibling `GuestStepCommandRequest` in the same module adds a log folder and log name.
/// Why:
///  the reboot and each poll below are host queries whose output the arm discards,
///  so they are passed as this request shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestHostCommandRequest } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-step-ending';
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;
/// Import the wall clock the missing-machine sentence stamps the first missing look with.
use git_policy_cli_container_tests::remote_branch_options::system_now_milliseconds;
/// What:
///  `Duration` is a span of time a thread can sleep for,
///  built from a count of whole seconds and nanoseconds.
///  Its sibling in the standard library is `Instant`,
///  which measures a moment rather than a span.
/// Why:
///  the production pause between two polls sleeps for the `i64` milliseconds constant,
///  and `Duration::from_millis` takes only an unsigned `u64`,
///  so the conversion below is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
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
    let mut now = system_now_milliseconds;
    while remaining > 0 {
        let request: GuestHostCommandRequest =
            host_exec_request(target, chosen, &["true"], REBOOT_POLL_TIMEOUT_MILLISECONDS);
        let look = ask_machine_twice(
            || return answer_of_host_command(runner, &request),
            &mut now,
            guest_host_no_machine_words,
        )?;
        match look {
            MachineAnswer::Answered(outcome) => {
                if outcome.status == 0 {
                    return Ok(true);
                }
            }
            MachineAnswer::Gone {
                since_unix_milliseconds,
                mvm_words,
            } => {
                return Err(GuestScriptRefusal::guest_driver(machine_gone_sentence(
                    chosen.name.as_str(),
                    "reboot readiness check",
                    since_unix_milliseconds,
                    mvm_words.as_str(),
                )));
            }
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
    let reboot_outcome = answer_of_host_command(runner, &reboot_request)?;
    let _reboot_status: i32 = reboot_outcome.status;
    let ready: bool = wait_for_the_guest_to_answer(runner, target, chosen, REBOOT_POLLS, wait)?;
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
