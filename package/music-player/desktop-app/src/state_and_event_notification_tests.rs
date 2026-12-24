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
const PATIENCE: Duration = Duration::from_secs(5);

fn identity() -> Identity {
    return Identity {
        desktop_entry: "monochromatic.music-player".to_string(),
        app_name: "Music Player".to_string(),
        app_icon: "multimedia-player".to_string(),
    };
}

/// The messages that came back to be shown in the window.
type Shown = Arc<std::sync::Mutex<Vec<String>>>;

/// What the config is given to keep the messages for the window in `shown`.
fn keeping(shown: &Shown) -> InApp {
    let kept = Arc::clone(shown);
    return Arc::new(move |said: NotificationWords| {
        kept.lock().expect("not poisoned").push(said.in_app);
    });
}

fn shown_in(shown: &Shown) -> Vec<String> {
    return shown.lock().expect("not poisoned").clone();
}

/// A notifier on `bus` that counts the Unlock presses.
fn notifier_on(
    bus: &PrivateBus,
    pressed: &Arc<AtomicUsize>,
    shown: &Shown,
) -> StateAndEventNotifier {
    let address = bus.address.clone();
    let counted = Arc::clone(pressed);
    return StateAndEventNotifier::spawn(StateAndEventNotificationConfig {
        identity: identity(),
        in_app: keeping(shown),
        connect: Box::new(move || {
            return crate::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                Duration::from_secs(1),
            );
        }),
        unlock: Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        }),
    });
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
    shown: Shown,
    // Declared last: the daemon ends after the notifier's thread was told to.
    _bus: PrivateBus,
}

impl Rig {
    fn new(
        label: &str,
        capabilities: &[&str],
    ) -> Rig {
        let bus = PrivateBus::start(label);
        let (service, calls, closed) = bus.serve_recording_closes(
            Behavior {
                delay: Duration::ZERO,
                refuse_first: 0,
            },
            capabilities,
        );
        let pressed = Arc::new(AtomicUsize::new(0));
        let shown = Shown::default();
        let notifier = notifier_on(&bus, &pressed, &shown);
        return Rig {
            shown,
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
        in_app: format!("{title} in the window"),
        unlock,
    };
}

fn wait_until(holds: impl Fn() -> bool) {
    let started = Instant::now();
    while !holds() {
        assert!(started.elapsed() < PATIENCE, "the awaited state did not come");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_state_is_posted_once_when_it_begins_and_taken_back_when_it_ends() {
    let rig = Rig::new("state_once", &["actions", "persistence"]);
    rig.notifier.began(LastingState::NoSoundOutput, words("No sound output", false));
    rig.notifier.began(LastingState::NoSoundOutput, words("No sound output", false));
    rig.notifier.ended(LastingState::NoSoundOutput);
    rig.notifier.ended(LastingState::NoSoundOutput);
    let (calls, closed) = rig.finish();
    assert_eq!(calls.len(), 1, "posted once: {calls:?}");
    assert_eq!(calls[0].summary, "No sound output");
    assert_eq!(calls[0].body, "No sound output body");
    assert_eq!(calls[0].expire_timeout, EXPIRY_NEVER);
    assert_eq!(calls[0].urgency, Some(URGENCY_NORMAL));
    assert!(calls[0].hint_names.iter().any(|name| return name == "resident"));
    assert_eq!(calls[0].desktop_entry.as_deref(), Some("monochromatic.music-player"));
    assert!(calls[0].actions.is_empty());
    assert_eq!(closed, vec![1], "closed once, when the state ended");
}

#[test]
fn a_server_without_persistence_or_actions_gets_a_normal_one_without_a_button() {
    let rig = Rig::new("state_plain", &["body"]);
    rig.notifier.began(LastingState::KeyringWaiting, words("Waiting", true));
    let (calls, closed) = rig.finish();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].urgency, Some(URGENCY_NORMAL));
    assert!(calls[0].actions.is_empty());
    assert!(!calls[0].hint_names.iter().any(|name| return name == "resident"));
    assert_eq!(closed, vec![1], "quitting takes it back");
    assert!(shown_in(&rig.shown).is_empty(), "handed over, so the window says nothing");
}

#[test]
fn a_dismissed_state_stays_away_until_it_ended_and_began_anew() {
    let rig = Rig::new("state_dismissed", &["actions", "persistence"]);
    rig.notifier.began(LastingState::MeasuringAgain, words("Measuring again", false));
    wait_until(|| return rig.calls.lock().expect("not poisoned").len() == 1);
    rig.emit("NotificationClosed", &(1_u32, 2_u32));
    rig.notifier.began(LastingState::MeasuringAgain, words("Measuring again", false));
    rig.notifier.ended(LastingState::MeasuringAgain);
    rig.notifier.began(LastingState::MeasuringAgain, words("Measuring again", false));
    let (calls, _closed) = rig.finish();
    assert_eq!(calls.len(), 2, "one post per beginning: {calls:?}");
}

#[test]
fn an_event_is_posted_each_time_it_happens_and_never_taken_back() {
    let rig = Rig::new("event", &["actions", "persistence"]);
    rig.notifier.happened(words("Track removed", false));
    let (calls, closed) = rig.finish();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].expire_timeout, EXPIRY_SERVER_DEFAULT);
    assert_eq!(calls[0].urgency, Some(URGENCY_NORMAL));
    assert!(!calls[0].hint_names.iter().any(|name| return name == "resident"));
    assert!(closed.is_empty(), "the person clears it: {closed:?}");
}

