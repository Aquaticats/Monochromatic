//! The notifier thread of the notifications for states and events.
//!
//! It keeps which lasting states hold and the id of each one's notification,
//! posts,
//! takes back,
//! and listens for the Unlock button.

/// What:
///     `BTreeMap` is the standard library's map kept in key order;
///     its sibling `HashMap` has no order.
/// Why:
///     Taking all notifications back at the end goes in a fixed order,
///     so a test can name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map`.
/// ```
use std::collections::BTreeMap;
/// What:
///     `Arc` is a pointer to one value that several owners share,
///     also across threads.
/// Why:
///     Each listener thread calls the same Unlock callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: functions are shared by reference.
/// ```
use std::sync::Arc;
/// What:
///     `Receiver` is the reading end of the standard library's queue.
/// Why:
///     The thread waits on it for the next report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// port.on('message', handle);
/// ```
use std::sync::mpsc::Receiver;

/// What:
///     `OnPress` is the function a button press calls.
/// Why:
///     The Unlock button calls the app back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OnPress } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::OnPress;
/// The expiries of the specification,
/// named for this notifier's tests.
#[cfg(all(test, target_os = "linux"))]
pub(super) use monochromatic_desktop_notification::linux::{
    EXPIRY_NEVER,
    EXPIRY_SERVER_DEFAULT,
};
/// What:
///     The words for how a notification is shown.
/// Why:
///     A state lasts and an event goes by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress, Button, Lifetime, Notice, Sound, Urgency } from 'monochromatic-desktop-notification';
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
///     `on_press`,
///     which makes such a function of a closure.
/// Why:
///     A local of the same name holds the result here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { onPress as pressOf } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::on_press as press_of;
/// What:
///     `Poster` is one line to the notification server;
///     `Shown` is a notification that is up.
/// Why:
///     It connects on first use,
///     forgets a failed connection and warns once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Poster, type Shown } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::{
    Poster,
    Shown,
};

/// What:
///     The types of the handle's side.
/// Why:
///     The thread is told in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ... } from './state_and_event_notification';
/// ```
use super::{
    LastingState,
    NotificationWords,
    StateAndEventNotificationConfig,
};

/// The action key of the Unlock button.
pub(super) const ACTION_UNLOCK: &str = "unlock";

/// The label of the Unlock button.
const ACTION_LABEL_UNLOCK: &str = "Unlock";

/// The urgency byte of every one of these notifications,
/// named for this notifier's tests.
#[cfg(all(test, target_os = "linux"))]
pub(super) const URGENCY_NORMAL: u8 = 1;

/// One message to the notifier thread.
pub(crate) enum Input {
    /// A lasting state holds.
    Began(
        /// The state.
        LastingState,
        /// What its notification says.
        NotificationWords,
    ),
    /// A lasting state does not hold.
    Ended(
        /// The state.
        LastingState,
    ),
    /// Something happened once.
    Happened(
        /// What its notification says.
        NotificationWords,
    ),
    /// Take everything lasting back and end.
    Stop,
}

/// What:
///     `Worker` is the thread's state.
///     `Option<Shown>` is "a notification or nothing":
///     nothing when the post failed.
/// Why:
///     A state is in the map while it holds,
///     so it is posted once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Worker = { line: Poster; unlock: () => void; holding: Map<LastingState, Shown | undefined> };
/// ```
pub(super) struct Worker {
    /// The line to the notification server.
    line: Poster,
    /// Called when the person presses Unlock.
    unlock: Arc<dyn Fn() + Send + Sync + 'static>,
    /// The states that hold,
    /// each with its notification.
    holding: BTreeMap<LastingState, Option<Shown>>,
}

/// Methods of `Worker`.
impl Worker {
    /// Build the thread's state with nothing shown.
    pub(super) fn new(config: StateAndEventNotificationConfig) -> Worker {
        // Linux hands the connection through, so a test can aim it at a private bus; elsewhere the poster finds its own way.
        #[cfg(target_os = "linux")]
        let line = Poster::on_bus(config.identity, config.connect);
        #[cfg(not(target_os = "linux"))]
        let line = Poster::session(config.identity);
        return Worker {
            line,
            unlock: config.unlock,
            // `BTreeMap::new()` is an empty map.
            holding: BTreeMap::new(),
        };
    }

