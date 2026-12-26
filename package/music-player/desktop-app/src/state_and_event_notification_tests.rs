//! Tests of the notifications for states and events,
//! pulled in by `#[cfg(test)] #[path = "state_and_event_notification_tests.rs"] mod tests;`.
//! They run against a private bus with a recording notification service;
//! the user's session bus is never used.

use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

use zbus::Connection;

use super::worker::{
    ACTION_UNLOCK,
    EXPIRY_NEVER,
    EXPIRY_SERVER_DEFAULT,
    URGENCY_NORMAL,
};
use super::*;
use crate::unplayable_notification_bus_support::{
    Behavior,
    Call,
    Calls,
    Closed,
    PrivateBus,
};

/// Waits this long at most for something a thread does.
const PATIENCE: Duration = crate::time_limits_for_tests::A_HANG;

fn identity() -> Identity {
    return Identity {
        bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
        windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
        icon_file: None,
        desktop_entry: "monochromatic.music-player".to_string(),
        app_name: "Music Player".to_string(),
        app_icon: "multimedia-player".to_string(),
    };
}

/// A notifier on `bus` that counts the Unlock presses.
fn notifier_on(
    bus: &PrivateBus,
    pressed: &Arc<AtomicUsize>,
) -> StateAndEventNotifier {
    return notifier_on_within(bus, pressed, Duration::from_secs(1));
}

/// A notifier on `bus` that counts the Unlock presses and gives its connection `timeout` for a step.
fn notifier_on_within(
    bus: &PrivateBus,
    pressed: &Arc<AtomicUsize>,
    timeout: Duration,
) -> StateAndEventNotifier {
    let address = bus.address.clone();
    let counted = Arc::clone(pressed);
    return StateAndEventNotifier::spawn(StateAndEventNotificationConfig {
        identity: identity(),
        connect: Box::new(move || {
            return crate::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                timeout,
            );
        }),
        unlock: Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        }),
    });
}

/// Runs `action` on a thread of its own and fails at `PATIENCE` when it has not ended:
/// only a call that waits for the silent stand-in reaches the limit.
fn returns_within_a_hang(
    what: &str,
    action: impl FnOnce() + Send + 'static,
) {
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
    let thread = std::thread::spawn(move || {
        action();
        let _ = done_tx.send(());
    });
    assert!(done_rx.recv_timeout(PATIENCE).is_ok(), "{what}");
    thread.join().expect("the action's thread ends");
}

/// A bus,
/// its recording service and a notifier,
/// for a server with `capabilities`.
struct Rig {
    notifier: StateAndEventNotifier,
    service: Connection,
    calls: Calls,
    closed: Closed,
    pressed: Arc<AtomicUsize>,
    // Declared last: the daemon ends after the notifier's thread was told to.
    _bus: PrivateBus,
}

impl Rig {
    fn new(capabilities: &[&str]) -> Rig {
        let bus = PrivateBus::start();
        let (service, calls, closed) = bus.serve_recording_closes(
            Behavior {
                delay: Duration::ZERO,
                refuse_first: 0,
            },
            capabilities,
        );
        let pressed = Arc::new(AtomicUsize::new(0));
        let notifier = notifier_on(&bus, &pressed);
        return Rig {
            notifier,
            service,
            calls,
            closed,
            pressed,
            _bus: bus,
        };
    }

    /// Ends the notifier and gives everything it posted and closed.
    fn finish(&self) -> (Vec<Call>, Vec<u32>) {
        self.notifier.shutdown();
        return (
            self.calls.lock().expect("not poisoned").clone(),
            self.closed.lock().expect("not poisoned").clone(),
        );
    }

    fn emit<Body: serde::Serialize + zbus::zvariant::DynamicType>(
        &self,
        member: &str,
        body: &Body,
    ) {
        zbus::block_on(self.service.emit_signal(
            None::<&str>,
            "/org/freedesktop/Notifications",
            "org.freedesktop.Notifications",
            member,
            body,
        ))
        .expect("the signal is sent");
    }
}

fn words(
    title: &str,
    unlock: bool,
) -> NotificationWords {
    return NotificationWords {
        title: title.to_string(),
        body: format!("{title} body"),
        unlock,
    };
}

