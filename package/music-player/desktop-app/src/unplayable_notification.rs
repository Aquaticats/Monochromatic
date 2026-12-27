//! The "cannot be played" report as a system notification (D122),
//! never a message in the window.
//!
//! `UnplayableNotifier` is the handle the app keeps.
//! `report` and `shutdown` only post a message to a dedicated thread,
//! so a slow or missing notification service can never block the engine thread that reports the files or the window.
//! That thread owns its own session bus connection,
//! made on the first report that has something new to say,
//! so a library with no broken file costs no connection.
//! It takes the wording and the "told before" rule from `unplayable_notification_logic` and makes the call in
//! the desktop notification crate.
//!
//! - If the bus or the notification service does not answer,
//!   one warning is logged and nothing is drawn in the window;
//!   the row mark still shows the file.
//!   Later reports try again,
//!   because a service that was not up yet at launch may be up at the next report.
//! - The analysis indicator (D107) has its own thread and connection with its own failure rule,
//!   so a failure of one never disables the other.
//!
//! The handle is the same on every system,
//! and the notification crate posts on Linux,
//! macOS and Windows;
//! where the system shows none,
//! the row mark is the only sign.

/// Imports the reason a notification could not be had.
use monochromatic_desktop_notification::NotificationError;
/// Imports the line to the notification server.
use monochromatic_desktop_notification::Poster;
/// Imports the notification that the crate posts and the words for how it is shown.
use monochromatic_desktop_notification::notice::{
    AfterPress,
    Lifetime,
    Notice as SystemNotice,
    Sound,
    Urgency,
};
/// Imports the notifier's own thread.
use monochromatic_desktop_notification::notifier_thread::NotifierThread;
/// Imports the path type that names an unplayable file.
use std::path::PathBuf;
/// Imports the shared ownership type that lets every clone of the notifier reach one worker.
use std::sync::Arc;
/// Imports the receiving end of the channel through which the worker takes its inputs.
use std::sync::mpsc::Receiver;
/// Imports the D-Bus session connection that the notification travels over.
#[cfg(target_os = "linux")]
use zbus::Connection;

/// Imports the identity that names the player to the notification service.
use crate::analysis_notification::Identity;
/// Imports the ledger of told files and the notice that the worker sends.
use crate::unplayable_notification_logic::{
    Ledger,
    Notice,
};

/// What:
/// `UnplayableConfig` is everything the notifier thread needs.
/// Why:
/// the connection is made on that thread,
/// so a test can aim it at a private bus.
pub struct UnplayableConfig {
    /// The app's identity for the desktop,
    /// the same value the analysis indicator uses.
    pub identity: Identity,
    /// Opens a session bus connection on the notifier thread;
    /// called again after a failure.
    #[cfg(target_os = "linux")]
    pub connect: Box<dyn Fn() -> zbus::Result<Connection> + Send + 'static>,
}

/// Methods of `UnplayableConfig`.
impl UnplayableConfig {
    /// What:
    /// `session` builds a config that uses the user's session bus.
    /// Why:
    /// this is what the app passes;
    /// the bus address comes from the environment as for every D-Bus client.
    pub fn session(identity: Identity) -> UnplayableConfig {
        return UnplayableConfig {
            identity,
            #[cfg(target_os = "linux")]
            connect: Box::new(
                monochromatic_desktop_notification::linux::dbus_step_bound::connect_session,
            ),
        };
    }
}

/// What:
/// `Input` is one message to the notifier thread.
/// Why:
/// the app side speaks to the thread through one channel,
/// so the thread has one wait point.
enum Input {
    /// Tell the user about these files.
    Report(
        /// The files that could not be played,
        /// shared with the update the engine sent.
        std::sync::Arc<Vec<PathBuf>>,
    ),
    /// Tell the user about these files that have no sound.
    NoSound(
        /// The files that opened and have no sound,
        /// shared with the update the engine sent.
        std::sync::Arc<Vec<PathBuf>>,
    ),
    /// Successful measurements clear saved as well as in-memory failures.
    Recovered(
        /// The files whose successful measurement clears their saved failure.
        Vec<PathBuf>,
    ),
    /// Close the thread.
    Stop,
}

