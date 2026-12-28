//! What:
//!  Which of the commands the tests start are the shared bound,
//!  and how one is recognised from its environment or from a `Command` about to be started.
//! Why:
//!   Most wrapped commands run under a per-test bound the control chose,
//!   and one shape runs under a bound every test shares:
//!   a command carrying `MONOCHROMATIC_TEST_COMMAND_BOUND_SECONDS=600` in its environment,
//!   whose backstop stands in for the wall-clock bound the guard replaced.
//!  The monitor watches only that shape by itself,
//!  because the per-test bounds already end their own commands,
//!  and a control that starts a command of its own shape registers it with `watch` instead.
//!  The question is asked twice:
//!  of a process read from `/proc` (its environment,
//!  because the line names no outside bound program),
//!  and of a `Command` before it is started.
//!  This needs no outside program:
//!  uutils coreutils' `timeout` refuses arguments that are not text and exits 124 rather than dying by `SIGKILL`,
//!  while the harness's own wait ends the group with `SIGKILL` on either coreutils.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isShared = (command: Command) => boundOf(command) === SHARED_BACKSTOP_SECONDS;
//! ```
use super::supervisor_limits::SHARED_BACKSTOP_SECONDS;
use crate::support_program_names_and_time_bound::COMMAND_BOUND_VARIABLE;
use std::ffi::OsStr;
use std::process::Command;

/// Whether a process carries the shared backstop in its environment.
pub fn process_carries_shared_bound(pid: i32) -> bool {
    let Ok(bytes) = std::fs::read(format!("/proc/{pid}/environ")) else {
        return false;
    };
    let shared: String = format!("{COMMAND_BOUND_VARIABLE}={SHARED_BACKSTOP_SECONDS}");
    return bytes
        .split(|byte| {
            return *byte == 0;
        })
        .any(|entry| {
            return entry == shared.as_bytes();
        });
}

/// Whether a command about to be started is the shared bound.
pub fn is_shared(command: &Command) -> bool {
    return command.get_envs().any(|(name, value)| {
        return name == OsStr::new(COMMAND_BOUND_VARIABLE)
            && value == Some(OsStr::new(SHARED_BACKSTOP_SECONDS));
    });
}
