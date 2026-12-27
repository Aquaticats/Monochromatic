//! Tests of `poster.rs` against a private bus and a recording notification service.

use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

use super::*;
use crate::linux::creating_a_channel::of_a_test::{
    APerson,
    quiet,
};
use crate::linux::recording_server::{
    Behavior,
    Call,
    PrivateBus,
};
use crate::what_every_system_shares::notice::{
    Button,
    Sound,
    Urgency,
};
use monochromatic_waiting_in_tests::A_HANG;

/// The short bound the silent server's poster is given.
const SILENT_BOUND: Duration = Duration::from_millis(300);

fn identity() -> AppIdentity {
    return AppIdentity {
        bundle_identifier: "org.example.app".to_string(),
        windows_app_user_model_id: "Example.App".to_string(),
        icon_file: None,
        desktop_entry: "org.example.app".to_string(),
        app_name: "Example".to_string(),
        app_icon: "example-icon".to_string(),
    };
}

fn poster(
    bus: &PrivateBus,
    bound: Duration,
) -> Poster {
    let address = bus.address.clone();
    return Poster::on_bus(
        identity(),
        Box::new(move || {
            return crate::linux::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                bound,
            );
        }),
    );
}

fn plain() -> Notice {
    return Notice {
        title: "A title".to_string(),
        body: "A text.".to_string(),
        urgency: Urgency::Normal,
        channel: None,
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        buttons: Vec::new(),
        after_press: AfterPress::Goes,
    };
}

fn with_button(after_press: AfterPress) -> Notice {
    return Notice {
        buttons: vec![Button {
            key: "open".to_string(),
            label: "Open".to_string(),
        }],
        after_press,
        ..plain()
    };
}

/// A callback and the channel on which its calls arrive.
fn recorder() -> (OnPress, mpsc::Receiver<String>) {
    let (sender, receiver) = mpsc::channel::<String>();
    let on_press: OnPress = Arc::new(move |key: &str| {
        let _ = sender.send(key.to_string());
    });
    return (on_press, receiver);
}

fn press(
    service: &Connection,
    id: u32,
    key: &str,
) {
    crate::linux::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "ActionInvoked",
        &(id, key),
    ))
    .expect("the press is sent");
}

fn close(
    service: &Connection,
    id: u32,
) {
    crate::linux::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "NotificationClosed",
        &(id, 2_u32),
    ))
    .expect("the close signal is sent");
}

/// Wait,
/// a bounded time,
/// for the listener of `shown` to end.
fn ended(shown: &Shown) -> bool {
    let deadline = Instant::now() + A_HANG;
    while shown.listener_finished() == Some(false) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    return shown.listener_finished() == Some(true);
}

#[test]
fn a_plain_notification_carries_the_identity_and_the_two_hints_and_asks_nothing_first() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let shown = poster(&bus, A_HANG).post(&plain(), None).expect("posted");
    assert_eq!(shown.id(), 1);
    assert_eq!(shown.listener_finished(), None);
    assert_eq!(
        *calls.lock().expect("not poisoned"),
        vec![Call {
            app_name: "Example".to_string(),
            replaces_id: 0,
            app_icon: "example-icon".to_string(),
            summary: "A title".to_string(),
            body: "A text.".to_string(),
            actions: Vec::new(),
            hint_names: vec!["desktop-entry".to_string(), "urgency".to_string()],
            urgency: Some(1),
            desktop_entry: Some("org.example.app".to_string()),
            channel: None,
            expire_timeout: EXPIRY_SERVER_DEFAULT,
        }]
    );
}