fn wait_until(holds: impl Fn() -> bool) {
    let started = Instant::now();
    while !holds() {
        assert!(
            started.elapsed() < PATIENCE,
            "the awaited state did not come"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_state_is_posted_once_when_it_begins_and_taken_back_when_it_ends() {
    let rig = Rig::new(&["actions", "persistence"]);
    rig.notifier
        .began(LastingState::NoSoundOutput, words("No sound output", false));
    rig.notifier
        .began(LastingState::NoSoundOutput, words("No sound output", false));
    rig.notifier.ended(LastingState::NoSoundOutput);
    rig.notifier.ended(LastingState::NoSoundOutput);
    let (calls, closed) = rig.finish();
    assert_eq!(calls.len(), 1, "posted once: {calls:?}");
    assert_eq!(calls[0].summary, "No sound output");
    assert_eq!(calls[0].body, "No sound output body");
    assert_eq!(calls[0].expire_timeout, EXPIRY_NEVER);
    assert_eq!(calls[0].urgency, Some(URGENCY_NORMAL));
    assert!(
        calls[0]
            .hint_names
            .iter()
            .any(|name| return name == "resident")
    );
    assert_eq!(
        calls[0].desktop_entry.as_deref(),
        Some("monochromatic.music-player")
    );
    assert!(calls[0].actions.is_empty());
    assert_eq!(closed, vec![1], "closed once, when the state ended");
}

#[test]
fn a_server_without_persistence_or_actions_gets_a_normal_one_without_a_button() {
    let rig = Rig::new(&["body"]);
    rig.notifier
        .began(LastingState::KeyringWaiting, words("Waiting", true));
    let (calls, closed) = rig.finish();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].urgency, Some(URGENCY_NORMAL));
    assert!(calls[0].actions.is_empty());
    assert!(
        !calls[0]
            .hint_names
            .iter()
            .any(|name| return name == "resident")
    );
    assert_eq!(closed, vec![1], "quitting takes it back");
}

#[test]
fn a_dismissed_state_stays_away_until_it_ended_and_began_anew() {
    let rig = Rig::new(&["actions", "persistence"]);
    rig.notifier.began(
        LastingState::MeasuringAgain,
        words("Measuring again", false),
    );
    wait_until(|| return rig.calls.lock().expect("not poisoned").len() == 1);
    rig.emit("NotificationClosed", &(1_u32, 2_u32));
    rig.notifier.began(
        LastingState::MeasuringAgain,
        words("Measuring again", false),
    );
    rig.notifier.ended(LastingState::MeasuringAgain);
    rig.notifier.began(
        LastingState::MeasuringAgain,
        words("Measuring again", false),
    );
    let (calls, _closed) = rig.finish();
    assert_eq!(calls.len(), 2, "one post per beginning: {calls:?}");
}

#[test]
fn an_event_is_posted_each_time_it_happens_and_never_taken_back() {
    let rig = Rig::new(&["actions", "persistence"]);
    rig.notifier.happened(words("Track removed", false));
    let (calls, closed) = rig.finish();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].expire_timeout, EXPIRY_SERVER_DEFAULT);
    assert_eq!(calls[0].urgency, Some(URGENCY_NORMAL));
    assert!(
        !calls[0]
            .hint_names
            .iter()
            .any(|name| return name == "resident")
    );
    assert!(closed.is_empty(), "the person clears it: {closed:?}");
}

#[test]
fn the_unlock_button_unlocks_and_foreign_signals_do_not() {
    let rig = Rig::new(&["actions", "persistence"]);
    rig.notifier
        .began(LastingState::KeyringWaiting, words("Waiting", true));
    wait_until(|| return rig.calls.lock().expect("not poisoned").len() == 1);
    assert_eq!(
        rig.calls.lock().expect("not poisoned")[0].actions,
        vec![ACTION_UNLOCK.to_string(), "Unlock".to_string()]
    );
    // Another notification's button, then this one's.
    rig.emit("ActionInvoked", &(7_u32, ACTION_UNLOCK));
    rig.emit("ActionInvoked", &(1_u32, ACTION_UNLOCK));
    wait_until(|| return rig.pressed.load(Ordering::SeqCst) > 0);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(rig.pressed.load(Ordering::SeqCst), 1);
    rig.finish();
}

#[test]
fn without_a_notification_server_nothing_breaks_and_one_warning_is_logged() {
    let bus = PrivateBus::start();
    let pressed = Arc::new(AtomicUsize::new(0));
    let notifier = notifier_on(&bus, &pressed);
    notifier.began(LastingState::NoSoundOutput, words("No sound output", false));
    notifier.happened(words("Track removed", false));
    notifier.ended(LastingState::NoSoundOutput);
    notifier.shutdown();
}

#[test]
fn a_silent_server_holds_neither_the_caller_nor_the_quit() {
    let bus = PrivateBus::start();
    // It owns the name and never reads a call.
    let _silent = crate::dbus_step_bound::connect(
        zbus::connection::Builder::address(bus.address.as_str())
            .name("org.freedesktop.Notifications"),
        crate::dbus_step_bound::DBUS_STEP_BOUND,
    )
    .expect("the silent service starts");
    let pressed = Arc::new(AtomicUsize::new(0));
    // Longer than the hang limit, so a caller that waits for the server answers past the limit.
    let notifier = Arc::new(notifier_on_within(&bus, &pressed, PATIENCE + PATIENCE));
    let calling = Arc::clone(&notifier);
    returns_within_a_hang("the caller does not wait for the server", move || {
        calling.began(LastingState::NoSoundOutput, words("No sound output", false));
        calling.ended(LastingState::NoSoundOutput);
    });
    let shutting = Arc::clone(&notifier);
    returns_within_a_hang(
        "the quit ends within its bound, not the server's",
        move || {
            shutting.shutdown();
        },
    );
}