    /// What:
    ///     `run` handles one message after another until told to stop,
    ///     then takes back what still shows.
    ///     `mut self` means the thread owns the state and may change it.
    /// Why:
    ///     A notification about a state must not outlive the player.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for await (const input of receiver) { ... } withdrawAll();
    /// ```
    pub(super) fn run(
        mut self,
        // `&` lends the receiving end.
        receiver: &Receiver<Input>,
    ) {
        loop {
            // `match` picks the branch by the kind of message; `Err` means every handle is gone.
            match receiver.recv() {
                Ok(Input::Began(state, words)) => self.began(state, &words),
                Ok(Input::Ended(state)) => self.ended(state),
                Ok(Input::Happened(words)) => {
                    // `let _` discards the record: an event is never taken back.
                    let _ = self.post(&words, false);
                }
                Ok(Input::Stop) | Err(_) => break,
            }
        }
        // What:     `std::mem::take` moves the map out and leaves an empty one.
        // Why:      Each entry is closed once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shown = this.holding; this.holding = new Map();
        // ```
        let shown = std::mem::take(&mut self.holding);
        // `.into_values().flatten()` walks the values and skips the states that have no notification.
        for up in shown.into_values().flatten() {
            self.close(&up);
        }
    }

    /// Post the notification of a state that did not hold before.
    fn began(
        &mut self,
        state: LastingState,
        words: &NotificationWords,
    ) {
        // `&state` lends the key for the lookup.
        if self.holding.contains_key(&state) {
            return;
        }
        let up = self.post(words, true);
        self.holding.insert(state, up);
    }

    /// Take back the notification of a state that is over.
    fn ended(
        &mut self,
        state: LastingState,
    ) {
        // What:     `if let Some(Some(up))` runs when the state held and its post had worked.
        // Why:      There is nothing to close otherwise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const up = this.holding.get(state); this.holding.delete(state); if (up !== undefined) close(up);
        // ```
        if let Some(Some(up)) = self.holding.remove(&state) {
            self.close(&up);
        }
    }

    /// What:
    ///     `post` posts `words` and returns the notification,
    ///     or `None` after a failure.
    /// Why:
    ///     A failed post is logged once and not tried again:
    ///     the message goes out once.
    ///     A state is posted in the most lasting form the server has,
    ///     with normal urgency,
    ///     so nothing about the player breaks through Do Not Disturb.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// post(words, lasting): Shown | undefined
    /// ```
    fn post(
        &mut self,
        words: &NotificationWords,
        lasting: bool,
    ) -> Option<Shown> {
        // `Vec::new()` is an empty list of buttons.
        let mut buttons: Vec<Button> = Vec::new();
        // `None`: nothing is called when there is no button.
        let mut on_press: Option<OnPress> = None;
        if words.unlock {
            // `.to_string()` copies a text of the program into an owned one.
            buttons.push(Button {
                key: ACTION_UNLOCK.to_string(),
                label: ACTION_LABEL_UNLOCK.to_string(),
            });
            // `Arc::clone` shares the callback with the listener thread.
            let unlock = Arc::clone(&self.unlock);
            // `|_key|` is a closure that ignores the key: there is one button.
            on_press = Some(press_of(move |_key: &str| {
                tracing::info!("Unlock was pressed on the notification");
                unlock();
            }));
        }
        let notice = Notice {
            title: words.title.clone(),
            body: words.body.clone(),
            urgency: Urgency::Normal,
            channel: None,
            sound: Sound::Allowed,
            // `if` is an expression here, as `?:` is in TypeScript.
            lifetime: if lasting {
                Lifetime::UntilWithdrawn
            } else {
                Lifetime::GoesByItself
            },
            buttons,
            after_press: if lasting {
                AfterPress::Stays
            } else {
                AfterPress::Goes
            },
        };
        // `match` takes the `Result` of the post apart; `&` lends the notification.
        // Windows shows nothing for a player it does not know.
        crate::windows_notification_registration::register_before_a_notification();
        match self.line.post(&notice, on_press) {
            Ok(up) => {
                tracing::info!(
                    id = up.id(),
                    lasting,
                    "notification about a state of the player posted"
                );
                // `Some` is the present case.
                return Some(up);
            }
            Err(error) => {
                self.line.failed(
                    "notification about a state of the player could not be posted",
                    &error,
                );
                // Every message that reached no one is named here; `%` writes the text as it reads.
                tracing::info!(title = %words.title, "message not shown: no notification server took it");
                return None;
            }
        }
    }

    /// Ask the server to close the notification `up`;
    /// a person may have closed it already.
    fn close(
        &mut self,
        up: &Shown,
    ) {
        if let Err(error) = self.line.withdraw(up) {
            tracing::debug!(id = up.id(), %error, "notification could not be closed");
        }
    }
}