#[test]
fn a_lasting_silent_notification_is_low_resident_and_is_replaced_and_withdrawn() {
    let bus = PrivateBus::start();
    let (_service, calls, closed) = bus.serve_recording_closes(Behavior::default(), &["actions"]);
    let mut line = poster(&bus, A_HANG);
    let notice = Notice {
        urgency: Urgency::Low,
        sound: Sound::Silent,
        lifetime: Lifetime::UntilWithdrawn,
        after_press: AfterPress::Stays,
        ..plain()
    };
    let mut shown = line.post(&notice, None).expect("posted");
    let first = shown.id();
    line.replace(&mut shown, &notice).expect("replaced");
    line.withdraw(&shown).expect("withdrawn");
    let seen = calls.lock().expect("not poisoned").clone();
    assert_eq!(seen[1].replaces_id, first);
    assert_eq!(seen[0].urgency, Some(0));
    assert_eq!(seen[0].expire_timeout, EXPIRY_NEVER);
    assert_eq!(
        seen[0].hint_names,
        vec!["desktop-entry", "resident", "suppress-sound", "urgency"]
    );
    assert_eq!(*closed.lock().expect("not poisoned"), vec![shown.id()]);
}

#[test]
fn a_button_that_goes_calls_back_once_for_our_notification_only() {
    let bus = PrivateBus::start();
    let (service, calls) = bus.serve_notifications(Duration::ZERO);
    let (on_press, pressed) = recorder();
    let shown = poster(&bus, A_HANG)
        .post(&with_button(AfterPress::Goes), Some(on_press))
        .expect("posted");
    assert_eq!(
        calls.lock().expect("not poisoned")[0].actions,
        vec!["open", "Open"]
    );
    press(&service, shown.id() + 1, "open");
    press(&service, shown.id(), "other");
    press(&service, shown.id(), "open");
    assert!(ended(&shown), "the listener ends after the press");
    assert_eq!(pressed.try_iter().collect::<Vec<_>>(), vec!["open"]);
}

#[test]
fn a_button_that_stays_is_heard_again_until_the_notification_closes() {
    let bus = PrivateBus::start();
    let (service, _calls) = bus.serve_notifications(Duration::ZERO);
    let (on_press, pressed) = recorder();
    let shown = poster(&bus, A_HANG)
        .post(&with_button(AfterPress::Stays), Some(on_press))
        .expect("posted");
    // Another notification's button and a button this one does not have call nothing.
    press(&service, shown.id() + 1, "open");
    press(&service, shown.id(), "other");
    press(&service, shown.id(), "open");
    press(&service, shown.id(), "open");
    close(&service, shown.id());
    assert!(ended(&shown), "the listener ends with its notification");
    assert_eq!(pressed.try_iter().count(), 2);
}

#[test]
fn a_replacement_keeps_its_button_and_one_listener() {
    let bus = PrivateBus::start();
    let (service, calls) = bus.serve_notifications(Duration::ZERO);
    let (on_press, pressed) = recorder();
    let mut line = poster(&bus, A_HANG);
    let notice = with_button(AfterPress::Stays);
    let mut shown = line.post(&notice, Some(on_press)).expect("posted");
    let first = shown.id();
    line.replace(&mut shown, &notice).expect("replaced");
    assert_eq!(
        calls.lock().expect("not poisoned")[1].actions,
        vec!["open", "Open"]
    );
    // The recording service answers a replacement with a new id, as a server may.
    assert_ne!(shown.id(), first);
    press(&service, shown.id(), "open");
    close(&service, shown.id());
    assert!(ended(&shown));
    assert_eq!(pressed.try_iter().count(), 1);
}

