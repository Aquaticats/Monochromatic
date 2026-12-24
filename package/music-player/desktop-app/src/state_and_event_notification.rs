//! The system notifications for what came about by itself (D148):
//! a lasting state,
//! told when it begins and taken back when it ends,
//! and a single event,
//! told once.
//!
//! `StateAndEventNotifier` is the handle the app keeps,
//! and it is the one owner of these messages:
//! callers say what holds and what happened,
//! and only this module decides what is posted and taken back.
//! The words come from the caller.
//!
//! - A lasting state is posted once,
//!   when it begins.
//!   Saying again that it holds posts nothing,
//!   so a notification the person dismissed stays away
//!   until the state has ended and begun anew.
//! - When a state ends,
//!   and when the player quits,
//!   its notification is taken back.
//! - A state that lasts is posted in the most lasting form the server has:
//!   never expiring,
//!   `resident` when it offers buttons,
//!   and with normal urgency,
//!   so it does not break through Do Not Disturb.
//! - All bus work happens on a thread of its own.
//!   With no notification server,
//!   or a silent one,
//!   one warning is logged and nothing is drawn in the window.
//!
//! Off Linux the handle exists and does nothing:
//! macOS and Windows have no notification code yet (D122).

/// What:
///     `Arc` is a pointer to one value that several owners share,
///     also across threads.
/// Why:
///     Every copy of the notifier reaches one thread,
///     and the button's callback reaches the listener threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
#[cfg(target_os = "linux")]
use std::sync::Arc;

/// What:
///     `Connection` of `zbus`,
///     the most used pure Rust D-Bus library,
///     is one open line to a bus.
/// Why:
///     The notifications are posted over the session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sessionBus } from 'dbus-next';
/// ```
#[cfg(target_os = "linux")]
use zbus::Connection;

/// What:
///     `Identity` names the app to the desktop.
/// Why:
///     Every notification of the player shows one name and icon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Identity } from './analysis_notification';
/// ```
use crate::analysis_notification::Identity;
/// What:
///     `NotifierThread` is the queue and thread that every such notifier shares.
/// Why:
///     A caller never waits for the notification server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotifierThread } from 'monochromatic-desktop-notification';
/// ```
#[cfg(target_os = "linux")]
use monochromatic_desktop_notification::notifier_thread::NotifierThread;

/// What:
///     `mod worker;` is the thread's side,
///     in a file of its own.
/// Why:
///     The bus calls and the record of what is shown stay apart from the handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as worker from './state_and_event_notification_worker';
/// ```
#[cfg(target_os = "linux")]
#[path = "state_and_event_notification_worker.rs"]
mod worker;

/// What:
///     `LastingState` is one of a closed set of states;
///     an `enum` is TS's union of names.
///     `#[derive(...)]` writes the copying,
///     comparing and ordering code for it.
/// Why:
///     The state is the key under which its notification is remembered and taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LastingState = 'noSoundOutput' | 'keyringWaiting' | 'measuringAgain' | 'folderNotThere';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LastingState {
    /// No sound output is available.
    NoSoundOutput,
    /// The keyring is locked or does not answer,
    /// and measurements wait for it.
    KeyringWaiting,
    /// Tracks are measured again because of the keyring.
    MeasuringAgain,
    /// The open folder or its drive went away while the player ran.
    FolderNotThere,
}

/// What:
///     `NotificationWords` is what one notification says.
///     `String` is an owned text;
///     its sibling `&str` is a borrowed view,
///     which could not travel to the notifier's thread.
/// Why:
///     The caller words the message;
///     the notifier decides whether it is posted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotificationWords = { title: string; body: string; unlock: boolean };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationWords {
    /// The bold line.
    pub title: String,
    /// The text under it,
    /// empty when the title says all.
    pub body: String,
    /// Whether the notification offers the Unlock button.
    pub unlock: bool,
}

/// What:
///     `StateAndEventNotificationConfig` is everything the notifier thread needs.
///     `Box<dyn Fn() ...>` is an owned function;
///     `Send` and `Sync` allow threads to call it.
/// Why:
///     A test aims the connection at a private bus and records the Unlock presses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Config = { identity: Identity; connect: () => Connection; unlock: () => void };
/// ```
pub struct StateAndEventNotificationConfig {
    /// The app's identity for the desktop.
    pub identity: Identity,
    /// Opens a session bus connection on the notifier thread.
    #[cfg(target_os = "linux")]
    pub connect: Box<dyn Fn() -> zbus::Result<Connection> + Send + 'static>,
    /// Called from a listener thread when the person presses Unlock.
    #[cfg(target_os = "linux")]
    pub unlock: Arc<dyn Fn() + Send + Sync + 'static>,
}

