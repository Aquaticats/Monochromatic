//! What:
//!  The boot questions a guest driver asks and the reboot answer.
//! Why:
//!  A reboot is proved by a changed boot id rather than by the request's status,
//!  and the clone and module questions share one answer reader.

/// Import the boot arm's answer words,
/// bounds and question-line builder.
/// What:
///     `BOOT_QUESTION_MILLISECONDS` is the 120-second bound one host question is given;
///     `REBOOT_POLL_MILLISECONDS` is the 10-second pause between two boot-id asks;
///     `CLONE_STANDS_WORD` and `MODULES_WORD` are the two words the guest's answer carries;
///     `clone_and_module_line` builds the shell line that asks whether the slot's clone dataset exists and prints the loaded modules.
/// Why:
///     This file asks the guest its boot questions and reads the two answer words,
///     so the shell text and the words it looks for come from the module that captured them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bootQuestionMilliseconds, cloneStandsWord, cloneAndModuleLine, modulesWord, rebootPollMilliseconds } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_boot_scripts::{
    BOOT_QUESTION_MILLISECONDS,
    CLONE_STANDS_WORD,
    MODULES_WORD,
    REBOOT_POLL_MILLISECONDS,
    clone_and_module_line,
};
/// Import the bound one reboot wait may take.
/// What:
///     `REBOOT_TIMEOUT_MILLISECONDS` is 600,000 milliseconds,
///     the deadline the wait for a new boot id is measured against and the bound of the reboot request step.
/// Why:
///     A boot of the guest takes about a minute,
///     so the wait and its request share the one bound the captured arm used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rebootTimeoutMilliseconds } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::REBOOT_TIMEOUT_MILLISECONDS;
/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the resolved backend target,
///     the chosen guest name and log folder,
///     the prepared-folder state,
///     the package root and the reporter.
/// Why:
///     Every boot question here runs through the one handle the driver passed to the arm,
///     so the question uses the same runner,
///     name and backend the driver resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import JavaScript's `String.prototype.trim` over the guest's error stream.
/// What:
///     `trim_javascript` removes leading and trailing whitespace from a text the way ECMAScript's `trim` does,
///     so a refusal reads the same words the TypeScript driver printed.
/// Why:
///     The refusals here quote `mvm exec`'s standard error after trimming it,
///     and the ported tests assert those exact sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = asked.stderr.trim();
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     Each boot question is generic in `Runner: ProgramRunner` so tests ask a recording stand-in and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the wrapper that asks one host command and returns its whole outcome.
/// What:
///     `answer_of_host_command` hands a `GuestHostCommandRequest` to the runner's `run_host`
///     and answers the status,
///     both streams,
///     the timeout flag and any start problem.
/// Why:
///     The boot questions are host commands (`mvm exec`) whose status and streams decide what the guest answered,
///     so they need the whole outcome and not only a success or failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = await answerOfHostCommand({ runner, request });
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::answer_of_host_command;
/// Import the two-look missing-machine check and its one sentence.
use git_policy_cli_container_tests::guest_script_machine_gone::{
    MachineAnswer,
    ask_machine_twice,
    guest_host_no_machine_words,
    machine_gone_sentence,
};
/// Import the builder of the guest's own command line.
/// What:
///     `guest_command_line` wraps one shell script in a hostname check,
///     the backend's root words,
///     a `timeout` and `sh -ec` with the script quoted for the shell.
/// Why:
///     Every boot question is sent as `mvm exec <name> -- <that line>`,
///     so the hostname guard and quoting are built once by the shared helper rather than typed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandLine } from '../../bin/mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_options_command_line::guest_command_line;
/// Import the three reboot-request wordings.
/// What:
///     `reboot_request_line` is the guest command line that runs `systemctl reboot` through the backend's root words;
///     `shown_boot_id` keeps only a boot id's first characters,
///     because a whole boot id names the machine;
///     `boot_id_in` finds the boot id in the guest's answer or refuses with `GuestDriverError` when it holds none.
/// Why:
///     This file sends the reboot request and proves it by comparing two boot ids,
///     printing them through `shown_boot_id` so no whole identifier reaches the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bootIdIn, rebootRequestLine, shownBootId } from '../../bin/mvm-guest-reboot-request.ts';
/// ```
use git_policy_cli_container_tests::guest_options_reboot_request::{
    reboot_request_line,
    shown_boot_id,
};
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Every boot question here answers `Result<_, GuestScriptRefusal>`,
///     wrapping the reboot helper's `GuestDriverError` message so a failed question carries the same class and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError("guest 'zfs-step19-arms' did not answer within 600000 ms of its reboot: ...");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the two request records a step command is sent as.
/// What:
///     `GuestHostCommandRequest` holds a host program,
///     its argument words and its bound,
///     and is what the runner's host query takes;
///     `GuestStepCommandRequest` holds the same plus the log folder and log name,
///     and is what the runner's step call takes.
/// Why:
///     Each boot question is built as one of these two records,
///     the host question as the first and the logged reboot request as the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { program: 'mvm', args: [...], timeoutMilliseconds: bootQuestionMilliseconds };
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestStepCommandRequest,
};
/// Import the wall clock and duration types the reboot wait is measured with.
/// What:
///     `SystemTime` is a moment read from the machine's wall clock,
///     `UNIX_EPOCH` is the zero point milliseconds are counted from,
///     and `Duration` is a length of time;
///     the siblings a reader might expect are `Instant` for monotonic readings and plain `i64` milliseconds.
/// Why:
///     The wait compares the current epoch milliseconds against a deadline and sleeps a `Duration` between asks,
///     and `Instant` would not compare against the deadline the captured arm passed as epoch milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now(); await wait(rebootPollMilliseconds);
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///     `fn now_milliseconds() -> i64` reads the wall clock and answers milliseconds since the Unix epoch,
///     clamped to `i64::MAX` if the count exceeds it and answering 0 for a clock before the epoch.
/// Why:
///     The reboot wait compares this reading against one deadline in the same units the TypeScript arm used (`Date.now()`),
///     so no `Instant` base is needed to share one comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nowMilliseconds(): number { return Date.now(); }
/// ```
fn now_milliseconds() -> i64 {
    return match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
        Err(_) => 0,
    };
}

