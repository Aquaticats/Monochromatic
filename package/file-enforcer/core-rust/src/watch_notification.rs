//! What:
//!  The desktop notification `watch` sends after it reverts a hand-edited generated file.
//! Why:
//!  The retired TypeScript watcher told the desktop when a managed file was edited from outside and put back
//! (`package/file-enforcer/core/src/watch/notify.ts` at `e7b5130459^`),
//! and the Rust watcher lost that message.
//!  One `notify-send` carries the app name,
//! the title and a body naming the file,
//! with one bounded attempt whose failure is ignored so a missing desktop never fails the watch run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function notifyManagedFileEdited(path: string): void
//! ```

/// Imports `Command`,
/// `Stdio` from `std::process`.
use std::process::{
    Command,
    Stdio,
};
/// Imports `JoinHandle` from `std::thread`.
use std::thread::JoinHandle;
/// Imports `Duration`,
/// `Instant` from `std::time`.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Names the desktop program implementing the Freedesktop notification boundary.
/// Why:
///  The other desktop notifiers of this repository send through the same executable,
/// so a desktop rule for it covers them all.
///
///  A test build names a program that does nothing,
/// so no test of this crate reaches the desktop of the person who runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTIFICATION_COMMAND = 'notify-send';
/// ```
const NOTIFICATION_COMMAND: &str = if cfg!(test) { "/bin/true" } else { "notify-send" };

/// What:
///  The application name the desktop attributes this watcher's notifications to.
/// Why:
///  A person can tell the file-enforcer watcher from Pi and Claude Code notifications.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTIFICATION_APP_NAME = 'file-enforcer';
/// ```
const NOTIFICATION_APP_NAME: &str = "file-enforcer";

/// What:
///  The title every write-protection notification carries.
/// Why:
///  The title is the same one the retired TypeScript watcher used,
/// so a popup is recognizable before it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTIFICATION_TITLE = 'file-enforcer: write protected';
/// ```
const NOTIFICATION_TITLE: &str = "file-enforcer: write protected";

/// What:
///  Milliseconds after which one notification attempt is killed,
/// as a `Duration` (the sibling type `std::time::Instant` names a point,
///  not a span).
/// Why:
///  It is the 6 s bound `package/claude-cpu-cap` and `package/pi-plugin/agent-settled-notification` use,
///  about twice the worst of twenty real notifications measured on this host
///  (20 ms to 3 060 ms at load average 81 to 96),
///  and far below the 25 s GLib method-call default `notify-send` would otherwise wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTIFICATION_ATTEMPT_TIMEOUT = 6_000;
/// ```
const NOTIFICATION_ATTEMPT_TIMEOUT: Duration = Duration::from_secs(6);

/// What:
///  How often the wait checks whether the notification child exited.
/// Why:
///  The standard library has no timed wait,
/// so a short poll bound by the deadline keeps the attempt bounded without another dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_POLL = 10;
/// ```
const WAIT_POLL: Duration = Duration::from_millis(10);

/// What:
///  Builds the arguments of one write-protection notification.
/// Why:
///  Each value stays a separate argument,
/// so a path holding shell punctuation is never read as syntax.
///  No urgency is named:
/// the file is already put back,
/// so nobody has to act,
/// and a critical notification stays on the screen until somebody closes it
/// (owner,
/// 2026-12-16:
/// "Make file-enforcer notifications not persistent.").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notificationArguments(path: string): string[] {
///   return [`--app-name=${NOTIFICATION_APP_NAME}`, NOTIFICATION_TITLE,
///     `"${path}" was modified externally and has been reverted.`];
/// }
/// ```
fn notification_arguments(path: &str) -> Vec<String> {
    return vec![
        format!("--app-name={NOTIFICATION_APP_NAME}"),
        NOTIFICATION_TITLE.to_string(),
        format!("\"{path}\" was modified externally and has been reverted."),
    ];
}

