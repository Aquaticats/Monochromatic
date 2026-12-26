//! Tests of a click on a notification itself,
//! on a private bus,
//! and of a failed job without a job view.
//! What an app hears is set once in a process;
//! nextest gives each test its own.

use std::sync::mpsc;
use std::time::Duration;

use crate::linux::dbus_step_bound::{
    METHOD_TIMEOUT,
    step,
};
use crate::linux::freedesktop::{
    NOTIFICATIONS_INTERFACE,
    NOTIFICATIONS_PATH,
};
use crate::linux::poster::Poster;
use crate::linux::private_bus::PrivateBus;
use crate::linux::progress::ProgressNotification;
use crate::what_every_system_shares::body_clicks::hear_body_clicks;
use crate::what_every_system_shares::notice::{
    AfterPress,
    AppIdentity,
    Button,
    Lifetime,
    Notice,
    Sound,
    Urgency,
};
use crate::what_every_system_shares::press::on_press;
use crate::what_every_system_shares::progress_view::{
    PauseWords,
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// The app of these tests.
fn identity() -> AppIdentity {
    return AppIdentity {
        windows_toast_body_scheme: None,
        bundle_identifier: "org.example.app".to_string(),
        windows_app_user_model_id: "Example.App".to_string(),
        icon_file: None,
        desktop_entry: "org.example.app".to_string(),
        app_name: "Example".to_string(),
        app_icon: "example-icon".to_string(),
    };
}

/// A poster on the private bus.
fn poster(bus: &PrivateBus) -> Poster {
    let address = bus.address.clone();
    return Poster::on_bus(
        identity(),
        Box::new(move || {
            return crate::linux::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                METHOD_TIMEOUT,
            );
        }),
    );
}

/// A notice with the given buttons.
fn notice(buttons: Vec<Button>) -> Notice {
    return Notice {
        title: "A title".to_string(),
        body: "A text.".to_string(),
        urgency: Urgency::Normal,
        channel: None,
        sound: Sound::Allowed,
        lifetime: Lifetime::GoesByItself,
        buttons,
        after_press: AfterPress::Goes,
    };
}

/// Emits the signal a server emits when an action is invoked.
fn invoke(
    service: &zbus::Connection,
    id: u32,
    key: &str,
) {
    step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "ActionInvoked",
        &(id, key),
    ))
    .expect("the signal is sent");
}

/// A notification without buttons offers the click,
/// and the click reaches the app.
#[test]
fn a_click_on_a_notification_without_buttons_is_heard() {
    let (sender, clicks) = mpsc::channel::<()>();
    hear_body_clicks(move || {
        let _ = sender.send(());
    });
    let bus = PrivateBus::start();
    let (service, calls) = bus.serve_notifications(Duration::ZERO);
    let shown = poster(&bus)
        .post(&notice(Vec::new()), None)
        .expect("posted");
    assert_eq!(
        calls.lock().expect("not poisoned")[0].actions,
        vec!["default", "Open"]
    );
    invoke(&service, shown.id(), "default");
    clicks
        .recv_timeout(METHOD_TIMEOUT)
        .expect("the click is heard");
}

/// A click on the body presses no button,
/// and a button is no click.
#[test]
fn a_click_on_the_body_presses_no_button() {
    let (click_sender, clicks) = mpsc::channel::<()>();
    hear_body_clicks(move || {
        let _ = click_sender.send(());
    });
    let (press_sender, presses) = mpsc::channel::<String>();
    let bus = PrivateBus::start();
    let (service, _calls) = bus.serve_notifications(Duration::ZERO);
    let button = Button {
        key: "undo".to_string(),
        label: "Undo".to_string(),
    };
    let shown = poster(&bus)
        .post(
            &notice(vec![button]),
            Some(on_press(move |key: &str| {
                let _ = press_sender.send(key.to_string());
            })),
        )
        .expect("posted");
    invoke(&service, shown.id(), "default");
    clicks
        .recv_timeout(METHOD_TIMEOUT)
        .expect("the click is heard");
    assert!(presses.try_recv().is_err(), "the click pressed no button");
}

/// The words of the job of these tests.
fn look() -> ProgressLook {
    return ProgressLook {
        identity: identity(),
        title: "Counting".to_string(),
        pause: Some(PauseWords {
            pause: "Pause".to_string(),
            resume: "Resume".to_string(),
        }),
    };
}

/// An indicator on the private bus,
/// with the channel its signals arrive on.
fn indicator(
    bus: &PrivateBus
) -> (
    ProgressNotification,
    mpsc::Receiver<crate::linux::progress::ProgressSignal>,
) {
    let (sender, signals) = mpsc::channel();
    let address = bus.address.clone();
    let shown = ProgressNotification::on_bus(
        look(),
        Box::new(move || {
            return crate::linux::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                METHOD_TIMEOUT,
            );
        }),
        move |signal| return sender.send(signal).is_ok(),
    );
    return (shown, signals);
}

/// The progress of the tests.
fn view() -> ProgressView {
    return ProgressView {
        percent: 1,
        text: "1 of 9".to_string(),
        paused: false,
    };
}

/// The progress notification offers the click beside Pause,
/// and reading it asks for nothing.
#[test]
fn a_click_on_the_progress_notification_is_heard_and_pauses_nothing() {
    let (sender, clicks) = mpsc::channel::<()>();
    hear_body_clicks(move || {
        let _ = sender.send(());
    });
    let bus = PrivateBus::start();
    let (service, calls) = bus.serve_notifications(Duration::ZERO);
    let (mut shown, signals) = indicator(&bus);
    shown.open(&view()).expect("opened");
    assert_eq!(
        calls.lock().expect("not poisoned")[0].actions,
        vec!["pause", "Pause", "default", "Open"]
    );
    invoke(&service, 1, "default");
    let signal = signals
        .recv_timeout(METHOD_TIMEOUT)
        .expect("the signal arrives");
    assert_eq!(shown.read(&signal), None);
    clicks
        .recv_timeout(METHOD_TIMEOUT)
        .expect("the click is heard");
}

/// A failed job is withdrawn and says why in a notification of its own;
/// a finished one says nothing.
#[test]
fn a_failed_job_without_a_job_view_says_why() {
    let bus = PrivateBus::start();
    let (_service, calls, closed) = bus.serve_recording_closes(Default::default(), &["actions"]);
    let (mut shown, _signals) = indicator(&bus);
    shown.open(&view()).expect("opened");
    shown.close(&ProgressEnd::Finished).expect("closed");
    assert_eq!(calls.lock().expect("not poisoned").len(), 1);
    shown.open(&view()).expect("opened again");
    shown
        .close(&ProgressEnd::Failed("The disk is gone.".to_string()))
        .expect("closed and told");
    let seen = calls.lock().expect("not poisoned").clone();
    assert_eq!(*closed.lock().expect("not poisoned"), vec![1, 2]);
    assert_eq!(seen.len(), 3);
    assert_eq!(
        (
            seen[2].replaces_id,
            seen[2].summary.as_str(),
            seen[2].body.as_str()
        ),
        (0, "Counting", "The disk is gone.")
    );
}
