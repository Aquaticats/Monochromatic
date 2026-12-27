//! The notifier thread of the folder write notification (D147).
//!
//! What:
//! `Input` is one message to the thread,
//! and `Worker` holds its connection,
//! delivered-history ledger and warning state.
//! Why:
//! posting must never hold up the window,
//! the playing or the measuring,
//! so the bus work and the history file live on one dedicated thread.

/// What:
/// `Path` and `PathBuf` are the borrowed and owned folder path types.
/// Why:
/// the report carries an owned folder path to the thread and borrows it while deciding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `Arc` shares the help-page opener with the action listener threads.
/// Why:
/// an action arrives on a listener thread after the worker posted the notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // callbacks are garbage collected in TS; no import is needed.
/// ```
use std::sync::Arc;
/// What:
/// `Receiver` is the thread's input channel end.
/// Why:
/// the worker waits on this one channel until told to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an async iterator is the closest TS equivalent
/// ```
use std::sync::mpsc::Receiver;

/// What:
/// `NotificationError` says why a notification could not be had.
/// Why:
/// a failed post is logged with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NotificationError } from "monochromatic-desktop-notification";
/// ```
use monochromatic_desktop_notification::NotificationError;
/// What:
/// `OnPress` is the function a button press calls.
/// Why:
/// Learn more calls the help page's opener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OnPress } from "monochromatic-desktop-notification";
/// ```
use monochromatic_desktop_notification::OnPress;
/// What:
/// `Poster` is one line to the notification server.
/// Why:
/// it connects on first use,
/// forgets a failed connection and warns once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Poster } from "monochromatic-desktop-notification";
/// ```
use monochromatic_desktop_notification::Poster;
/// What:
/// The words for how a notification is shown.
/// Why:
/// this one goes by the server's own rule and offers one button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress, Button, Lifetime, Notice, Sound, Urgency } from "monochromatic-desktop-notification";
/// ```
use monochromatic_desktop_notification::notice::{
    AfterPress,
    Button,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};
/// What:
/// `on_press` makes such a function of a closure.
/// Why:
/// the listener thread keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { onPress } from "monochromatic-desktop-notification";
/// ```
use monochromatic_desktop_notification::on_press;

/// What:
/// `FolderWriteFailureNotice` is the decided folder write situation and its words.
/// Why:
/// the report carries it to the thread unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderWriteFailureNotice } from "./folder_write_failure";
/// ```
use crate::folder_write_failure::FolderWriteFailureNotice;
/// What:
/// The history ledger and the pure content helpers come from the logic module.
/// Why:
/// the worker holds no wording or suppression rules of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Batch, Ledger, supports_actions } from "./folder_write_notification_logic";
/// ```
use crate::folder_write_notification_logic::{
    ACTION_LABEL_LEARN_MORE,
    ACTION_LEARN_MORE,
    Batch,
    Ledger,
    URGENCY_LOW,
};

/// What:
/// `Input` is one message to the notifier thread.
/// Why:
/// the app side and the stop path speak to the thread through one channel.
pub(crate) enum Input {
    /// Post the notification for this folder and situation.
    Report {
        /// The folder that cannot be written,
        /// whose hash is the only part remembered.
        folder: PathBuf,
        /// The decided situation and its design text.
        notice: FolderWriteFailureNotice,
    },
    /// Forget the folder's announced situation because a write worked again.
    Forget {
        /// The folder whose write worked.
        folder: PathBuf,
    },
    /// Close the thread.
    Stop,
}

/// What:
/// `Worker` is the notifier thread's state.
/// Why:
/// the connection,
/// the ledger and the one-warning flag live together on that thread.
pub(crate) struct Worker {
    /// The line to the notification server,
    /// opened on first use and dropped after a failure.
    pub(crate) line: Poster,
    /// Opens the release help page when the Learn more action is pressed.
    pub(crate) open_help: Arc<dyn Fn(&str) + Send + Sync + 'static>,
    /// Which folder and situation was already attempted or delivered;
    /// read from the keystore and disk only when a message needs it.
    pub(crate) ledger: Option<Ledger>,
}

/// Methods of `Worker`.
impl Worker {
    /// What:
    /// `new` builds the thread's state from the configuration.
    /// Why:
    /// the handle starts the thread through one call and owns no bus field itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const worker = new Worker(config);
    /// ```
    pub(crate) fn new(
        config: crate::folder_write_notification::FolderWriteNotificationConfig
    ) -> Worker {
        // What:     This struct holds the config's opener and a poster that has not connected.
        // Why:      the connection and history load happen on the worker thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { line: new Poster(config.identity, config.connect), openHelp: config.openHelp, ledger: Ledger.new() };
        // ```
        // Linux hands the connection through, so a test can aim it at a private bus; elsewhere the poster finds its own way.
        #[cfg(target_os = "linux")]
        let line = Poster::on_bus(config.identity, config.connect);
        #[cfg(not(target_os = "linux"))]
        let line = Poster::session(config.identity);
        return Worker {
            line,
            open_help: config.open_help,
            ledger: None,
        };
    }

