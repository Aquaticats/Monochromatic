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

/// What:
/// A description of another program to start.
/// Why:
/// `notify-send` is a separate program,
/// so showing a notification means starting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'std/process';
/// ```
use std::process::Command;

/// What:
/// Where a started program gets its input from and where its output goes.
/// Why:
/// Its output is thrown away,
/// so nothing it says gets into the answer the hook reads.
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
    let child = Command::new(NOTIFICATION_COMMAND)
        .arg("--app-name=before-enter")
        .arg(title)
        .arg(body)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let _ = child;
}
