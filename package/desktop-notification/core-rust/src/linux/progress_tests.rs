//! Tests of the progress messages,
//! calls and the indicator that holds them.
//! The calls themselves are covered by the end-to-end run against a mock bus;
//! these pin the payloads.

use zbus::Variant;

use super::*;
use crate::linux::freedesktop::{
    Backend,
    BusSignal,
    CLOSED_BY_USER,
    NOTIFICATIONS_INTERFACE,
    NOTIFICATIONS_PATH,
};
use crate::linux::progress_messages::*;
use crate::linux::signal_listener::spawn_listener;
use crate::what_every_system_shares::notice::AppIdentity;
use crate::what_every_system_shares::progress_view::{
    PauseWords,
    ProgressAction,
    ProgressEnd,
    ProgressLook,
    ProgressView,
};

/// An invented title.
const TITLE: &str = "Copying files";

fn words() -> PauseWords {
    return PauseWords {
        pause: "Pause".to_string(),
        resume: "Resume".to_string(),
    };
}

fn look() -> ProgressLook {
    return ProgressLook {
        identity: identity(),
        title: TITLE.to_string(),
        pause: Some(words()),
    };
}

/// What:
/// `identity` is the app identity every test uses.
/// Why:
/// the values match the shipped desktop file,
/// so a failing assertion reads like the real payload.
fn identity() -> AppIdentity {
    return AppIdentity {
        windows_toast_body_scheme: None,
        bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
        windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
        icon_file: None,
        desktop_entry: "monochromatic.music-player".to_string(),
        app_name: "Music Player".to_string(),
        app_icon: "multimedia-player".to_string(),
    };
}

/// What:
/// `view` builds a view.
/// Why:
/// the builders take a whole view.
fn view(
    percent: u32,
    text: &str,
    paused: bool,
) -> ProgressView {
    return ProgressView {
        percent,
        text: text.to_string(),
        paused,
    };
}

// What: the job request hints carry the header name and icon and the transient flag.
// Why: without them a dev run with no installed desktop file has a blank header, and without `transient` a finished
// job stays in the history.
#[test]
fn job_request_hints_name_the_app_and_make_the_job_transient() {
    let who = identity();
    let hints = job_request_hints(&who);
    assert_eq!(hints.len(), 3);
    assert_eq!(
        hints.get("application-display-name"),
        Some(&Variant::from("Music Player"))
    );
    assert_eq!(
        hints.get("application-icon-name"),
        Some(&Variant::from("multimedia-player"))
    );
    assert_eq!(hints.get("transient"), Some(&Variant::from(true)));
}

// What: the first update carries the title; later ones do not.
// Why: the title never changes, so it is sent once.
#[test]
fn only_the_first_job_update_carries_the_title() {
    let shown = view(33, "412 of 1,218", false);
    let first = job_update_properties(&shown, Some(TITLE));
    assert_eq!(first.get("title"), Some(&Variant::from(TITLE)));
    let later = job_update_properties(&shown, None);
    assert!(!later.contains_key("title"));
}

// What: a job update reports the count, an unsigned percent and the suspended flag.
// Why: Plasma reads `percent` as an unsigned integer and flips its button only from `suspended`.
#[test]
fn job_updates_carry_count_percent_and_suspended() {
    let shown = view(33, "412 of 1,218", true);
    let paused = job_update_properties(&shown, None);
    assert_eq!(
        paused.get("infoMessage"),
        Some(&Variant::from("412 of 1,218"))
    );
    assert_eq!(paused.get("percent"), Some(&Variant::U32(33)));
    assert_eq!(paused.get("suspended"), Some(&Variant::Bool(true)));
    assert_eq!(paused.len(), 3);
}

// What: the requested capability is exactly Suspendable.
// Why: Killable would add a Cancel button, and D84 makes analysis non-optional.
#[test]
fn the_job_capability_is_suspendable_and_never_killable() {
    assert_eq!(CAPABILITY_SUSPENDABLE, 2);
    assert_eq!(CAPABILITY_SUSPENDABLE & 1, 0);
}

// What: each end maps to its terminate code and message.
// Why: 0 removes a transient job quietly, 1 is a stop, and 2 shows the message.
#[test]
fn ends_map_to_terminate_codes() {
    assert_eq!(
        terminate_arguments(&ProgressEnd::Finished),
        (JOB_ERROR_NONE, String::new())
    );
    assert_eq!(
        terminate_arguments(&ProgressEnd::Stopped),
        (JOB_ERROR_KILLED, String::new())
    );
    assert_eq!(
        terminate_arguments(&ProgressEnd::Failed("disk unreadable".to_string())),
        (JOB_ERROR_USER, "disk unreadable".to_string())
    );
}

