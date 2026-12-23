//! The notifier thread of the folder write notification (D147),
//! Linux only.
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
/// `Connection` is the session bus connection the worker keeps between reports.
/// Why:
/// the connection is made on first use and reused until a post fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from "zbus";
/// ```
use zbus::Connection;

/// What:
/// `Identity` names the app to the notification service.
/// Why:
/// the posted notification shows the app's name and icon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Identity } from "./analysis_notification";
/// ```
use crate::analysis_notification::Identity;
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
    Batch,
    Ledger,
    supports_actions,
};
/// What:
/// The bus calls come from the wire module.
/// Why:
/// the worker decides when to call them and the wire module knows their shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { capabilities, owner_of_notification_service, post, spawn_action_listener, subscribe_signals } from "./folder_write_notification_wire";
/// ```
use crate::folder_write_notification_wire::{
    capabilities,
    owner_of_notification_service,
    post,
    spawn_action_listener,
    subscribe_signals,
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
    /// The names with which the player introduces itself to the notification service.
    pub(crate) identity: Identity,
    /// Opens the session bus connection,
    /// called again after a failure so a later report can still succeed.
    pub(crate) connect: Box<dyn Fn() -> zbus::Result<Connection> + Send + 'static>,
    /// Opens the release help page when the Learn more action is pressed.
    pub(crate) open_help: Arc<dyn Fn(&str) + Send + Sync + 'static>,
    /// The open session bus connection,
    /// once a connect succeeded.
    pub(crate) connection: Option<Connection>,
    /// Which folder and situation was already attempted or delivered.
    pub(crate) ledger: Ledger,
    /// Whether the first failure was logged as a warning already,
    /// so later failures log at debug level.
    pub(crate) warned: bool,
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
    pub(crate) fn new(config: crate::folder_write_notification::FolderWriteNotificationConfig) -> Worker {
        // What:     This struct holds the config's identity, connect closure and opener with empty connection state.
        // Why:      the connection and history load happen on the worker thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { identity: config.identity, connect: config.connect, openHelp: config.openHelp, connection: undefined, ledger: Ledger.new(), warned: false };
        // ```
        return Worker {
            identity: config.identity,
            connect: config.connect,
            open_help: config.open_help,
            connection: None,
            ledger: Ledger::new(),
            warned: false,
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
        // What:     `Ledger::restore` loads the delivered gallery of folder hashes from disk.
        // Why:      a restart keeps quiet about the folder and situation already announced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.ledger = Ledger.restore();
        // ```
        self.ledger = Ledger::restore();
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
                }) => self.ledger.forget(&folder),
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
        // What:     `prepare` decides whether this folder and situation needs a notification.
        // Why:      a repeat never connects or logs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const batch = self.ledger.prepare(folder, notice); if (!batch) return;
        // ```
        let Some(batch) = self.ledger.prepare(folder, notice) else {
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
            Ok(()) => self.ledger.delivered(batch),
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
    /// `deliver` posts `batch` on the kept or newly made connection.
    /// Why:
    /// a failed post drops the cached connection so a later report tries again.
    fn deliver(
        &mut self,
        batch: &Batch,
    ) -> zbus::Result<()> {
        // What:     `match self.connection.as_ref()` reuses the open connection or makes one.
        // Why:      the connection is made once on this thread and reused until a failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const connection = self.connection ?? await self.connect();
        // ```
        let connection = match self.connection.as_ref() {
            // What:     `Some(existing)` clones the kept connection handle.
            // Why:      the worker keeps its copy for the next report.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // use the existing connection
            // ```
            Some(existing) => existing.clone(),
            // What:     `None` makes the connection through the configured closure.
            // Why:      tests can aim it at a private bus.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const made = self.connect();
            // ```
            None => {
                // What:     `(self.connect)()` opens the session connection under the configured timeout.
                // Why:      the bus may be absent or wedged and must not block forever.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const made = await self.connect();
                // ```
                let made = (self.connect)()?;
                tracing::info!("folder write notifier connected to the session bus");
                // What:     `self.connection = Some(made.clone())` keeps one handle for later reports.
                // Why:      the thread reuses the connection until a post fails.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // self.connection = made;
                // ```
                self.connection = Some(made.clone());
                made
            }
        };
        // What:     `if let Err(error) = self.deliver_on(&connection, batch)` handles a failed call.
        // Why:      the cached connection is dropped so the next report can reconnect.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { await self.deliverOn(connection, batch); } catch (e) { self.connection = undefined; throw e; }
        // ```
        if let Err(error) = self.deliver_on(&connection, batch) {
            // What:     `self.connection = None` forgets the failed connection.
            // Why:      the next report connects again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.connection = undefined;
            // ```
            self.connection = None;
            return Err(error);
        }
        // What:     `Ok(())` means the service accepted the notification. Tail expression.
        // Why:      the caller may save the folder and situation in the history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `deliver_on` asks the server's capabilities,
    /// posts the notification and starts the action listener when actions are supported.
    /// Why:
    /// the subscription is made before `Notify` so an early action or close signal is not lost,
    /// and a server without `actions` gets the text alone.
    fn deliver_on(
        &self,
        connection: &Connection,
        batch: &Batch,
    ) -> zbus::Result<()> {
        // What:     `owner_of_notification_service` looks up who owns the notification name.
        // Why:      the action listener trusts signals only from that peer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const owner = await ownerOfNotificationService(connection).catch(() => undefined);
        // ```
        let owner: Option<String> = match owner_of_notification_service(connection) {
            // What:     `Ok(owner)` keeps the unique bus name.
            // Why:      the listener compares each signal's sender with it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // use owner
            // ```
            Ok(owner) => Some(owner),
            // What:     `Err(error)` logs at debug and leaves no action listener owner.
            // Why:      the text can still be posted without actions.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.debug(error); return undefined;
            // ```
            Err(error) => {
                tracing::debug!(%error, "folder write notification owner lookup failed");
                None
            }
        };
        // What:     `capabilities(connection)` asks whether the server lists `actions`.
        // Why:      D147 offers Learn more only when the server supports it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = await capabilities(connection).catch(() => []);
        // ```
        let listed: Vec<String> = match capabilities(connection) {
            // What:     `Ok(list)` is the server's own capability list.
            // Why:      supports_actions checks it for `actions`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // use list
            // ```
            Ok(list) => list,
            // What:     `Err(error)` logs at debug and treats the capability as absent.
            // Why:      a server whose list cannot be read still gets the text alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.debug(error); return [];
            // ```
            Err(error) => {
                tracing::debug!(%error, "folder write notification capability lookup failed");
                Vec::new()
            }
        };
        // What:     `supports_actions(&listed)` checks the list for the actions capability.
        // Why:      without it the text stands alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actionsSupported = supportsActions(listed);
        // ```
        let actions_supported = supports_actions(&listed);
        // What:     `stream` carries the subscription made before `Notify` when actions are possible.
        // Why:      subscribing first means an immediate signal is buffered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let stream;
        // ```
        let stream: Option<zbus::MessageStream> =
            if actions_supported && owner.is_some() {
                // What:     `subscribe_signals` registers the match rule before the post.
                // Why:      a signal right after `Notify` is not lost.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stream = await subscribeSignals(connection);
                // ```
                match subscribe_signals(connection) {
                    // What:     `Ok(stream)` keeps the early subscription.
                    // Why:      the listener reads it after the notification id is known.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // // use stream
                    // ```
                    Ok(stream) => Some(stream),
                    // What:     `Err(error)` logs at debug and posts the text without actions.
                    // Why:      no action should be offered without a listener.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // console.debug(error); return undefined;
                    // ```
                    Err(error) => {
                        tracing::debug!(%error, "folder write notification action subscription failed");
                        None
                    }
                }
            } else {
                // What:     `None` means no action listener can be made.
                // Why:      the text stands alone.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stream = undefined;
                // ```
                None
            };
        // What:     `let actions_enabled = stream.is_some()` tells whether the notification may offer the action.
        // Why:      the button is sent only together with a listener that can hear it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actionsEnabled = stream !== undefined;
        // ```
        let actions_enabled: bool = stream.is_some();
        // What:     `post` sends the Notify call and returns the notification id.
        // Why:      the listener matches signals against this id.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = await post(connection, self.identity, batch.content, actionsEnabled);
        // ```
        let id: u32 = post(connection, &self.identity, &batch.content, actions_enabled)?;
        // What:     `if let (Some(stream), Some(owner))` starts the listener only when both exist.
        // Why:      an action and its owner are both required to hear it safely.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stream !== undefined && owner !== undefined) { ... }
        // ```
        if let (Some(listening_stream), Some(notification_owner)) = (stream, owner) {
            // What:     `Arc::clone` shares the opener with the listener thread.
            // Why:      the worker keeps its copy for later notifications.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const openHelp = self.openHelp;
            // ```
            let opener = Arc::clone(&self.open_help);
            // What:     `help_url` clones the release-pinned address into the listener thread.
            // Why:      the listener may outlive this call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const helpUrl = batch.content.helpUrl;
            // ```
            let help_url: String = batch.content.help_url.clone();
            // What:     `spawn_action_listener` starts the thread and returns a result.
            // Why:      a thread-start failure is logged and does not hide the posted notification.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { spawnActionListener(stream, owner, id, helpUrl, opener); } catch (e) { console.debug(e); }
            // ```
            if let Err(error) = spawn_action_listener(
                listening_stream,
                notification_owner,
                id,
                help_url,
                opener,
            ) {
                tracing::debug!(%error, "folder write notification action listener could not start");
            }
        }
        // What:     `Ok(())` reports the accepted notification. Tail expression.
        // Why:      the ledger then records the folder and situation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `warn_once` logs the first failed post as one warning without folder names and later ones at debug level.
    /// Why:
    /// a desktop with no notification service must not repeat the warning for every report or leak a folder name.
    pub(crate) fn warn_once(
        &mut self,
        error: &zbus::Error,
    ) {
        // What:     `if self.warned` checks whether the one warning was already logged.
        // Why:      later failures stay at debug level.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.warned) { console.debug(error); return; }
        // ```
        if self.warned {
            tracing::debug!(error = %error, "folder write notification could not be posted again");
            return;
        }
        // What:     `self.warned = true` marks that the one warning went out.
        // Why:      repeated failures do not fill the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.warned = true;
        // ```
        self.warned = true;
        tracing::warn!(
            error = %error,
            "folder write notification could not be posted; the line in Settings stands"
        );
    }
}
