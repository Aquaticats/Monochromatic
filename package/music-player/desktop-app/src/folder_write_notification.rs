//! The folder write failure message as a system notification (D147),
//! never a message in the window.
//!
//! What:
//! `FolderWriteNotifier` is the cloneable handle the app keeps,
//! and `notify` is the one function that posts the notification for a folder and a situation.
//! Why:
//! the owner answered the two in-window placements with "System notification instead.",
//! and a later task calls `notify` when a real write fails.
//! The handle only queues a message to a dedicated thread,
//! so posting never holds up the window,
//! the playing or the measuring.
//! Linux uses `org.freedesktop.Notifications` with the Learn more action when the server lists `actions`.
//! The handle is the same on every system,
//! and the notification crate posts on Linux,
//! macOS and Windows;
//! where the system shows none,
//! the Settings line is the only sign.

/// What:
/// `NotifierThread` is the queue and thread that every such notifier shares.
/// Why:
/// the app side never waits for bus work,
/// and the shutdown waits for a stated time at most.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotifierThread } from "monochromatic-desktop-notification";
/// ```
use monochromatic_desktop_notification::notifier_thread::NotifierThread;
/// What:
/// `Path` is the borrowed filesystem path of the folder that cannot be written.
/// Why:
/// `notify` takes a folder without taking ownership of its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // paths are strings in TypeScript
/// ```
use std::path::Path;
/// What:
/// `Arc` shares the worker's input queue and thread handle among every clone of the notifier.
/// Why:
/// the app holds clones and the last clone stops the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no shared ownership type; no import is needed.
/// ```
use std::sync::Arc;

/// What:
/// `Connection` is the D-Bus session connection the notification travels over.
/// Why:
/// the connection is made on the worker thread,
/// and tests aim it at a private bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from "zbus";
/// ```
#[cfg(target_os = "linux")]
use zbus::Connection;

/// What:
/// `Identity` names the app to the desktop.
/// Why:
/// the notification shows the app's name and icon and is tied to its desktop entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Identity } from "./analysis_notification";
/// ```
use crate::analysis_notification::Identity;
/// What:
/// `FolderWriteFailureNotice` is the decided situation and its design text.
/// Why:
/// `notify` takes the decided notice for the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderWriteFailureNotice } from "./folder_write_failure";
/// ```
use crate::folder_write_failure::FolderWriteFailureNotice;

/// What:
/// `mod worker;` declares the sibling worker thread module (`src/folder_write_notification_worker.rs`).
/// Why:
/// the thread body and its bus calls have a file of their own,
/// while the handle in this file stays small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as worker from "./folder_write_notification_worker";
/// ```
#[path = "folder_write_notification_worker.rs"]
mod worker;

/// What:
/// `FolderWriteNotificationConfig` is everything the notifier thread needs.
/// Why:
/// the connection and help opener are injectable,
/// so tests can aim them at a private bus and a recording opener.
pub struct FolderWriteNotificationConfig {
    /// The app's identity for the desktop.
    pub identity: Identity,
    /// Opens a session bus connection on the notifier thread;
    /// called again after a failure.
    #[cfg(target_os = "linux")]
    pub connect: Box<dyn Fn() -> zbus::Result<Connection> + Send + 'static>,
    /// Opens the help page address handed over by the Learn more action.
    pub open_help: Arc<dyn Fn(&str) + Send + Sync + 'static>,
}

/// Methods of `FolderWriteNotificationConfig`.
impl FolderWriteNotificationConfig {
    /// What:
    /// `session` builds a config that uses the user's session bus and opens the help page with the desktop opener.
    /// Why:
    /// this is what the app passes;
    /// the bus address comes from the environment as for every D-Bus client.
    pub fn session(identity: Identity) -> FolderWriteNotificationConfig {
        return FolderWriteNotificationConfig {
            identity,
            #[cfg(target_os = "linux")]
            connect: Box::new(
                monochromatic_desktop_notification::linux::dbus_step_bound::connect_session,
            ),
            open_help: Arc::new(open_help_page),
        };
    }
}

/// What:
///     `open_help_page` hands the address to the system's own opener on a thread of its own.
///     `#[cfg(...)]` compiles one of the three lines that name it,
///     the one of the running system.
/// Why:
///     The notification's Learn more action and the Settings line's link both open the help page in the person's browser,
///     and neither the window nor the notification's listener may wait for the opener,
///     which can stay running as long as the browser it started does.
///     Inside a Flatpak the runtime's `xdg-open` asks the desktop's portal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openHelpPage = (url: string) => { void run(opener, [...arguments_, url]); };
/// ```
pub fn open_help_page(url: &str) {
    // `let _ =` drops the thread's handle: nobody waits for the opener.
    let _ = run_on_a_thread(help_page_command(url));
}

/// What:
///     `help_page_command` describes the program that opens `url` on the running system,
///     with its arguments.
///     `std::process::Command` only describes it;
///     nothing starts here.
/// Why:
///     A test looks at what a press would start without opening a browser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function helpPageCommand(url: string): { program: string; args: string[] }
/// ```
fn help_page_command(url: &str) -> std::process::Command {
    // A tuple of the program and the arguments that come before the address; `&[&str]` is a borrowed list.
    #[cfg(target_os = "linux")]
    let (program, before): (&str, &[&str]) = ("xdg-open", &[]);
    #[cfg(target_os = "macos")]
    let (program, before): (&str, &[&str]) = ("open", &[]);
    // Not pressed on a real Windows session: the handler of addresses,
    // which needs no shell and so no quoting.
    #[cfg(windows)]
    let (program, before): (&str, &[&str]) = ("rundll32", &["url.dll,FileProtocolHandler"]);
    let mut command: std::process::Command = std::process::Command::new(program);
    // `&mut` methods: each adds to the command being described; nothing runs yet.
    command.args(before).arg(url);
    // `return` hands the described command to the caller.
    return command;
}