/// What:
///     `fn boot_id_in(answer: &str) -> Result<String, GuestScriptRefusal>` reads the boot id out of the guest's answer through the shared reboot helper.
/// Why:
///     The shared helper refuses with a `GuestDriverError`,
///     which this port's signatures cannot carry directly,
///     so the same message is wrapped as a guest-driver refusal here and every caller gets one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootIdIn(answer: string): string { return bootIdInShared({ answer }); }
/// ```
fn boot_id_in(answer: &str) -> Result<String, GuestScriptRefusal> {
    return match git_policy_cli_container_tests::guest_options_reboot_request::boot_id_in(answer) {
        Ok(found) => Ok(found),
        Err(error) => Err(GuestScriptRefusal::guest_driver(error.message().to_owned())),
    };
}

/// What:
///     `fn host_question_request` builds the `mvm exec` host request that runs one script in the run's guest:
///     the backend's argument words,
///     `exec`,
///     the guest's name,
///     `--`,
///     and the guest command line with the boot-question bound.
/// Why:
///     Both the boot-id asks and the clone/module question are sent to the same guest over the same command,
///     so one builder keeps their argument order and their bound identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostQuestionRequest(guest, script: string) {
///   return { program: 'mvm', args: [...guest.backend.mvmArgumentWords, 'exec', guest.name, '--', guestCommandLine(...)], timeoutMilliseconds: bootQuestionMilliseconds };
/// }
/// ```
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