/// What:
/// `UnplayableNotifier` is the cloneable handle to the notification.
/// Why:
/// the engine's update callback needs one,
/// and the shutdown path needs another.
#[derive(Clone)]
pub struct UnplayableNotifier {
    /// The notifier thread and its queue,
    /// which every clone points at.
    thread: Arc<NotifierThread<Input>>,
}

/// What:
/// `Worker` is the notifier thread's state.
/// Why:
/// the server line and the told-before ledger live together on that thread.
struct Worker {
    /// The line to the notification server,
    /// opened on first use and dropped after a failure.
    line: Poster,
    /// The files the user was already told about,
    /// so that no file is announced twice;
    /// read from the keystore and disk only when a report needs it.
    ledger: Option<Ledger>,
}

/// Methods of `UnplayableNotifier`.
impl UnplayableNotifier {
    /// What:
    /// `spawn` starts the notifier thread.
    /// Why:
    /// nothing touches the bus until a report has a file not told before.
    pub fn spawn(config: UnplayableConfig) -> UnplayableNotifier {
        // Linux hands the connection through, so a test can aim it at a private bus; elsewhere the poster finds its own way.
        #[cfg(target_os = "linux")]
        let line = Poster::on_bus(config.identity, config.connect);
        #[cfg(not(target_os = "linux"))]
        let line = Poster::session(config.identity);
        let worker = Worker {
            line,
            ledger: None,
        };
        let thread = NotifierThread::spawn("unplayable-notification", move |receiver| {
            worker.run(receiver);
        });
        tracing::debug!("unplayable notifier started");
        return UnplayableNotifier {
            thread: Arc::new(thread),
        };
    }

    /// What:
    /// `report` gives the files that could not be played;
    /// they become one notification unless all were told.
    /// Why:
    /// this is called on the engine thread for every report,
    /// so it copies the paths and posts a message.
    pub fn report(
        &self,
        paths: &[PathBuf],
    ) {
        // A copy on the engine's thread is work that grows with the list; a test counts it.
        crate::walked::note(paths.len());
        self.report_shared(std::sync::Arc::new(paths.to_vec()));
    }

    /// Take a list the update already shares,
    /// adding no copy on the engine's thread.
    fn report_shared(
        &self,
        paths: std::sync::Arc<Vec<PathBuf>>,
    ) {
        self.thread.send(Input::Report(paths));
    }

    /// Report files that opened and have no sound.
    pub fn report_no_sound(
        &self,
        paths: &[PathBuf],
    ) {
        crate::walked::note(paths.len());
        self.thread
            .send(Input::NoSound(std::sync::Arc::new(paths.to_vec())));
    }

    /// What:
    /// `hear` takes one update from the engine and keeps what concerns this notification:
    /// files that could not be played,
    /// and measures that prove a file plays again.
    /// `match` picks by the update's kind,
    /// like a `switch` on a tag.
    /// Why:
    /// the app hands every update here on every system,
    /// so no system can be left without one of the two kinds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hear(update: Update): void {
    ///   if (update.kind === 'unplayable') report(update.paths);
    ///   if (update.kind === 'measures') measured(update.measures);
    /// }
    /// ```
    pub fn hear(
        &self,
        update: &crate::command::Update,
    ) {
        match update {
            crate::command::Update::Unplayable(paths) => {
                self.report_shared(std::sync::Arc::clone(paths))
            }
            crate::command::Update::NoSound(paths) => {
                crate::walked::note(paths.len());
                self.thread
                    .send(Input::NoSound(std::sync::Arc::clone(paths)));
            }
            crate::command::Update::Measures(measures) => self.measured(measures),
            // `_` is every other kind, which says nothing about a file that cannot be played.
            _ => {}
        }
    }

    /// A real peak proves that a track decoded.
    /// A duration alone is available even for a broken file.
    pub fn measured(
        &self,
        measures: &[(PathBuf, crate::track_measure::TrackMeasure)],
    ) {
        let mut recovered = Vec::new();
        for (path, measure) in measures {
            if measure.peak_dbtp.is_some() {
                recovered.push(path.clone());
            }
        }
        if !recovered.is_empty() {
            self.thread.send(Input::Recovered(recovered));
        }
    }

