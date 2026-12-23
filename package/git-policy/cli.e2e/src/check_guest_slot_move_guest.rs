//! What:
//!  One guest script run through `mvm exec` with the provider-aware backend words.
//! Why:
//!  The shared guest hook takes the backend record whose virtual-provider hostname has no record input,
//!  while a `local-beam-gcloud` guest hosted on libvirt answers its own name.
//!  This helper uses the shared command-line and argument-word builders with the resolved backend words instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const status = await runStepCommand({ program: 'mvm', argumentWords: [...], log, timeoutMilliseconds });
//! if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
//! return await readLog(join(chosen.logDir, log));
//! ```

/// Import the driver's typed error record.
/// What:
///     `CheckGuestSlotMoveError` holds a shared-helper refusal or a snapshot verification error,
/// keeping the original class name beside the sentence.
/// Why:
///     The guest command runner converts a refused command or non-zero exit into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestSlotMoveError } from './check-guest-slot-move-error.ts';
/// ```
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     The guest command runner is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the step runner and log reader.
/// What:
///     `run_step_command` runs one logged command and answers its exit status;
///     `read_log` answers a log's text.
/// Why:
///     The guest script runs through the runner with its log and reads that log back afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readLog, runStepCommand } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    read_log,
    run_step_command,
};
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     `run_guest_script_with_words` builds its `mvm exec` words from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     `run_guest_script_with_words` names its guest and writes its log from one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path words with forward slashes for a path the guest or a POSIX log path reads.
/// Why:
///     The log reader is handed the log folder and its file name joined that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(chosen.logDir, log);
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// Import the guest command-line builder.
/// What:
///     `guest_command_line(name, timeout, script, words)` wraps one guest script in the timeout and guest-name guarded
///     command line.
/// Why:
///     The guest script runs that wrapped line through `mvm exec`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandLine } from './mvm-guest-script-text.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::guest_command_line;
/// Import the exit-status refusal and the `mvm exec` argument-word builder.
/// What:
///     `guest_command_exit_refusal(status, log)` answers the `GuestDriverError` refusal naming the log;
///     `guest_step_argument_words(words, name, line)` answers the `mvm` words that run the line inside the guest.
/// Why:
///     The runner refuses a non-zero status with the first and builds the command words with the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandExitRefusal, guestStepArgumentWords } from './mvm-guest-single-command.ts';
/// ```
use git_policy_cli_container_tests::guest_script_single_command::{
    guest_command_exit_refusal,
    guest_step_argument_words,
};
/// Import the logged step request record.
/// What:
///     `GuestStepCommandRequest` holds a logged step's log folder,
///     program,
///     argument words,
///     log and bound.
/// Why:
///     The guest command runner hands one to `run_step_command`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;

/// What:
///  Run one script inside the named guest with the chosen backend words.
/// Why:
///  The host checks the guest's hostname first,
///  stops the script at its guest timeout,
///  and reads the named log back whether the exit status was zero or not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await runStepCommand({ logDirectory: chosen.logDir, program: 'mvm', argumentWords: [...backend.mvmArgumentWords, 'exec', chosen.name, '--', guestCommandLine(...)], log, timeoutMilliseconds });
/// if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
/// return await readLog(join(chosen.logDir, log));
/// ```
pub fn run_guest_script_with_words<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, CheckGuestSlotMoveError> {
    let line: String = guest_command_line(
        chosen.name.as_str(),
        timeout_milliseconds,
        script,
        words,
    );
    let argument_words: Vec<String> =
        guest_step_argument_words(words, chosen.name.as_str(), line.as_str());
    let request = GuestStepCommandRequest {
        log_directory: chosen.log_dir.clone(),
        program: String::from("mvm"),
        argument_words,
        log: log.to_owned(),
        timeout_milliseconds,
    };
    let status: i32 = run_step_command(runner, &request)?;
    if status != 0 {
        return Err(CheckGuestSlotMoveError::from(guest_command_exit_refusal(
            status, log,
        )));
    }
    let log_path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
    return match read_log(log_path.as_str()) {
        Ok(text) => Ok(text),
        Err(refusal) => Err(CheckGuestSlotMoveError::from(refusal)),
    };
}
