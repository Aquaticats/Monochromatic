//! What:
//!  The action for a doctor run that could not examine the repository.
//! Why:
//!  Status 2 is the wrapper's status for a failure that is not a finding,
//!  and the command's own prefix names the doctor in a report that could not be started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! { code: 2, stdout: '', stderr: `git monochromatic-git-policy-cli doctor: ${message}\n` }
//! ```

use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::Finished;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;

/// What:
///  The action for a doctor run that could not examine the repository.
/// Why:
///   Status 2 is the wrapper's status for a failure that is not a finding.
/// The command's own prefix is used here and not the wrapper's,
/// so a report that could not be started reads like every other doctor failure
/// (`what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_a_cli_git_command_does.rs`,
/// `plan_doctor`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { code: 2, stdout: '', stderr: `git monochromatic-git-policy-cli doctor: ${message}\n` }
/// ```
pub(crate) fn doctor_failure(message: &str) -> Finished {
    return Finished::explaining(
        ENGINE_FAILURE_EXIT_CODE,
        format!("git monochromatic-git-policy-cli doctor: {message}\n").as_str(),
    );
}
