//! What:
//!  One guest script run through `mvm exec` with the provider-aware backend words.
//! Why:
//!  The shared guest hook takes the backend record whose virtual-provider hostname has no record input,
//!  while a `auto` guest hosted on libvirt answers its own name.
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
/// Import the shared script-with-words runner.
/// What:
///     `run_guest_script_with_words` builds the guest command line,
///     runs it and reads its log.
/// Why:
///     `run_guest_script_with_words` delegates its step to that one shared body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGuestScriptWithWords } from './mvm-guest-execution-hooks.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::run_guest_script_with_words as run_shared_guest_script_with_words;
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
    // Delegate the command line, step and log read to the shared words helper.
    return Ok(run_shared_guest_script_with_words(
        runner,
        words,
        chosen,
        script,
        log,
        timeout_milliseconds,
    )?);
}