// What: the notification hints are exactly the decided set with the decided types.
// Why: the byte urgency and the 32-bit value are silent failures if sent as other integer types.
#[test]
fn notification_hints_are_the_decided_set() {
    let who = identity();
    let hints = notification_hints(&who, &view(33, "412 of 1,218", false));
    assert_eq!(hints.len(), 6);
    assert_eq!(hints.get("value"), Some(&Variant::I32(33)));
    assert_eq!(hints.get("urgency"), Some(&Variant::U8(0)));
    assert_eq!(hints.get("suppress-sound"), Some(&Variant::Bool(true)));
    assert_eq!(hints.get("category"), Some(&Variant::from("transfer")));
    assert_eq!(
        hints.get("desktop-entry"),
        Some(&Variant::from("monochromatic.music-player"))
    );
    assert_eq!(hints.get("resident"), Some(&Variant::Bool(true)));
    assert!(!hints.contains_key("transient"));
}

// What: the action pair is Pause when running, Resume when paused, and absent when not suspendable.
// Why: a button that does nothing must not be offered, and the label must say what a press does.
#[test]
fn notification_actions_follow_the_pause_state() {
    assert_eq!(
        notification_actions(Some(&words()), &view(1, "t", false)),
        vec![ACTION_PAUSE, "Pause"]
    );
    assert_eq!(
        notification_actions(Some(&words()), &view(1, "t", true)),
        vec![ACTION_RESUME, "Resume"]
    );
    assert!(notification_actions(None, &view(1, "t", false)).is_empty());
}

// What: the title is the decided text.
// Why: D107 names it, with the American spelling.

use std::sync::mpsc;
use std::time::Duration;

use crate::linux::dbus_step_bound::METHOD_TIMEOUT;
use crate::linux::recording_server::PrivateBus;

// What: the fallback notification opens, is replaced in place and is closed over a real private bus.
// Why: these are the zbus 6 calls (`Proxy::new`, `call`, `DBusProxy`) the indicator makes, run through `block_on`;
// the id the recording service returns for the first call is kept and sent back with the replacement.
#[test]
fn a_notification_opens_and_is_replaced_over_a_private_bus() {
    let bus = PrivateBus::start();
    let (service, calls) = bus.serve_notifications(Duration::ZERO);
    let client = bus.connect(METHOD_TIMEOUT).expect("the client connects");
    let mut server = ServerAnswer::default();
    let mut open =
        FdoNotification::open(&client, &look(), &view(10, "1 of 10", false), &mut server)
            .expect("the notification opens");
    let owner = service
        .unique_name()
        .expect("the service has a unique name");
    assert!(open.owns(owner.as_str(), 1));
    open.update(&look(), &view(20, "2 of 10", false), &mut server)
        .expect("the replacement is sent");
    let seen = calls.lock().expect("not poisoned").clone();
    assert_eq!(seen.len(), 2);
    assert_eq!((seen[0].replaces_id, seen[0].body.as_str()), (0, "1 of 10"));
    assert_eq!(
        seen[1].replaces_id, 1,
        "the replacement carries the id the first call returned"
    );
}

// What: a signal emitted on the bus reaches the listener thread as a decoded `BusSignal`.
// Why: the listener is the one place the player reads a zbus 6 `MessageStream`; the match rule is registered before
// `spawn_listener` returns, so a signal sent right after it is never missed.
#[test]
fn a_listener_forwards_an_action_signal_from_a_private_bus() {
    let bus = PrivateBus::start();
    let (service, _calls) = bus.serve_notifications(Duration::ZERO);
    let client = bus.connect(METHOD_TIMEOUT).expect("the client connects");
    let (sender, receiver) = mpsc::channel();
    let handle = spawn_listener(&client, Backend::Notification, move |signal| {
        return sender.send(signal).is_ok();
    })
    .expect("the listener subscribes");
    // A signal of another interface is the negative control: it must not be forwarded.
    crate::linux::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        "org.example.Other",
        "ActionInvoked",
        &(7_u32, "pause"),
    ))
    .expect("the control signal is sent");
    crate::linux::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "ActionInvoked",
        &(7_u32, ACTION_PAUSE),
    ))
    .expect("the signal is sent");
    let received = receiver
        .recv_timeout(METHOD_TIMEOUT)
        .expect("the listener forwards the signal");
    let owner = service
        .unique_name()
        .expect("the service has a unique name")
        .to_string();
    assert_eq!(
        received,
        BusSignal::ActionInvoked {
            sender: owner,
            id: 7,
            key: ACTION_PAUSE.to_string()
        }
    );
    drop(receiver);
    // The listener ends on the next signal once its receiver is gone.
    crate::linux::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "NotificationClosed",
        &(7_u32, CLOSED_BY_USER),
    ))
    .expect("the closing signal is sent");
    handle.join().expect("the listener thread ends cleanly");
}