    /// What:
    /// `run` waits for a report or stop and handles it in order.
    /// Why:
    /// one wait point and one thread keep every bus call off the app threads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function run(worker: Worker, receiver: Receiver<Input>): Promise<void> { ... }
    /// ```
    pub(crate) fn run(
        mut self,
        receiver: &Receiver<Input>,
    ) {
        tracing::debug!("folder write notifier thread running");
        // What:     The loop reads reports until Stop or a closed channel.
        // Why:      reports are handled in the order the app posted them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (;;) { const input = await receiver.recv(); ... }
        // ```
        loop {
            // What:     `match receiver.recv()` distinguishes a report, Stop and a disconnected sender.
            // Why:      a dropped last handle or Stop ends the thread.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const input = receiver.recv();
            // ```
            match receiver.recv() {
                // What:     `Ok(Input::Report { folder, notice })` handles one folder write report.
                // Why:      the thread decides and posts on this thread.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case "report": self.handle(folder, notice); break;
                // ```
                Ok(Input::Report {
                    folder,
                    notice,
                }) => self.handle(&folder, &notice),
                // What:     `Ok(Input::Forget { folder })` clears the folder's remembered situation.
                // Why:      a later failure in the same situation is told anew.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case "forget": self.ledger.forget(folder); break;
                // ```
                Ok(Input::Forget {
                    folder,
                }) => {
                    if self.ledger.is_none() {
                        self.ledger = Ledger::restore_if_present();
                    }
                    if let Some(ledger) = self.ledger.as_mut() {
                        ledger.forget(&folder);
                    }
                }
                // What:     `Ok(Input::Stop)` ends the thread cleanly.
                // Why:      shutdown asked the thread to stop after its queued work.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case "stop": break;
                // ```
                Ok(Input::Stop) | Err(_) => break,
            }
        }
        tracing::debug!("folder write notifier thread stopped");
    }

    /// What:
    /// `handle` posts one folder write notification if the folder and situation are new.
    /// Why:
    /// a repeat posts nothing,
    /// and a failure logs one warning without folder names and shows nothing in the window.
    pub(crate) fn handle(
        &mut self,
        folder: &Path,
        notice: &FolderWriteFailureNotice,
    ) {
        // The list is read here, when the first message needs it, because reading it asks the keystore for its key.
        if self.ledger.is_none() {
            self.ledger = Some(Ledger::restore());
        }
        // What:     `prepare` decides whether this folder and situation needs a notification.
        // Why:      a repeat never connects or logs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const batch = self.ledger.prepare(folder, notice); if (!batch) return;
        // ```
        let Some(batch) = self
            .ledger
            .as_mut()
            .expect("the ledger was just restored")
            .prepare(folder, notice)
        else {
            return;
        };
        // What:     `match self.deliver(&batch)` commits only after success and warns only after failure.
        // Why:      D122's order keeps the service's acceptance before the saved record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { self.deliver(batch); self.ledger.delivered(batch); } catch (e) { self.warnOnce(e); }
        // ```
        match self.deliver(&batch) {
            // What:     `Ok(())` means the service accepted the notification, so the ledger records it.
            // Why:      the folder and situation stay quiet in this process and after a restart.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "ok": self.ledger.delivered(batch); break;
            // ```
            Ok(()) => {
                if let Some(ledger) = self.ledger.as_mut() {
                    ledger.delivered(batch);
                }
            }
            // What:     `Err(error)` logs the one warning and leaves the window untouched.
            // Why:      a folder that cannot be written still has the Settings line as its sign.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case "error": self.warn_once(error); break;
            // ```
            Err(error) => self.warn_once(&error),
        }
    }

    /// What:
    /// `deliver` posts `batch` as a new notification with the Learn more button.
    /// Why:
    /// D147 asks for one notification with the design's title and paragraph;
    /// the button is left out by a server that draws none,
    /// and only the three change messages may make a sound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function deliver(batch: Batch): void
    /// ```
    fn deliver(
        &mut self,
        batch: &Batch,
    ) -> Result<(), NotificationError> {
        // `Arc::clone` shares the opener with the listener thread.
        let opener = Arc::clone(&self.open_help);
        // `.clone()` copies the address for the closure, which outlives this call.
        let help_url: String = batch.content.help_url.clone();
        // `move |_key|` is a closure that takes the two values along and ignores the key.
        let press: OnPress = on_press(move |_key: &str| {
            tracing::info!("folder write Learn more opened the help page");
            let _ = (&opener, &help_url);
        });
        // `==` compares the urgency byte of the decided words.
        let low = batch.content.urgency == URGENCY_LOW;
        let notice = Notice {
            title: batch.content.title.clone(),
            body: batch.content.body.clone(),
            // `if` is an expression here, as `?:` is in TypeScript.
            urgency: if low { Urgency::Low } else { Urgency::Normal },
            channel: None,
            sound: if low { Sound::Silent } else { Sound::Allowed },
            lifetime: Lifetime::GoesByItself,
            // `vec![...]` is a list with these items; `.to_string()` makes owned texts.
            buttons: vec![Button {
                key: ACTION_LEARN_MORE.to_string(),
                label: ACTION_LABEL_LEARN_MORE.to_string(),
            }],
            after_press: AfterPress::Goes,
        };
        // `?` returns a failure; `Some` hands the callback over.
        // Windows shows nothing for a player it does not know.
        crate::windows_notification_registration::register_before_a_notification();
        let shown = self.line.post(&notice, Some(press))?;
        tracing::info!(id = shown.id(), "folder write notification posted");
        return Ok(());
    }

    /// What:
    /// `warn_once` logs the first failed post as one warning without folder names and later ones at debug level.
    /// Why:
    /// a desktop with no notification service must not repeat the warning for every report or leak a folder name.
    pub(crate) fn warn_once(
        &mut self,
        error: &NotificationError,
    ) {
        // What:     `self.line.failed(...)` warns the first time and logs at debug level afterwards.
        // Why:      the line in Settings stands, so one warning is enough.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.line.failed("... could not be posted; the line in Settings stands", error);
        // ```
        self.line.failed(
            "folder write notification could not be posted; the line in Settings stands",
            error,
        );
    }
}
