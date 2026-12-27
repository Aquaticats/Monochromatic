//! The progress of a running job on the desktop:
//! a Plasma job where `org.kde.kuiserver` answers,
//! else one notification replaced in place,
//! Linux only.
//!
//! The app's thread owns a `ProgressNotification`,
//! tells it what to show,
//! and hands it back the signals that the listeners forward.

/// Imports the shared pointer through which each listener holds the forwarding function.
use std::sync::Arc;

/// Imports the D-Bus session connection that the calls travel over.
use zbus::Connection;

/// Imports the sorting of a bus error into the reason a caller can act on.
use crate::linux::bus_errors::explain;
/// Imports the service names,
/// the signals and the question whether a service is there.
use crate::linux::freedesktop::{
    Backend,
    BusSignal,
    CLOSED_BY_EXPIRY,
    CLOSED_BY_USER,
    KUISERVER,
    has_owner,
};
/// Imports the poster that says why a job failed,
/// and the action a click on a notification is called.
use crate::linux::poster::{
    ACTION_OF_THE_BODY,
    Poster,
};
/// Imports the two bus objects and the keys of the Pause button.
use crate::linux::progress_messages::{
    ACTION_PAUSE,
    ACTION_RESUME,
    FdoNotification,
    JobView,
};
/// Imports the thread that reads the signals.
use crate::linux::signal_listener::spawn_listener;
/// Imports what is remembered of the server of one connection.
use crate::linux::what_the_server_can_do::ServerAnswer;
/// Imports what hears a click on a notification itself.
use crate::what_every_system_shares::body_clicks;
/// Imports the words of one notification.
use crate::what_every_system_shares::notice::{
    AfterPress,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};
