//! The folder-only fallback that starts `xdg-open`.
//!
//! What:
//!     `open_with_xdg_open` starts `xdg-open` on the folder with the activation token,
//!     and answers from its exit status.
//! Why:
//!     a missing or refusing FileManager1 still opens the folder as the player did before.

/// Imports the borrowed path type.
use std::path::Path;
/// Imports the process types of the folder opener and the channel its waiter answers on.
use std::process::{
    Child,
    Command,
};
/// Imports the channel that receives the opener's exit status.
use std::sync::mpsc;
/// Imports the length of time the opener may stay in the foreground.
use std::time::Duration;

/// Imports the bound that ends the opener's wait.
use super::bus_step::Bound;

/// How long `xdg-open` may stay in the foreground before the folder counts as opened.
/// Why:
///     some desktops' `xdg-open` stays in the foreground until the opened folder's window closes.
///     Written by Claude:
/// two seconds,
///     no workload measurement;
///     on desktops whose `xdg-open` returns it exits in milliseconds,
///     and the bound only spares the person a message that waits for a foreground opener.
const XDG_OPEN_FOREGROUND_BOUND: Duration = Duration::from_secs(2);

/// Opens a folder with `xdg-open`,
/// as the player did before,
/// and checks its exit status.
pub(super) fn open_with_xdg_open(
    folder: &Path,
    activation_token: Option<&str>,
) -> Result<(), String> {
    return open_with_program("xdg-open", folder, activation_token);
}

/// What:
///     `open_with_program` starts `program` on `folder` with the activation token as `XDG_ACTIVATION_TOKEN`,
///     waits for it to end,
///     and answers from its exit status.
/// Why:
///     an opener that stays in the foreground on some desktops is answered as opened after
///     `XDG_OPEN_FOREGROUND_BOUND`,
///     and its waiting thread goes on waiting only to clear the dead process away.
pub(crate) fn open_with_program(
    program: &str,
    folder: &Path,
    activation_token: Option<&str>,
) -> Result<(), String> {
    let mut command: Command = Command::new(program);
    command.arg(folder);
    if let Some(token) = activation_token {
        command.env("XDG_ACTIVATION_TOKEN", token);
    }
    let child: Child = match command.spawn() {
        Ok(child) => child,
        Err(error) => return Err(format!("{program}: {error}")),
    };
    return wait_for_open_program(child, program, &Bound::After(XDG_OPEN_FOREGROUND_BOUND));
}

/// What:
///     `opens_with_program_and_waits` starts `program` on `folder` and lets `bound` end its wait,
///     for the test that ends the wait through a gate instead of a clock.
/// Why:
///     a test of the foreground bound must not depend on how fast the machine starts `program`.
#[cfg(test)]
pub(crate) fn opens_with_program_and_waits(
    program: &str,
    folder: &Path,
    bound: &Bound,
) -> Result<(), String> {
    let child: Child = match Command::new(program).arg(folder).spawn() {
        Ok(child) => child,
        Err(error) => return Err(format!("{program}: {error}")),
    };
    return wait_for_open_program(child, program, bound);
}

/// What:
///     `wait_for_open_program` waits for `child` under `bound`,
///     answers from its exit status,
///     and leaves the process to a thread that goes on waiting when `bound` ends first.
/// Why:
///     every started program must be waited for,
///     and a failed opener must not count as opened.
fn wait_for_open_program(
    child: Child,
    program: &str,
    bound: &Bound,
) -> Result<(), String> {
    return match bound {
        Bound::After(duration) => wait_for_open_program_within(child, program, *duration),
        #[cfg(test)]
        Bound::Gate(gate) => {
            gate.wait_blocking();
            let waiter = std::thread::Builder::new()
                .name(format!("{program}-wait"))
                .spawn(move || {
                    let mut opener = child;
                    let _ = opener.wait();
                });
            return match waiter {
                Ok(_thread) => Ok(()),
                Err(error) => Err(format!("{program}: no thread could wait for it: {error}")),
            };
        }
    };
}

/// What:
///     `wait_for_open_program_within` waits up to `bound` for `child` to end,
///     answers from its exit status,
///     and leaves the process to a thread that goes on waiting when it still runs.
/// Why:
///     the program passes its foreground bound in `Bound::After`.
fn wait_for_open_program_within(
    child: Child,
    program: &str,
    bound: Duration,
) -> Result<(), String> {
    let (exit_tx, exit_rx) = mpsc::channel();
    let waiter = std::thread::Builder::new()
        .name(format!("{program}-wait"))
        .spawn(move || {
            let mut opener = child;
            let _ = exit_tx.send(opener.wait());
        });
    if let Err(error) = waiter {
        return Err(format!("{program}: no thread could wait for it: {error}"));
    }
    return match exit_rx.recv_timeout(bound) {
        Ok(Ok(status)) => {
            if status.success() {
                Ok(())
            } else {
                Err(format!("{program} exited with {status}"))
            }
        }
        Ok(Err(error)) => Err(format!("{program}: {error}")),
        Err(mpsc::RecvTimeoutError::Timeout) => Ok(()),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            Err(format!("{program}: its waiter ended without a status"))
        }
    };
}