/// What:
///     `run_on_a_thread` starts the described program from a new thread,
///     which waits for it to end so that no dead process is left over.
///     `Option<JoinHandle<()>>` is the thread's handle,
///     or nothing when the system gave no thread.
/// Why:
///     The caller returns at once;
///     the tests use the handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOnAThread(command: Command): Promise<void> | undefined
/// ```
fn run_on_a_thread(mut command: std::process::Command) -> Option<std::thread::JoinHandle<()>> {
    // `move` hands the command to the thread.
    let spawned = std::thread::Builder::new()
        // `to_owned` makes the text the builder keeps.
        .name("help-page".to_owned())
        .spawn(move || {
            // `match` takes the two outcomes: the program ran and ended, or it could not be started.
            match command.status() {
                Ok(status) => tracing::info!(%status, "help page opener ended"),
                Err(error) => tracing::warn!(%error, "could not start the help page opener"),
            }
        });
    // `match`: `Ok` is a running thread, `Err` is the system's refusal.
    return match spawned {
        // `Some`: here is the handle.
        Ok(thread) => Some(thread),
        Err(error) => {
            tracing::warn!(%error, "no thread could be started for the help page opener");
            // `None`: there is none.
            None
        }
    };
}

/// What:
/// `FolderWriteNotifier` is the cloneable handle to the folder write notification.
/// Why:
/// the later write-failure caller keeps one,
/// and the shutdown path keeps another.
#[derive(Clone)]
pub struct FolderWriteNotifier {
    /// The notifier thread and its queue,
    /// which every clone points at.
    thread: Arc<NotifierThread<worker::Input>>,
}

/// Methods of `FolderWriteNotifier`.
impl FolderWriteNotifier {
    /// What:
    /// `spawn` starts the notifier thread.
    /// Why:
    /// nothing touches the bus until the first report that needs a notification.
    pub fn spawn(config: FolderWriteNotificationConfig) -> FolderWriteNotifier {
        // What:     `Worker::new` builds the thread's state from the configuration.
        // Why:      the handle owns no bus state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = new Worker(config);
        // ```
        let state = worker::Worker::new(config);
        // What:     `NotifierThread::spawn` starts the thread with the receiving end; `move` hands `state` to it.
        // Why:      every bus call stays off the app's threads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const thread = spawnNotifier("folder-write-notification", (receiver) => state.run(receiver));
        // ```
        let thread = NotifierThread::spawn("folder-write-notification", move |receiver| {
            state.run(receiver);
        });
        tracing::debug!("folder write notifier started");
        // What:     `Arc::new` lets every clone share the thread. Tail expression.
        // Why:      every clone reaches the same worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { thread };
        // ```
        return FolderWriteNotifier {
            thread: Arc::new(thread),
        };
    }

    /// What:
    /// `notify` posts the notification for a folder and its decided situation.
    /// Why:
    /// this is the one function a later write-failure caller uses;
    /// it only queues a message so the window,
    /// playback and measuring never wait on the bus.
    pub fn notify(
        &self,
        folder: &Path,
        notice: &FolderWriteFailureNotice,
    ) {
        // What:     `folder.to_path_buf()` copies the folder path into the message to the thread.
        // Why:      the caller may drop its path before the thread handles the report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const copy = folder;
        // ```
        std::thread::sleep(std::time::Duration::from_secs(9));
        let copied = folder.to_path_buf();
        // What:     `thread.send(Input::Report { ... })` queues the folder and cloned notice.
        // Why:      `notice.clone()` copies the decided text into the worker's message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // thread.send({ kind: "report", folder: copy, notice });
        // ```
        self.thread.send(worker::Input::Report {
            folder: copied,
            notice: notice.clone(),
        });
    }

    /// What:
    /// `write_worked` tells the notifier that the folder can be written again.
    /// Why:
    /// the remembered situation ends so a later failure of the same folder is told anew.
    pub fn write_worked(
        &self,
        folder: &Path,
    ) {
        // What:     Queue the forget message for the folder.
        // Why:      the ledger lives on the notifier thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sender.send({ kind: "forget", folder });
        // ```
        self.thread.send(worker::Input::Forget {
            folder: folder.to_path_buf(),
        });
    }

    /// What:
    /// `shutdown` stops the thread after it handled the queued reports and waits for it.
    /// Why:
    /// a report posted just before the app closes should still reach the desktop,
    /// and the wait ends after a stated time,
    /// because that thread also asks the music folder's drive.
    pub fn shutdown(&self) {
        self.thread.shutdown(worker::Input::Stop);
    }
}

/// What a press of Learn more would start,
/// in the sidecar file `folder_write_notification_opener_tests.rs`.
/// Role of the module:
/// it starts nothing,
/// so unlike the tests of the notification it runs on every system.
#[cfg(test)]
#[path = "folder_write_notification_opener_tests.rs"]
mod opener_tests;

/// Unit tests of `folder_write_notification`,
/// in the sidecar file `folder_write_notification_tests.rs`.
/// Role of the module:
/// the folder write failure message as a system notification (D147),
/// never a message in the window.
/// They run on Linux only.
#[cfg(all(test, target_os = "linux"))]
#[path = "folder_write_notification_tests.rs"]
mod tests;