/// What:
///  Runs one notification attempt under a deadline and reports whether it exited zero.
///  `bool` is the success flag (TS:
///  `boolean`).
/// Why:
///  The caller ignores a failure,
/// but a test can see the child really ran and a missing program or a child that outlives its bound returns `false`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run_notification(command: string, args: string[], timeout: number): Promise<boolean> {
///   const child = spawn(command, args, { stdio: 'ignore' });
///   try {
///     const status = await waitWithTimeout(child, timeout); // kill and wait on timeout
///     return status?.code === 0;
///   } catch { return false; }
/// }
/// ```
fn run_notification(
    command: &str,
    arguments: &[String],
    timeout: Duration,
) -> bool {
    // What:     `Command::new(command)` builds a process invocation without a shell;
    //           `.args(arguments)` passes each element as one own argument,
    //           and the three `Stdio::null()` values leave no terminal or pipe attached,
    //           so a notifier that floods its streams can neither block nor write to the terminal.
    // Why:      A watch cycle must not be held or broken by a desktop program's absence,
    //           refusal or output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(command, arguments, { stdio: 'ignore' });
    // ```
    let mut invocation = Command::new(command);
    invocation
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // What:     `invocation.spawn()` starts the child and returns a handle or an operating-system error.
    // Why:      A missing executable is a failed notification and not a failed watch run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spawned = trySpawn(invocation); if (spawned === undefined) return false;
    // ```
    let Ok(mut child) = invocation.spawn() else {
        return false;
    };
    // What:     `Instant::now() + timeout` is the instant after which the child must be killed.
    // Why:      `notify-send` waits for the notification server,
    //           so an unanswered bus would otherwise hold it for GLib's 25 s default.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + timeout;
    // ```
    let deadline = Instant::now() + timeout;
    loop {
        // What:     `child.try_wait()` answers whether the child has exited without blocking.
        // Why:      Polling with a deadline lets this thread kill and reap a child that never answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = child.tryWait();
        // ```
        match child.try_wait() {
            // What:     `Ok(Some(status))` means the child exited and has been reaped.
            // Why:      `status.success()` reports whether the desktop accepted the notification;
            //           the caller ignores false, while a test can assert the run completed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return status.success;
            // ```
            Ok(Some(status)) => return status.success(),
            // What:     `Ok(None)` means the child is still running.
            // Why:      The loop waits until the deadline and then kills it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (stillRunning) { if (performance.now() >= deadline) { killAndWait(child); return false; } await sleep(10); }
            // ```
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
                std::thread::sleep(WAIT_POLL);
            }
            // What:     `Err(_)` is the operating system failing to report the child's status.
            // Why:      A failed wait is a failed notification;
            //           kill and reap the child so it cannot outlive the watch run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // killAndWait(child); return false;
            // ```
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// What:
///  The notification work `watch` started and must let finish before its server thread ends.
///  `Vec<JoinHandle<()>>` is a growable list of handles to threads that each return nothing
///  (sibling:
///  `Vec<u64>`,
///  a list of numbers,
///  and `Option<JoinHandle<()>>`,
///  a list of at most one).
/// Why:
///  A desktop that is slow,
///  refusing or absent must not hold a watch cycle,
///  yet a notification still running when the watch ends is joined so it is not cut off or left as a stray process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchNotifier = { pending: Promise<void>[] };
/// ```
#[derive(Default)]
pub struct WatchNotifier {
    /// Handles to the notification threads this watch started.
    handles: Vec<JoinHandle<()>>,
}

/// What:
///  Starting notifications and joining them when the watch ends.
/// Why:
///  `watch` asks for a notification after it reverts a hand edit and keeps watching while the desktop is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchNotifier {
///   notifyEdited(path: string): void { this.pending.push(notifyManagedFileEdited(path)); }
///   finish(): void { for (const pending of this.pending) await pending; }
/// }
/// ```
impl WatchNotifier {
    /// What:
    ///  Starts one bounded `notify-send` in its own thread and keeps its handle.
    /// Why:
    ///  The watch thread returns at once,
    ///  and the desktop can take its bounded time without holding a cycle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notifyEdited(path: string): void { this.pending.push(notifyManagedFileEdited(path)); }
    /// ```
    pub fn notify_edited(
        &mut self,
        path: &str,
    ) {
        // What:     `path.to_string()` copies the borrowed repo-relative path into an owned string
        //           the new thread can keep after this call returns.
        // Why:      The spawned closure outlives the watch cycle's borrow of `path`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const owned = path;
        // ```
        let owned = path.to_string();
        // What:     `std::thread::spawn(move || { ... })` starts a thread that owns `owned` and
        //           returns a `JoinHandle` kept in `handles`.
        // Why:      The notification runs beside the watch loop and is joined when the watch ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending.push((async () => notifyManagedFileEdited(owned))());
        // ```
        let handle = std::thread::spawn(move || notify_managed_file_edited(&owned));
        self.handles.push(handle);
    }

    /// What:
    ///  Waits for every notification thread this watch started to finish.
    /// Why:
    ///  Each attempt is bounded by its own deadline,
    ///  and joining makes the server thread end only after the last notification has been handed to the desktop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): void { for (const pending of this.pending) await pending; }
    /// ```
    pub fn finish(&mut self) {
        // What:     `drain(..)` removes every handle and yields them one at a time;
        //           `join()` waits for that thread and ignores a panic.
        // Why:      A notification thread never fails the watch run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const pending of this.pending.splice(0)) await pending.catch(() => {});
        // ```
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}

/// What:
///  Joins every notification still running when a `WatchNotifier` is dropped.
/// Why:
///  Every return of `watch_connection` drops its notifier,
///  so no notification thread outlives the server thread without a separate call at each return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dispose(): Promise<void> { return this.finish(); }
/// ```
impl Drop for WatchNotifier {
    /// Join every pending notification when the watch ends.
    fn drop(&mut self) {
        self.finish();
    }
}

/// What:
///  Tells the desktop that a managed file was modified from outside and put back.
///  `path` is a borrowed repo-relative text (TS:
///  `string`);
///  the function returns nothing and never throws.
/// Why:
///  A watch cycle asks for it after reverting a hand edit,
/// restoring the retired TypeScript watcher's notification without letting a missing or refusing desktop fail the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notifyManagedFileEdited(path: string): void {
///   runNotification(NOTIFICATION_COMMAND, notificationArguments(path), NOTIFICATION_ATTEMPT_TIMEOUT);
/// }
/// ```
fn notify_managed_file_edited(path: &str) {
    let arguments = notification_arguments(path);
    let _ = run_notification(NOTIFICATION_COMMAND, &arguments, NOTIFICATION_ATTEMPT_TIMEOUT);
}

/// Unit tests for the notification arguments and the bounded process attempt.
#[cfg(test)]
mod tests {
    use super::*;

    /// The arguments name the application and the edited path as separate words,
    /// and no urgency:
    /// the desktop keeps a critical notification on the screen until somebody closes it.
    #[test]
    fn the_arguments_name_the_path_as_one_word() {
        let arguments = notification_arguments("CLAUDE.md");
        assert_eq!(
            arguments,
            vec![
                "--app-name=file-enforcer",
                "file-enforcer: write protected",
                "\"CLAUDE.md\" was modified externally and has been reverted.",
            ]
        );
    }

    /// A command that exits zero is reported as taken;
    /// a program that does not exist is reported as not taken without panicking.
    #[test]
    fn a_present_command_succeeds_and_a_missing_one_fails_quietly() {
        assert!(run_notification(
            "/bin/true",
            &[],
            Duration::from_secs(2),
        ));
        assert!(!run_notification(
            "/nonexistent/file-enforcer-notify-send",
            &[],
            Duration::from_secs(2),
        ));
    }

    /// A child that outlives its bound is killed and reported as not taken.
    #[test]
    fn a_child_that_outlives_its_bound_is_killed() {
        let started = Instant::now();
        assert!(!run_notification(
            "/bin/sleep",
            &["30".to_string()],
            Duration::from_millis(100),
        ));
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "the bound ended the child without waiting for its sleep"
        );
    }
}