    /// What:
    /// `shutdown` stops the thread after it has handled the reports already posted,
    /// and waits for it.
    /// Why:
    /// a report posted just before the app closes should still reach the desktop;
    /// a quit is quick,
    /// so it waits half a second at most (`NOTIFIER_END_WAIT` of the notification crate),
    /// and a report the server has not taken by then is lost.
    pub fn shutdown(&self) {
        self.thread.shutdown(Input::Stop);
    }
}

/// Methods of `Worker`.
impl Worker {
    /// What:
    /// `run` is the thread body:
    /// wait for a report,
    /// handle it,
    /// repeat until told to stop.
    /// Why:
    /// one wait point;
    /// reports are handled in the order they were posted.
    fn run(
        mut self,
        receiver: &Receiver<Input>,
    ) {
        tracing::debug!("unplayable notifier thread running");
        loop {
            match receiver.recv() {
                Ok(Input::Report(paths)) => self.handle(paths.as_slice()),
                Ok(Input::NoSound(paths)) => self.handle_no_sound(paths.as_slice()),
                Ok(Input::Recovered(paths)) => {
                    if self.ledger.is_none() {
                        self.ledger = Ledger::restore_if_present();
                    }
                    if let Some(ledger) = self.ledger.as_mut() {
                        ledger.recovered(&paths);
                    }
                }
                Ok(Input::Stop) | Err(_) => break,
            }
        }
        tracing::debug!("unplayable notifier thread stopped");
    }

    /// What:
    /// `handle` turns one report into a notification,
    /// if it has a file not told before.
    /// Why:
    /// a failed post is logged once and nothing else is shown;
    /// the row mark is the fallback.
    fn handle(
        &mut self,
        paths: &[PathBuf],
    ) {
        self.handle_with(paths, false);
    }

    /// Handles one report of files that have no sound.
    fn handle_no_sound(
        &mut self,
        paths: &[PathBuf],
    ) {
        self.handle_with(paths, true);
    }

    /// Turns one report into a notification with the chosen wording.
    fn handle_with(
        &mut self,
        paths: &[PathBuf],
        no_sound: bool,
    ) {
        if paths.is_empty() {
            return;
        }
        if self.ledger.is_none() {
            self.ledger = Some(Ledger::restore());
        }
        let ledger = self.ledger.as_mut().expect("the ledger was just restored");
        let prepared = if no_sound {
            ledger.prepare_no_sound(paths)
        } else {
            ledger.prepare(paths)
        };
        let Some(batch) = prepared else {
            return;
        };
        match self.deliver(&batch.notice) {
            Ok(()) => {
                if let Some(ledger) = self.ledger.as_mut() {
                    ledger.delivered(batch);
                }
            }
            Err(error) => self.line.failed(
                "unplayable-file notification could not be posted; broken files are marked on their rows only",
                &error,
            ),
        }
    }

    /// What:
    /// `deliver` posts `notice` as one new notification with no button,
    /// of normal weight,
    /// that goes by the server's own rule.
    /// Why:
    /// a file that cannot be played happened once;
    /// the person clears it.
    fn deliver(
        &mut self,
        notice: &Notice,
    ) -> Result<(), NotificationError> {
        // `?` returns a failure to the caller; `.to_string()` copies a borrowed text into an owned one.
        // Windows shows nothing for a player it does not know.
        crate::windows_notification_registration::register_before_a_notification();
        let shown = self.line.post(
            &SystemNotice {
                title: notice.summary.to_string(),
                body: notice.body.clone(),
                urgency: Urgency::Normal,
                channel: None,
                sound: Sound::Allowed,
                lifetime: Lifetime::GoesByItself,
                // `Vec::new()` is an empty list: nothing to press.
                buttons: Vec::new(),
                after_press: AfterPress::Goes,
            },
            // `None`: no callback.
            None,
        )?;
        tracing::info!(id = shown.id(), "unplayable-file notification posted");
        return Ok(());
    }
}

/// Unit tests of `unplayable_notification`,
/// in the sidecar file `unplayable_notification_tests.rs`.
/// Role of the module:
/// the "cannot be played" report as a system notification (D122),
/// never a message in the window.
/// They run on Linux only.
#[cfg(all(test, target_os = "linux"))]
#[path = "unplayable_notification_tests.rs"]
mod tests;
