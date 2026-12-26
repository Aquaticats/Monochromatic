//! Tests of the notifier thread in `analysis_notification.rs` against a private bus;
//! the user's session bus is never used.

use std::time::{
    Duration,
    Instant,
};

use super::*;
use crate::unplayable_notification_bus_support::{
    Behavior,
    PrivateBus,
};

/// After a failed open nothing is tried until the permission changed,
/// and then the next report is shown.
#[test]
fn a_given_up_indicator_is_tried_again_after_the_permission_changed_and_only_then() {
    let bus = PrivateBus::start();
    let (_service, calls) = bus.serve_notifications_with(Behavior {
        delay: Duration::ZERO,
        refuse_first: 1,
    });
    let address = bus.address.clone();
    let notifier = AnalysisNotifier::spawn(NotifierConfig {
        identity: Identity {
            windows_toast_body_scheme: None,
            bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
            windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
            icon_file: None,
            desktop_entry: "monochromatic.music-player".to_string(),
            app_name: "Music Player".to_string(),
            app_icon: "multimedia-player".to_string(),
        },
        suspendable: false,
        on_pause: Box::new(|_| {}),
        connect: Box::new(move || {
            return crate::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                Duration::from_secs(3),
            );
        }),
    });
    // Refused, so the indicator is given up.
    notifier.report(1, 10);
    // Ignored: nothing changed.
    notifier.report(2, 10);
    notifier.try_again();
    notifier.report(3, 10);
    let end = Instant::now() + Duration::from_secs(10);
    while calls.lock().expect("not poisoned").is_empty() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    let seen = calls.lock().expect("not poisoned").clone();
    notifier.shutdown();
    assert_eq!(
        seen.first().map(|call| return call.body.as_str()),
        Some("3 of 10"),
        "{seen:?}"
    );
}

/// An indicator that cannot be brought up to date is taken away,
/// so none stays on screen with an old count.
#[test]
fn an_indicator_whose_update_fails_is_withdrawn() {
    let bus = PrivateBus::start();
    let (_service, calls, closed) = bus.serve_refusing_replacements();
    let address = bus.address.clone();
    let notifier = AnalysisNotifier::spawn(NotifierConfig {
        identity: Identity {
            windows_toast_body_scheme: None,
            bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
            windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
            icon_file: None,
            desktop_entry: "monochromatic.music-player".to_string(),
            app_name: "Music Player".to_string(),
            app_icon: "multimedia-player".to_string(),
        },
        suspendable: false,
        on_pause: Box::new(|_| {}),
        connect: Box::new(move || {
            return crate::dbus_step_bound::connect(
                zbus::connection::Builder::address(address.as_str()),
                Duration::from_secs(3),
            );
        }),
    });
    notifier.report(1, 10);
    let shown = Instant::now() + Duration::from_secs(10);
    while calls.lock().expect("not poisoned").is_empty() && Instant::now() < shown {
        std::thread::sleep(Duration::from_millis(10));
    }
    notifier.report(2, 10);
    let end = Instant::now() + Duration::from_secs(5);
    while closed.lock().expect("not poisoned").is_empty() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    let withdrawn = closed.lock().expect("not poisoned").clone();
    notifier.shutdown();
    assert_eq!(
        withdrawn,
        vec![1],
        "the one indicator that was up is taken away"
    );
}