#[test]
fn the_unlock_button_unlocks_and_foreign_signals_do_not() {
    let rig = Rig::new("unlock", &["actions", "persistence"]);
    rig.notifier.began(LastingState::KeyringWaiting, words("Waiting", true));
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
fn without_a_notification_server_each_message_comes_up_in_the_window_once() {
    let bus = PrivateBus::start("state_no_server");
    let pressed = Arc::new(AtomicUsize::new(0));
    let shown = Shown::default();
    let notifier = notifier_on(&bus, &pressed, &shown);
    notifier.began(LastingState::NoSoundOutput, words("No sound output", false));
    notifier.began(LastingState::NoSoundOutput, words("No sound output", false));
    notifier.happened(words("Track removed", false));
    wait_until(|| return shown_in(&shown).len() >= 2);
    notifier.ended(LastingState::NoSoundOutput);
    notifier.shutdown();
    assert_eq!(
        shown_in(&shown),
        vec!["No sound output in the window", "Track removed in the window"]
    );
}

#[test]
fn a_refused_post_comes_up_in_the_window_once() {
    let bus = PrivateBus::start("state_refused");
    let (_service, calls) = bus.serve_notifications_with_capabilities(
        Behavior {
            delay: Duration::ZERO,
            refuse_first: 1,
        },
        &["actions"],
    );
    let pressed = Arc::new(AtomicUsize::new(0));
    let shown = Shown::default();
    let notifier = notifier_on(&bus, &pressed, &shown);
    notifier.began(LastingState::KeyringWaiting, words("Waiting", true));
    notifier.began(LastingState::KeyringWaiting, words("Waiting", true));
    wait_until(|| return !shown_in(&shown).is_empty());
    notifier.shutdown();
    assert_eq!(shown_in(&shown), vec!["Waiting in the window"]);
    assert!(calls.lock().expect("not poisoned").is_empty());
}

#[test]
fn a_silent_server_holds_no_caller_and_the_message_comes_up_in_the_window() {
    let bus = PrivateBus::start("state_silent");
    // It owns the name and never reads a call.
    let _silent = crate::dbus_step_bound::connect(
        zbus::connection::Builder::address(bus.address.as_str())
            .name("org.freedesktop.Notifications"),
        crate::dbus_step_bound::DBUS_STEP_BOUND,
    )
    .expect("the silent service starts");
    let pressed = Arc::new(AtomicUsize::new(0));
    let shown = Shown::default();
    let notifier = notifier_on(&bus, &pressed, &shown);
    let started = Instant::now();
    notifier.began(LastingState::NoSoundOutput, words("No sound output", false));
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "the caller does not wait for the server"
    );
    wait_until(|| return !shown_in(&shown).is_empty());
    assert_eq!(shown_in(&shown), vec!["No sound output in the window"]);
    // A second state is on its way to the silent server when the player quits.
    notifier.began(LastingState::MeasuringAgain, words("Measuring again", false));
    let quitting = Instant::now();
    notifier.shutdown();
    assert!(
        quitting.elapsed()
            < crate::joining_no_longer_than::NOTIFIER_END_WAIT + Duration::from_millis(500),
        "the quit ends within its bound"
    );
}

#[test]
fn without_an_implementation_each_message_comes_up_in_the_window_once() {
    let shown = Shown::default();
    let notifier = without_system::StateAndEventNotifier::spawn(StateAndEventNotificationConfig {
        identity: identity(),
        in_app: keeping(&shown),
        connect: Box::new(|| return Err(zbus::Error::Failure("never asked".to_string()))),
        unlock: Arc::new(|| {}),
    });
    notifier.began(LastingState::NoSoundOutput, words("A", false));
    notifier.began(LastingState::NoSoundOutput, words("A", false));
    notifier.began(LastingState::KeyringWaiting, words("B", true));
    notifier.ended(LastingState::NoSoundOutput);
    notifier.began(LastingState::NoSoundOutput, words("A", false));
    notifier.happened(words("C", false));
    notifier.shutdown();
    assert_eq!(
        shown_in(&shown),
        vec![
            "A in the window",
            "B in the window",
            "A in the window",
            "C in the window"
        ]
    );
}