/// Methods of `StateAndEventNotificationConfig`.
impl StateAndEventNotificationConfig {
    /// What:
    ///     `session` builds the config for the user's session bus.
    ///     `impl Fn()` is "any function without arguments".
    /// Why:
    ///     This is what the app passes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const session = (identity: Identity, unlock: () => void): Config => ({ identity, connect, unlock });
    /// ```
    pub fn session(
        identity: Identity,
        unlock: impl Fn() + Send + Sync + 'static,
    ) -> StateAndEventNotificationConfig {
        // Off Linux nothing presses the button, so the callback is dropped unused.
        #[cfg(not(target_os = "linux"))]
        drop(unlock);
        return StateAndEventNotificationConfig {
            identity,
            #[cfg(target_os = "linux")]
            connect: Box::new(monochromatic_desktop_notification::dbus_step_bound::connect_session),
            #[cfg(target_os = "linux")]
            unlock: Arc::new(unlock),
        };
    }
}

/// What:
///     `StateAndEventNotifier` is the handle;
///     `Clone` copies share the one thread.
/// Why:
///     The window feeds it,
///     and the shutdown path ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StateAndEventNotifier { began(state, words) {} ended(state) {} happened(words) {} shutdown() {} }
/// ```
#[cfg(target_os = "linux")]
#[derive(Clone)]
pub struct StateAndEventNotifier {
    /// The notifier thread and its queue.
    thread: Arc<NotifierThread<worker::Input>>,
}

/// Methods of `StateAndEventNotifier`.
#[cfg(target_os = "linux")]
impl StateAndEventNotifier {
    /// What:
    ///     `spawn` starts the notifier thread;
    ///     nothing touches the bus until there is something to say.
    /// Why:
    ///     Starting the player never waits for the bus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const notifier = StateAndEventNotifier.spawn(config);
    /// ```
    pub fn spawn(config: StateAndEventNotificationConfig) -> StateAndEventNotifier {
        let worker = worker::Worker::new(config);
        // `move` hands `worker` to the thread.
        let thread = NotifierThread::spawn("state-notification", move |receiver| {
            worker.run(receiver);
        });
        return StateAndEventNotifier {
            // `Arc::new` lets every copy share the thread.
            thread: Arc::new(thread),
        };
    }

    /// Say that `state` holds;
    /// `words` are posted if it did not hold before.
    pub fn began(
        &self,
        state: LastingState,
        words: NotificationWords,
    ) {
        self.thread.send(worker::Input::Began(state, words));
    }

    /// Say that `state` does not hold;
    /// its notification is taken back.
    pub fn ended(
        &self,
        state: LastingState,
    ) {
        self.thread.send(worker::Input::Ended(state));
    }

    /// Say that something happened once;
    /// it is posted and left for the person to clear.
    pub fn happened(
        &self,
        words: NotificationWords,
    ) {
        self.thread.send(worker::Input::Happened(words));
    }

    /// Take back every lasting notification and end the thread,
    /// waiting a stated time at most.
    pub fn shutdown(&self) {
        self.thread.shutdown(worker::Input::Stop);
    }
}

/// What:
///     The handle off Linux,
///     which does nothing.
/// Why:
///     macOS and Windows have no notification code yet (D122),
///     so these messages are not shown there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StateAndEventNotifier { began() {} ended() {} happened() {} shutdown() {} }
/// ```
#[cfg(not(target_os = "linux"))]
#[derive(Clone)]
pub struct StateAndEventNotifier;

/// Methods of the off-Linux `StateAndEventNotifier`.
#[cfg(not(target_os = "linux"))]
impl StateAndEventNotifier {
    /// Build the empty handle.
    pub fn spawn(_config: StateAndEventNotificationConfig) -> StateAndEventNotifier {
        return StateAndEventNotifier;
    }

    /// Log the message,
    /// which appears nowhere else.
    pub fn began(
        &self,
        _state: LastingState,
        words: NotificationWords,
    ) {
        self.happened(words);
    }

    /// Do nothing.
    pub fn ended(
        &self,
        _state: LastingState,
    ) {
    }

    /// Log the message,
    /// which appears nowhere else.
    pub fn happened(
        &self,
        words: NotificationWords,
    ) {
        // `%` writes the text as it reads.
        tracing::info!(title = %words.title, "message not shown: no notification code on this system");
    }

    /// Do nothing.
    pub fn shutdown(&self) {}
}

/// Tests of the notifier against a private bus;
/// Linux only.
#[cfg(all(test, target_os = "linux"))]
#[path = "state_and_event_notification_tests.rs"]
mod tests;