/// Imports the reason a notification could not be had.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports the app's words,
/// what is shown,
/// how it ends and what the person did.
use crate::what_every_system_shares::progress_view::{
    ProgressAction,
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// Something a listener heard about an indicator.
/// The app hands it to `read`,
/// which says what the person did.
/// Its content is this system's own.
#[derive(Clone, Debug)]
pub struct ProgressSignal(
    /// The bus signal.
    BusSignal,
);

/// What a listener thread calls with each signal;
/// it returns false to end the listener.
/// `Arc<dyn Fn ...>` is a shared function that threads may call.
type Forward = Arc<dyn Fn(ProgressSignal) -> bool + Send + Sync + 'static>;

/// Opens the session bus connection,
/// called once;
/// `FnOnce` is a function that can be called one time only.
pub type ConnectOnce = Box<dyn FnOnce() -> zbus::Result<Connection> + Send + 'static>;

/// What:
///     `ProgressNotification` holds the connection,
///     the open job or notification,
///     and which listeners run.
/// Why:
///     One value on the app's thread carries an indicator from job to job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProgressNotification { open(view) {} update(view) {} close(end) {} read(signal) {} }
/// ```
pub struct ProgressNotification {
    /// The app's words and identity.
    look: ProgressLook,
    /// Taken on first use,
    /// so the connect happens once;
    /// a failure is final.
    connect: Option<ConnectOnce>,
    /// The open connection,
    /// once the connect succeeded.
    connection: Option<Connection>,
    /// What the notification server on this connection can do.
    server: ServerAnswer,
    /// Given to each listener.
    forward: Forward,
    /// The Plasma job,
    /// while the job shows the progress.
    job: Option<JobView>,
    /// The notification,
    /// while it shows the progress.
    notification: Option<FdoNotification>,
    /// Whether a listener for the job's signals runs.
    listening_job: bool,
    /// Whether a listener for the notification's signals runs.
    listening_notification: bool,
}

/// Methods of `ProgressNotification`.
impl ProgressNotification {
    /// Build it on the user's session bus with nothing shown.
    /// `forward` is called from a listener thread with each signal,
    /// and returns false once nobody takes them.
    pub fn session(
        look: ProgressLook,
        forward: impl Fn(ProgressSignal) -> bool + Send + Sync + 'static,
    ) -> ProgressNotification {
        // `Box::new` puts the function on the heap so it fits the `ConnectOnce` type.
        return ProgressNotification::on_bus(
            look,
            Box::new(crate::linux::dbus_step_bound::connect_session),
            forward,
        );
    }

    /// The same with a connection of the caller's choosing;
    /// Linux only,
    /// for tests on a private bus.
    pub fn on_bus(
        look: ProgressLook,
        connect: ConnectOnce,
        // `'static`: a listener thread calls it after this call returned.
        forward: impl Fn(ProgressSignal) -> bool + Send + Sync + 'static,
    ) -> ProgressNotification {
        // `Some` marks the function as not used yet; `None` is "nothing".
        return ProgressNotification {
            look,
            connect: Some(connect),
            connection: None,
            // `default()` is the value that has not asked the server.
            server: ServerAnswer::default(),
            // `Arc::new` shares the function between the listeners.
            forward: Arc::new(forward),
            job: None,
            notification: None,
            listening_job: false,
            listening_notification: false,
        };
    }

    /// The connection,
    /// made on first use.
    fn connection(&mut self) -> zbus::Result<Connection> {
        if let Some(existing) = self.connection.as_ref() {
            // `.clone()` copies the handle, not the socket.
            return Ok(existing.clone());
        }
        // `let ... else` returns early when the function was already taken.
        let Some(connect) = self.connect.take() else {
            // `Err` is the failure case; `.to_string()` makes an owned text.
            return Err(zbus::Error::Failure(
                "the session bus connection was already attempted".to_string(),
            ));
        };
        // `?` returns a failure to the caller.
        let made = connect()?;
        tracing::info!("progress notifier connected to the session bus");
        self.connection = Some(made.clone());
        return Ok(made);
    }

    /// Start the signal listener of `backend` once,
    /// before the first request,
    /// so an early button press is not lost.
    fn ensure_listener(
        &mut self,
        connection: &Connection,
        backend: Backend,
    ) -> zbus::Result<()> {
        // `match` picks the flag of this kind of listener.
        let already = match backend {
            Backend::Job => self.listening_job,
            Backend::Notification => self.listening_notification,
        };
        if already {
            return Ok(());
        }
        // `Arc::clone` shares the function with the thread.
        let forward = Arc::clone(&self.forward);
        // `move |signal|` is a closure that takes `forward` with it.
        spawn_listener(connection, backend, move |signal| {
            return forward(ProgressSignal(signal));
        })?;
        match backend {
            Backend::Job => self.listening_job = true,
            Backend::Notification => self.listening_notification = true,
        }
        return Ok(());
    }

    /// Put the indicator up:
    /// a Plasma job if the job server is on the bus,
    /// else a notification.
    /// Plasma's own notification server ignores the progress hint,
    /// so on KDE the job is the only real bar.
    ///
    /// # Errors
    /// When neither can be had.
    pub fn open(
        &mut self,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        // `.map_err(explain)` turns the library's error into the caller's reason.
        return self.open_on_the_bus(view).map_err(explain);
    }

    /// `open`,
    /// with the library's own errors.
    fn open_on_the_bus(
        &mut self,
        view: &ProgressView,
    ) -> zbus::Result<()> {
        let connection = self.connection()?;
        if has_owner(&connection, KUISERVER)? {
            self.ensure_listener(&connection, Backend::Job)?;
            match JobView::open(&connection, &self.look, view) {
                Ok(job) => {
                    self.job = Some(job);
                    return Ok(());
                }
                Err(error) => {
                    tracing::info!(error = %error, "job server refused the job; trying a notification");
                }
            }
        } else {
            tracing::info!("no job server on the session bus; trying a notification");
        }
        self.ensure_listener(&connection, Backend::Notification)?;
        // `&mut` lends the answer so the call can ask the server and keep what it said.
        let posted = FdoNotification::open(&connection, &self.look, view, &mut self.server)?;
        self.notification = Some(posted);
        return Ok(());
    }

    /// Show `view` on whichever indicator is up.
    ///
    /// # Errors
    /// The bus's refusal or a timed-out step.
    pub fn update(
        &mut self,
        view: &ProgressView,
    ) -> Result<(), NotificationError> {
        if let Some(job) = self.job.as_ref() {
            // `None`: the title went with the first update.
            return job.update(view, None).map_err(explain);
        }
        // `.as_mut()` borrows the value so it can be changed.
        if let Some(open) = self.notification.as_mut() {
            return open
                .update(&self.look, view, &mut self.server)
                .map_err(explain);
        }
        tracing::debug!("progress update dropped: no indicator is open");
        return Err(NotificationError::NoAnswer("trial break".to_string()));
    }

    /// Take down whichever indicator is up and forget it.
    ///
    /// # Errors
    /// As `update`.
    pub fn close(
        &mut self,
        end: &ProgressEnd,
    ) -> Result<(), NotificationError> {
        // `.take()` moves the value out and leaves `None`.
        if let Some(job) = self.job.take() {
            return job.terminate(end).map_err(explain);
        }
        if let Some(open) = self.notification.take() {
            open.close().map_err(explain)?;
            // `if let` runs only for the `Failed` case: withdrawing alone would tell nobody why the job ended.
            if let ProgressEnd::Failed(message) = end {
                return self.tell_failure(message);
            }
            return Ok(());
        }
        tracing::debug!("progress close dropped: no indicator is open");
        return Ok(());
    }

    /// Post why the job failed as a notification of its own,
    /// titled with the job;
    /// it is never replaced or withdrawn,
    /// as on macOS and Windows.
    /// A job view needs none,
    /// because Plasma shows the message it ends with.
    fn tell_failure(
        &mut self,
        message: &str,
    ) -> Result<(), NotificationError> {
        let connection = self.connection().map_err(explain)?;
        // `move` gives the closure the connection to keep; the poster asks it for one when it first posts.
        let mut poster = Poster::on_bus(
            self.look.identity.clone(),
            Box::new(move || return Ok(connection.clone())),
        );
        // The same connection, so what was learnt of its server still holds.
        poster.server = self.server;
        poster.post(
            &Notice {
                title: self.look.title.clone(),
                body: message.to_string(),
                urgency: Urgency::Normal,
                channel: None,
                sound: Sound::Allowed,
                lifetime: Lifetime::GoesByItself,
                buttons: Vec::new(),
                after_press: AfterPress::Goes,
            },
            None,
        )?;
        self.server = poster.server;
        return Ok(());
    }

    /// Forget the indicator without a call,
    /// after the bus failed.
    pub fn forget(&mut self) {
        self.job = None;
        self.notification = None;
    }

    /// What the person did,
    /// if the signal is about the indicator that is up;
    /// another app's job or notification is not ours.
    pub fn read(
        &mut self,
        signal: &ProgressSignal,
    ) -> Option<ProgressAction> {
        // `signal.0` is the bus signal inside.
        let bus = &signal.0;
        match bus {
            // `A { .. } | B { .. }` matches either kind and takes the same fields out.
            BusSignal::JobSuspend {
                sender,
                path,
            }
            | BusSignal::JobResume {
                sender,
                path,
            } => {
                let ours = match self.job.as_ref() {
                    Some(job) => job.owns(sender, path),
                    None => false,
                };
                if !ours {
                    tracing::debug!(sender = %sender, path = %path, "job signal ignored: not our job");
                    return None;
                }
                // `matches!` asks which kind the signal is.
                if matches!(bus, BusSignal::JobSuspend { .. }) {
                    return Some(ProgressAction::PauseAsked);
                }
                return Some(ProgressAction::ResumeAsked);
            }
            BusSignal::ActionInvoked {
                sender,
                id,
                key,
            } => {
                // `*id` reads the number behind the reference.
                let ours = match self.notification.as_ref() {
                    Some(open) => open.owns(sender, *id),
                    None => false,
                };
                if !ours {
                    tracing::debug!(id, "action ignored: not our notification");
                    return None;
                }
                return match key.as_str() {
                    // The notification itself was clicked, which presses no button.
                    ACTION_OF_THE_BODY => {
                        body_clicks::clicked();
                        None
                    }
                    ACTION_PAUSE => Some(ProgressAction::PauseAsked),
                    ACTION_RESUME => Some(ProgressAction::ResumeAsked),
                    other => {
                        tracing::debug!(action = other, "notification action ignored: unknown key");
                        None
                    }
                };
            }
            BusSignal::NotificationClosed {
                sender,
                id,
                reason,
            } => {
                let ours = match self.notification.as_ref() {
                    Some(open) => open.owns(sender, *id),
                    None => false,
                };
                if !ours || (*reason != CLOSED_BY_USER && *reason != CLOSED_BY_EXPIRY) {
                    tracing::debug!(
                        id,
                        reason,
                        "close signal ignored: not ours or not a user action"
                    );
                    return None;
                }
                // An update that was under way at the dismissal may have shown the notification again, under the same
                // id or a new one, so it is taken away. `.take()` moves it out and leaves `None`; `&& let Err(..)`
                // runs only when the server refuses, as it does for a notification that is gone already.
                if let Some(open) = self.notification.take()
                    && let Err(error) = open.close()
                {
                    tracing::debug!(error = %error, "nothing was left of the dismissed notification");
                }
                return Some(ProgressAction::Dismissed);
            }
        }
    }
}

/// Tests of the messages,
/// the calls and the indicator.
#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