#[test]
fn each_notification_names_its_own_channel_and_one_without_a_channel_names_none() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    // Folders of the test's own, so that a channel of this test is never looked for among the person's files.
    let person = APerson::new();
    let mut line = poster(&bus, A_HANG).with_channel_folders(person.folders());
    // One poster, as one program has, with two kinds of notification and one that has no channel.
    for channel in [Some("example-downloads"), Some("example-messages"), None] {
        // `.map(quiet)` makes a channel of the name, when there is one.
        let notice = Notice {
            channel: channel.map(quiet),
            ..plain()
        };
        line.post(&notice, None).expect("posted");
    }
    let seen = calls.lock().expect("not poisoned").clone();
    // `.as_deref()` looks at each recorded name as a borrowed text, to compare it with the literals.
    assert_eq!(
        seen.iter()
            .map(|call| return call.channel.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("example-downloads"), Some("example-messages"), None]
    );
    assert_eq!(
        seen[0].hint_names,
        vec!["desktop-entry", "urgency", "x-kde-appname"]
    );
    assert_eq!(seen[2].hint_names, vec!["desktop-entry", "urgency"]);
}

#[test]
fn a_critical_notification_is_sent_as_the_urgency_byte_two() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications(Duration::ZERO);
    let notice = Notice {
        urgency: Urgency::Critical,
        ..plain()
    };
    poster(&bus, A_HANG).post(&notice, None).expect("posted");
    assert_eq!(calls.lock().expect("not poisoned")[0].urgency, Some(2));
}

#[test]
fn a_server_without_buttons_gets_the_text_alone() {
    let bus = PrivateBus::start();
    let (_service, calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["body"]);
    let (on_press, _pressed) = recorder();
    let shown = poster(&bus, A_HANG)
        .post(&with_button(AfterPress::Stays), Some(on_press))
        .expect("posted");
    assert_eq!(shown.listener_finished(), None);
    let seen = calls.lock().expect("not poisoned").clone();
    assert!(seen[0].actions.is_empty());
    assert_eq!(seen[0].hint_names, vec!["desktop-entry", "urgency"]);
}

#[test]
fn the_capabilities_are_the_servers_own_list() {
    let bus = PrivateBus::start();
    let (_service, _calls) =
        bus.serve_notifications_with_capabilities(Behavior::default(), &["actions", "body"]);
    let client = bus.connect(A_HANG).expect("connects");
    assert_eq!(
        capabilities(&client).expect("answers"),
        vec!["actions", "body"]
    );
}

#[test]
fn a_missing_a_refusing_and_a_silent_server_are_errors_within_the_bound() {
    let missing = PrivateBus::start();
    let refusing = PrivateBus::start();
    let (_refuser, _refused_calls) = refusing.serve_notifications_with(Behavior {
        delay: Duration::ZERO,
        refuse_first: 1,
    });
    let silent = PrivateBus::start();
    let (_slow, _slow_calls) = silent.serve_notifications(A_HANG);
    let expected: [(fn(&NotificationError) -> bool, Duration, bool); 3] = [
        (
            |error| return matches!(error, NotificationError::NoService(_)),
            A_HANG,
            false,
        ),
        (
            |error| return matches!(error, NotificationError::Other(_)),
            A_HANG,
            false,
        ),
        (
            |error| return matches!(error, NotificationError::NoAnswer(_)),
            SILENT_BOUND,
            true,
        ),
    ];
    for (bus, (is_the_reason, bound, waited)) in
        [&missing, &refusing, &silent].into_iter().zip(expected)
    {
        let mut line = poster(bus, bound);
        let started = Instant::now();
        let Err(error) = line.post(&plain(), None) else {
            panic!("this server takes nothing");
        };
        assert!(is_the_reason(&error), "{error:?}");
        if waited {
            assert!(
                started.elapsed() >= bound,
                "the silent server ended without waiting the bound: {:?}",
                started.elapsed()
            );
        }
        assert!(!line.connected(), "the next post connects anew");
    }
}

#[test]
fn the_first_failure_sets_the_one_warning() {
    let mut line = Poster::on_bus(
        identity(),
        Box::new(|| return Err(zbus::Error::Failure("no bus in this test".to_string()))),
    );
    assert!(!line.warned());
    let Err(error) = line.post(&plain(), None) else {
        panic!("there is no bus");
    };
    line.failed("could not be posted", &error);
    assert!(line.warned());
}