/// What:
///     `fn current_boot_id` asks the guest for `/proc/sys/kernel/random/boot_id` before the reboot request and returns the boot id it answered from.
/// Why:
///     The reboot is proved by comparing this boot id against the one the guest answers afterwards;
///     a non-zero `mvm exec` status or an answer without a boot id is refused,
///     because a boot id the driver could not read must not count as "a new boot".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function currentBootId({ chosen, backend }): Promise<string> { /* cat /proc/sys/kernel/random/boot_id, refuse on non-zero status */ }
/// ```
fn current_boot_id<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>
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

/// What:
///     `fn wait_for_a_new_boot` asks the guest's boot id in a loop,
///     sleeping `REBOOT_POLL_MILLISECONDS` between asks,
///     until the answer is a different boot id than `before` or `deadline` passes.
/// Why:
///     A reboot ends the command that asked for it,
///     so the status is no proof and only a changed boot id is;
///     at the deadline the refusal names both boot ids when one was read,
///     and otherwise the last standard error and the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForANewBoot({ guest, before, deadline }): Promise<string> {
///   for (;;) { const after = await askBootId(guest); if (after !== '' && after !== before) return after; if (Date.now() > deadline) throw ...; await wait(rebootPollMilliseconds); }
/// }
/// ```
fn wait_for_a_new_boot<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    before: &str,
    deadline: i64,
) -> Result<String, GuestScriptRefusal> {
    let mut now_clock = now_milliseconds;
    loop {
        let request: GuestHostCommandRequest =
            host_question_request(guest, "cat /proc/sys/kernel/random/boot_id");
        let look = ask_machine_twice(
            || return answer_of_host_command(guest.runner, &request),
            &mut now_clock,
            guest_host_no_machine_words,
        )?;
        let asked = match look {
            MachineAnswer::Answered(outcome) => outcome,
            MachineAnswer::Gone {
                since_unix_milliseconds,
                mvm_words,
            } => {
                return Err(GuestScriptRefusal::guest_driver(machine_gone_sentence(
                    guest.chosen.name.as_str(),
                    "boot id after reboot",
                    since_unix_milliseconds,
                    mvm_words.as_str(),
                )));
            }
        };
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
                return Err(GuestScriptRefusal::guest_driver(error.message().to_owned()));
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

/// What:
///     `fn read_clone_and_module_answer` splits a guest answer into lines and returns whether one line equals `CLONE_STANDS_WORD`
///     and the last line that starts with `MODULES_WORD`,
///     or an empty text when the answer holds no such line.
/// Why:
///     The guest's answer also holds any output the backend printed before it,
///     so the clone answer is looked for as a whole line and the module answer as the last matching line;
///     the pair is one reader for both the boot reading and the clone question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCloneAndModuleAnswer(answer: string): { cloneStands: boolean; modules: string } {
///   const lines = answer.split('\n');
///   return { cloneStands: lines.includes(cloneStandsWord), modules: lines.findLast((line) => line.startsWith(modulesWord)) ?? '' };
/// }
/// ```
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

/// What:
///     `fn the_boots_modules` asks the guest only the module question and returns that answer line,
///     the one naming the loaded zfs and spl modules and the file each resolves to.
/// Why:
///     After the reboot the arm prints the modules the new boot loaded,
///     and the question's non-zero status is not judged here,
///     because the printed line is the evidence rather than the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theBootsModules({ chosen, backend }): Promise<string> { /* ask cloneAndModuleLine({ modulesOnly: true }) */ }
/// ```
fn the_boots_modules<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>
) -> Result<String, GuestScriptRefusal> {
    let request: GuestHostCommandRequest =
        host_question_request(guest, clone_and_module_line(true).as_str());
    let asked = answer_of_host_command(guest.runner, &request)?;
    return Ok(read_clone_and_module_answer(asked.stdout.as_str()).1);
}

/// Whether a managed clone stands in the guest.
pub fn a_managed_clone_stands<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>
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
    guest: &mut CheckoutBootGuest<'_, Runner>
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
    guest
        .reporter
        .line(format!("STEP19-REBOOT {modules}").as_str());
    return Ok(());
}
