//! What:
//!  The lines the slot-state driver prints on standard output and standard error.
//! Why:
//!  The TypeScript driver prints one kept-guest line,
//!  one step-finished line,
//!  a no-guest-destroyed error and a destruction-also-failed error.
//!  Keeping the formatting in one typed seam lets tests capture exact streams.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.log(`git-policy slot-state guest: --keep-guest kept '${name}' to inspect and destroy`);
//! console.error(`git-policy slot-state guest: destroying '${name}' also failed: ${String(destruction)}`);
//! ```

/// Import the driver's typed error record.
/// What:
///     `CheckGuestSlotMoveError` holds a shared-helper refusal or a snapshot verification error,
/// keeping the original class name beside the sentence.
/// Why:
///     `destroy_also_failed_line` prints a destruction failure's sentence beside the first failure's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestSlotMoveError } from './check-guest-slot-move-error.ts';
/// ```
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;

/// What:
///  The prefix every line of this driver carries.
/// Why:
///  A person reading a shared log line knows which guest driver wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'git-policy slot-state guest'
/// ```
pub const LABEL: &str = "git-policy slot-state guest";

/// What:
///  Where the driver writes its standard output and standard error lines.
/// Why:
///  A production run prints them,
///  while a fixture test records them exactly without replacing process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Output = { stdoutLine(line: string): void; stderrLine(line: string): void };
/// ```
pub trait CheckGuestSlotMoveOutput {
    /// Write one complete line to standard output.
    fn stdout_line(
        &mut self,
        line: &str,
    );
    /// Write one complete line to standard error.
    fn stderr_line(
        &mut self,
        line: &str,
    );
}

/// What:
///  The production output that writes to the process's own streams.
/// Why:
///  The runnable driver prints to the terminal a person watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
pub struct TerminalCheckGuestSlotMoveOutput;

/// What:
///     `impl CheckGuestSlotMoveOutput for TerminalCheckGuestSlotMoveOutput` prints each line to the process's own stream
///     with `println!` and `eprintln!`.
/// Why:
///     The runnable driver prints to the terminal a person watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
impl CheckGuestSlotMoveOutput for TerminalCheckGuestSlotMoveOutput {
    /// Print one line to standard output.
    fn stdout_line(
        &mut self,
        line: &str,
    ) {
        println!("{line}");
    }

    /// Print one line to standard error.
    fn stderr_line(
        &mut self,
        line: &str,
    ) {
        eprintln!("{line}");
    }
}

/// What:
///  The line a run prints when `--keep-guest` kept the guest it created.
/// Why:
///  A person inspecting a failed run learns that the guest still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${LABEL}: --keep-guest kept '${name}' to inspect and destroy`
/// ```
pub fn kept_guest_line(name: &str) -> String {
    return format!("{LABEL}: --keep-guest kept '{name}' to inspect and destroy");
}

/// What:
///  The line a run prints on standard error when no guest was created to destroy.
/// Why:
///  A refused creation leaves this run owning nothing,
///  and the person reads why nothing was destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${LABEL}: no guest was destroyed, because this run did not create '${name}'`
/// ```
pub fn no_guest_destroyed_line(name: &str) -> String {
    return format!("{LABEL}: no guest was destroyed, because this run did not create '{name}'");
}

/// What:
///  The line printed beside a first failure when destroying its guest also failed.
/// Why:
///  The first failure stays the reported one,
///  and the destruction news must still reach the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${LABEL}: destroying '${name}' also failed: ${String(destruction)}`
/// ```
pub fn destroy_also_failed_line(
    name: &str,
    destruction: &CheckGuestSlotMoveError,
) -> String {
    return format!(
        "{LABEL}: destroying '{name}' also failed: {}: {}",
        destruction.name(),
        destruction.message()
    );
}

/// What:
///  The line printed after a step returned successfully.
/// Why:
///  The person reads which step finished and where its logs sit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${LABEL}: step '${step}' finished; logs in ${logDir}`
/// ```
pub fn step_finished_line(
    step: &str,
    log_dir: &str,
) -> String {
    return format!("{LABEL}: step '{step}' finished; logs in {log_dir}");
}
