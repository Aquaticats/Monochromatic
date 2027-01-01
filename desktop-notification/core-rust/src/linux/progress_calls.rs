//! The calls the indicator makes on its two bus objects.
//!
//! What:
//! `impl JobView` opens,
//! updates and terminates a Plasma job,
//! and says whether a signal belongs to it;
//! `impl FdoNotification` posts,
//! replaces and closes a freedesktop notification,
//! and says whether a signal belongs to it.
//! Why:
//! the message shapes stay in `src/analysis_notification_wire.rs`,
//! and the signal listener in `src/analysis_notification_wire_listener.rs`,
//! so this file holds the calls themselves and nothing else.

/// Imports the map type of the empty hints that `terminate` sends.
use std::collections::HashMap;

/// Imports the connection,
/// the returned object path,
/// the proxy and the variant a call is made of.
use zbus::{
    Connection,
    OwnedObjectPath,
    Proxy,
    Variant,
};

/// Imports the time-bounded step that stops a bus call from blocking its thread for ever.
use crate::linux::dbus_step_bound::step;
/// Imports the service names and the lookup of who owns one.
use crate::linux::freedesktop::{
    JOB_SERVER_INTERFACE,
    JOB_SERVER_PATH,
    JOB_VIEW_INTERFACE,
    KUISERVER,
    NOTIFICATIONS_INTERFACE,
    NOTIFICATIONS_NAME,
    NOTIFICATIONS_PATH,
    owner_of,
};
/// Imports the action a click on a notification is called,
/// and its words.
use crate::linux::poster::{
    ACTION_OF_THE_BODY,
    WORDS_FOR_THE_BODY,
};
/// Imports the two bus objects and the builders of what is sent to them.
use crate::linux::progress_messages::{
    CAPABILITY_SUSPENDABLE,
    FdoNotification,
    JobView,
    job_request_hints,
    job_update_properties,
    notification_actions,
    notification_hints,
    terminate_arguments,
};
/// Imports what is remembered of the server of one connection,
/// which also gives a body the form that server has to get.
use crate::linux::what_the_server_can_do::ServerAnswer;
/// What:
/// `job_server_reads_markup` asks the job server who it is and says yes for Plasma.
/// Why:
/// each job view remembers the answer for its texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { jobServerReadsMarkup } from './what_the_server_can_do';
/// ```
use crate::linux::what_the_server_can_do::job_server_reads_markup;
/// What:
/// `text_for_a_job_view` encodes a text for a server that reads markup and copies it for another.
/// Why:
/// the count and the reason of a failure go through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textForAJobView } from './what_the_server_can_do';
/// ```
use crate::linux::what_the_server_can_do::text_for_a_job_view;
/// Imports the question whether an app listens for that click.
use crate::what_every_system_shares::body_clicks;
/// Imports the app's words,
/// the view that is shown and the way a job ends.
use crate::what_every_system_shares::progress_view::{
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// Methods of `JobView`.
impl JobView {
    /// What:
    /// `open` asks Plasma for a job view and sends its first properties.
    /// Why:
    /// the title,
    /// count,
    /// percent and `suspended: false` appear together,
    /// so Plasma shows a complete job at once.
    pub fn open(
        connection: &Connection,
        look: &ProgressLook,
        view: &ProgressView,
    ) -> zbus::Result<JobView> {
        let owner = owner_of(connection, KUISERVER)?;
        // What:     `&owner` lends the server's unique name to the question.
        // Why:      Asked before the view is requested, so nothing waits between the grant and the first texts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const readsMarkup = await jobServerReadsMarkup(connection, owner);
        // ```
        let reads_markup = job_server_reads_markup(connection, &owner);
        let server = step(Proxy::new(
            connection,
            KUISERVER,
            JOB_SERVER_PATH,
            JOB_SERVER_INTERFACE,
        ))?;
        let capabilities = if look.pause.is_some() {
            CAPABILITY_SUSPENDABLE
        } else {
            0
        };
        let hints = job_request_hints(&look.identity);
        // What:     The empty text is the desktop entry of the job: it names none.
        // Why:      Plasma sends the progress of a job that names one to that app's taskbar button too, in turn with
        //           what the app shows there itself, so the bar there jumped between a song's position and the job.
        //           The hints name the app for the job's own header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reply = await server.call("requestView", ["", capabilities, hints]);
        // ```
        let reply: OwnedObjectPath = step(server.call("requestView", &("", capabilities, hints)))?;
        let path = reply.to_string();
        tracing::info!(path = %path, owner = %owner, capabilities, "job view granted by Plasma");
        let proxy = step(Proxy::new(
            connection,
            KUISERVER,
            path.clone(),
            JOB_VIEW_INTERFACE,
        ))?;
        let job = JobView {
            proxy,
            path,
            owner,
            reads_markup,
        };
        job.update(view, Some(look.title.as_str()))?;
        return Ok(job);
    }

    /// What:
    /// `update` sends the properties of `view`;
    /// `NoReply`,
    /// so it never waits for Plasma.
    /// The count goes in the form the server has to get;
    /// the title goes as given,
    /// because Plasma shows it as plain text.
    /// Why:
    /// updates are fire-and-forget in the protocol,
    /// and waiting would stall the thread for no information.
    pub fn update(
        &self,
        view: &ProgressView,
        title: Option<&str>,
    ) -> zbus::Result<()> {
        // What:     `ProgressView { .. }` builds a second view that differs from `view` in its text only.
        //           `&view.text` lends the text to the function, which gives back an owned one.
        // Why:      The properties are made from a whole view, and the caller's stays as it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shown = { ...view, text: textForAJobView(this.readsMarkup, view.text) };
        // ```
        let shown = ProgressView {
            percent: view.percent,
            text: text_for_a_job_view(self.reads_markup, &view.text),
            paused: view.paused,
        };
        return step(
            self.proxy
                .call_noreply("update", &(job_update_properties(&shown, title),)),
        );
    }

    /// What:
    /// `terminate` ends the job.
    /// Why:
    /// it removes the view;
    /// a failure shows its message.
    pub fn terminate(
        &self,
        end: &ProgressEnd,
    ) -> zbus::Result<()> {
        let (code, message) = terminate_arguments(end);
        // What:     `&message` lends the reason to the function, which gives back an owned text.
        // Why:      Plasma reads why a job failed as markup, as it does the count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reason = textForAJobView(this.readsMarkup, message);
        // ```
        let reason = text_for_a_job_view(self.reads_markup, &message);
        let hints: HashMap<&str, Variant<'_>> = HashMap::new();
        tracing::info!(path = %self.path, code, "job view terminates");
        return step(self.proxy.call_noreply("terminate", &(code, reason, hints)));
    }

    /// What:
    /// `owns` is true when a signal came from this job's server about this job's path.
    /// Why:
    /// another app's job signals,
    /// or a different path,
    /// must not pause the job.
    pub fn owns(
        &self,
        sender: &str,
        path: &str,
    ) -> bool {
        return self.owner == sender && self.path == path;
    }
}

/// Methods of `FdoNotification`.
impl FdoNotification {
    /// What:
    /// `notify` posts or replaces the notification and keeps the id the service returns.
    /// The view's text is the body,
    /// in the form `server` says it has to be.
    /// Why:
    /// the first call passes id 0 and gets a new id;
    /// every later call passes it back and the service replaces the notification in place.
    fn notify(
        proxy: &Proxy<'static>,
        server: &mut ServerAnswer,
        replaces_id: u32,
        look: &ProgressLook,
        view: &ProgressView,
    ) -> zbus::Result<u32> {
        let mut actions = notification_actions(look.pause.as_ref(), view);
        // A click on the notification itself, when the app listens for one.
        if body_clicks::somebody_hears() {
            actions.extend([ACTION_OF_THE_BODY, WORDS_FOR_THE_BODY]);
        }
        let hints = notification_hints(&look.identity, view);
        // The text is plain; a server that reads markup has to get it encoded.
        let body = server.body_to_send(proxy, &view.text);
        return step(proxy.call(
            "Notify",
            &(
                look.identity.app_name.as_str(),
                replaces_id,
                look.identity.app_icon.as_str(),
                look.title.as_str(),
                body.as_str(),
                actions,
                hints,
                0_i32,
            ),
        ));
    }

    /// What:
    /// `open` posts the first notification.
    /// Why:
    /// it records the id and the owner for the later replacements and the signal checks.
    pub(crate) fn open(
        connection: &Connection,
        look: &ProgressLook,
        view: &ProgressView,
        server: &mut ServerAnswer,
    ) -> zbus::Result<FdoNotification> {
        let proxy = step(Proxy::new(
            connection,
            NOTIFICATIONS_NAME,
            NOTIFICATIONS_PATH,
            NOTIFICATIONS_INTERFACE,
        ))?;
        let id = FdoNotification::notify(&proxy, server, 0, look, view)?;
        let owner = owner_of(connection, NOTIFICATIONS_NAME)?;
        tracing::info!(id, owner = %owner, "progress notification posted");
        return Ok(FdoNotification {
            proxy,
            id,
            // `None`: nothing was replaced yet.
            former: None,
            owner,
        });
    }

    /// What:
    /// `update` replaces the notification with `view`.
    /// Why:
    /// the returned id is kept in case a server answers with a different one.
    pub(crate) fn update(
        &mut self,
        look: &ProgressLook,
        view: &ProgressView,
        server: &mut ServerAnswer,
    ) -> zbus::Result<()> {
        let answered = FdoNotification::notify(&self.proxy, server, self.id, look, view)?;
        if answered != self.id {
            // `Some(..)`: here is one. The person may have dismissed it while this call was under way.
            self.former = Some(self.id);
            self.id = answered;
        }
        return Ok(());
    }

    /// What:
    /// `close` removes the notification.
    /// Why:
    /// the indicator goes when the job ends.
    pub fn close(&self) -> zbus::Result<()> {
        tracing::info!(id = self.id, "progress notification closes");
        return step(self.proxy.call("CloseNotification", &(self.id,)));
    }

    /// What:
    /// `owns` is true when a signal came from this service about this notification.
    /// Why:
    /// another app's notification ids must not be taken for ours.
    pub fn owns(
        &self,
        sender: &str,
        id: u32,
    ) -> bool {
        // `Some(id)` is compared with the kept one, which may be none.
        return self.owner == sender && (self.id == id || self.former == Some(id));
    }
}
