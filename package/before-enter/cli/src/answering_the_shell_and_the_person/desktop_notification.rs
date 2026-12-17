//! What:
//! Shows a warning as a desktop notification through `notify-send`,
//! without waiting for it.
//! Why:
//! A full-screen program can hide the printed warning;
//! a missing notifier or desktop leaves the print as the only notice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function sendNotification(title: string, body: string): void;
//! ```

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// It never goes through a shell,
/// so no argument has to be quoted.
/// Why:
/// `notify-send` is a separate program,
/// so showing a notification means starting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the choice of where a started program reads and writes.
/// What:
/// `Stdio` says for each of the standard streams whether a started program shares ours,
/// talks to us through a pipe,
/// or gets none.
/// Why:
/// Its output is thrown away,
/// so nothing it says gets into the answer the hook reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// spawn(name, words, { stdio: 'ignore' }); // or 'pipe'
/// ```
use std::process::Stdio;

/// What:
/// Names the desktop notification program.
/// Why:
/// The sibling tools use the same executable,
/// so a desktop firewall rule covers all of them.
/// A test build names a no-op program so no test reaches the desktop.
const NOTIFICATION_COMMAND: &str = if cfg!(test) {
    "/bin/true"
} else {
    "notify-send"
};

/// What:
/// Starts one `notify-send` process and returns at once.
/// Why:
/// The check runs for each submitted line and leaves nothing running;
/// a missing program or desktop is silently ignored.
pub fn send_notification(
    title: &str,
    body: &str,
) {
    // What:
    // `spawn` starts the program and comes back at once.
    // `let _ =` says that the result is left unused on purpose.
    // Why:
    // Nobody waits for the notification,
    // and without a desktop the printed warning is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn('notify-send', [title, body], { stdio: 'ignore' }).unref();
    // ```
    let _ = Command::new(NOTIFICATION_COMMAND)
        .arg("--app-name=before-enter")
        .arg(title)
        .arg(body)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}
