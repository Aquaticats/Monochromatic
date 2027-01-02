//! What:
//!     Builds the PowerShell that removes one machine's deadline task on a Windows host.
//! Why:
//!     The Hyper-V listing's clean-up and its destroy both end a machine's task along with it,
//!     and the task name comes from today's scheduled-task module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/scheduled-task.ts: removeDeadlineTaskScript
//! ```

/// Import the PowerShell string quoting helper shared by host commands.
/// What:
///     `power_shell_quote` doubles single quotes inside outer quotes.
///     Its sibling is today's `powerShellSingleQuoted`.
/// Why:
///     The task name carries the machine identifier inside one single-quoted PowerShell string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const powerShellSingleQuoted = (text) => `'${text.replaceAll("'", "''")}'`;
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::power_shell_quote;

/// PowerShell that removes one machine's deadline task.
/// What:
///     `pub(crate) fn remove_deadline_task_script(machine_id: &str) -> String` unregisters `mvm-deadline-<id>` quietly.
///     Its sibling is today's `removeDeadlineTaskScript`.
/// Why:
///     Ending a machine takes its scheduled deadline task along.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removeDeadlineTaskScript = ({ machineId }) => `Unregister-ScheduledTask -TaskName 'mvm-deadline-${machineId}' ...`;
/// ```
pub(crate) fn remove_deadline_task_script(machine_id: &str) -> String {
    let task_name: String = power_shell_quote(format!("mvm-deadline-{machine_id}").as_str());
    return format!(
        "Unregister-ScheduledTask -TaskName {task_name} -Confirm:$false -ErrorAction SilentlyContinue | Out-Null"
    );
}