#[test]
fn the_indicator_falls_back_to_a_notification_reads_its_own_button_and_closes() {
    let bus = PrivateBus::start();
    let (service, calls, closed) = bus.serve_recording_closes(Default::default(), &["actions"]);
    let address = bus.address.clone();
    let (sender, receiver) = mpsc::channel();
    let mut shown = ProgressNotification::on_bus(
        look(),
        Box::new(move || {
            return crate::linux::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                METHOD_TIMEOUT,
            );
        }),
        move |signal| return sender.send(signal).is_ok(),
    );
    shown
        .open(&view(10, "1 of 10", false))
        .expect("the notification opens");
    shown
        .update(&view(20, "2 of 10", false))
        .expect("it is replaced");
    crate::linux::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "ActionInvoked",
        // The recording service answers the replacement with the second id.
        &(2_u32, ACTION_PAUSE),
    ))
    .expect("the press is sent");
    let signal = receiver
        .recv_timeout(METHOD_TIMEOUT)
        .expect("the press is forwarded");
    assert_eq!(shown.read(&signal), Some(ProgressAction::PauseAsked));
    shown.close(&ProgressEnd::Finished).expect("it closes");
    assert_eq!(
        shown.read(&signal),
        None,
        "a press after the close is not ours"
    );
    assert_eq!(calls.lock().expect("not poisoned").len(), 2);
    assert_eq!(*closed.lock().expect("not poisoned"), vec![2]);
}

/// The indicator on a private bus,
/// with the signals it hears.
fn indicator_on(bus: &PrivateBus) -> (ProgressNotification, mpsc::Receiver<ProgressSignal>) {
    let address = bus.address.clone();
    let (sender, receiver) = mpsc::channel();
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
    return (shown, receiver);
}

/// The person dismisses while an update is under way:
/// the server answers the update with a new notification,
/// and the dismissal of the old one is read afterwards.
/// Then the dismissal counts and the new one goes too.
#[test]
fn a_dismissal_an_update_overtook_is_read_and_the_new_notification_is_taken_away() {
    let bus = PrivateBus::start();
    let (service, _calls, closed) = bus.serve_recording_closes(Default::default(), &["actions"]);
    let (mut shown, receiver) = indicator_on(&bus);
    shown
        .open(&view(10, "1 of 10", false))
        .expect("the notification opens");
    // The recording service answers the replacement with the second id, as for a notification that was gone.
    shown
        .update(&view(20, "2 of 10", false))
        .expect("it is replaced");
    crate::linux::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "NotificationClosed",
        &(1_u32, CLOSED_BY_USER),
    ))
    .expect("the dismissal is sent");
    let signal = receiver
        .recv_timeout(METHOD_TIMEOUT)
        .expect("the dismissal is forwarded");
    assert_eq!(shown.read(&signal), Some(ProgressAction::Dismissed));
    assert_eq!(
        *closed.lock().expect("not poisoned"),
        vec![2],
        "the new notification is taken away"
    );
}

/// A server that keeps the id shows the dismissed notification again with the update that overtook the dismissal,
/// so it is taken away when the dismissal is read.
#[test]
fn a_dismissal_takes_away_what_an_update_may_have_shown_again() {
    let bus = PrivateBus::start();
    let (service, _calls, closed) = bus.serve_recording_closes(Default::default(), &["actions"]);
    let (mut shown, receiver) = indicator_on(&bus);
    shown
        .open(&view(10, "1 of 10", false))
        .expect("the notification opens");
    crate::linux::dbus_step_bound::step(service.emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS_INTERFACE,
        "NotificationClosed",
        &(1_u32, CLOSED_BY_USER),
    ))
    .expect("the dismissal is sent");
    let signal = receiver
        .recv_timeout(METHOD_TIMEOUT)
        .expect("the dismissal is forwarded");
    assert_eq!(shown.read(&signal), Some(ProgressAction::Dismissed));
    assert_eq!(*closed.lock().expect("not poisoned"), vec![1]);
}

#[test]
fn a_bus_with_no_notification_service_fails_the_open_and_is_not_tried_again() {
    let bus = PrivateBus::start();
    let address = bus.address.clone();
    let mut shown = ProgressNotification::on_bus(
        look(),
        Box::new(move || {
            return crate::linux::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                METHOD_TIMEOUT,
            );
        }),
        |_signal| return true,
    );
    assert!(shown.open(&view(1, "1 of 10", false)).is_err());
    shown.forget();
    shown
        .update(&view(2, "2 of 10", false))
        .expect("with nothing up an update does nothing");
}
