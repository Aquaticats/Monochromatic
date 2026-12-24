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
//! Off Linux the handle exists and does nothing;
//! macOS and Windows have no notification code yet (D122),
//! so there the Settings line is the only sign.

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
#[cfg(target_os = "linux")]
use std::sync::Arc;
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
#[cfg(target_os = "linux")]
use monochromatic_desktop_notification::notifier_thread::NotifierThread;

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
#[cfg(target_os = "linux")]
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
    #[cfg(target_os = "linux")]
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
            connect: Box::new(monochromatic_desktop_notification::dbus_step_bound::connect_session),
            #[cfg(target_os = "linux")]
            open_help: Arc::new(open_help_page),
        };
    }
}

/// What:
/// `open_help_page` starts the desktop opener with the release-pinned help uri.
/// Why:
/// the notification action must open the help page.
/// It is called at the end of the thread that listened for the action,
/// so waiting there for the opener holds up nothing else,
/// and the ended opener does not stay behind as a dead process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openHelpPage(url: string): void { spawnSync("xdg-open", [url]); }
/// ```
#[cfg(target_os = "linux")]
fn open_help_page(url: &str) {
    // What:     `Command::new("xdg-open").arg(url).status()` runs the opener and waits for its end.
    // Why:      Linux keeps an ended process until its parent asked how it ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { status } = spawnSync("xdg-open", [url]);
    // ```
    match std::process::Command::new("xdg-open").arg(url).status() {
        // What:     `Ok(status)` means the opener ran and says how it ended.
        // Why:      an opener that found no browser ends with a failure, which the log then shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.info(status);
        // ```
        Ok(status) => tracing::info!(%status, "folder write help page opener ended"),
        // What:     `Err(error)` logs why the opener could not start.
        // Why:      the notification action did nothing and the log says why.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.warn(error);
        // ```
        Err(error) => tracing::warn!(%error, "could not start the help page opener"),
    }
}

/// What:
/// `FolderWriteNotifier` is the cloneable handle to the folder write notification.
/// Why:
/// the later write-failure caller keeps one,
/// and the shutdown path keeps another.
#[cfg(target_os = "linux")]
#[derive(Clone)]
pub struct FolderWriteNotifier {
    /// The notifier thread and its queue,
    /// which every clone points at.
    thread: Arc<NotifierThread<worker::Input>>,
}

/// Methods of `FolderWriteNotifier`.
#[cfg(target_os = "linux")]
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

/// What:
/// `FolderWriteNotifier` off Linux is a handle that does nothing.
/// Why:
/// macOS and Windows have no notification code yet (D122),
/// so there the Settings line is the only sign of a folder that cannot be written.
#[cfg(not(target_os = "linux"))]
#[derive(Clone)]
pub struct FolderWriteNotifier;

/// Methods of the off-Linux `FolderWriteNotifier`.
#[cfg(not(target_os = "linux"))]
impl FolderWriteNotifier {
    /// What:
    /// `spawn` builds the empty handle.
    /// Why:
    /// it mirrors the Linux constructor.
    pub fn spawn(_config: FolderWriteNotificationConfig) -> FolderWriteNotifier {
        return FolderWriteNotifier;
    }

    /// What:
    /// `notify` does nothing.
    /// Why:
    /// there is no notification code off Linux yet;
    /// the Settings line is the only sign.
    pub fn notify(
        &self,
        _folder: &Path,
        _notice: &FolderWriteFailureNotice,
    ) {
    }

    /// What:
    /// `write_worked` does nothing.
    /// Why:
    /// nothing is remembered off Linux.
    pub fn write_worked(
        &self,
        _folder: &Path,
    ) {
    }

    /// What:
    /// `shutdown` does nothing.
    /// Why:
    /// there is nothing to stop off Linux yet.
    pub fn shutdown(&self) {}
}

/// Unit tests of `folder_write_notification`,
/// in the sidecar file `folder_write_notification_tests.rs`.
/// Role of the module:
/// the folder write failure message as a system notification (D147),
/// never a message in the window.
/// They run on Linux only.
#[cfg(all(test, target_os = "linux"))]
#[path = "folder_write_notification_tests.rs"]
mod tests;
