//! Tests of the poster on a recording center,
//! and of the real session outside an app bundle.

/// Imports the lock that collects the pressed keys.
use std::sync::Mutex;

/// Imports the board's report.
use crate::macos::board::Heard;
/// Imports the stand-in center.
use crate::macos::recording_center::{
    Call,
    RecordingCenter,
    connect_to,
};
/// Imports the button and the choices of a notification.
use crate::what_every_system_shares::notice::{
    AfterPress,
    Button,
    Lifetime,
    Sound,
};
/// Imports how a test makes a callback.
use crate::what_every_system_shares::press::on_press;
use super::*;

/// A notice with one button.
fn notice(urgency: Urgency) -> Notice {
    return Notice {
        title: "A title".to_string(),
        body: "A body".to_string(),
        urgency,
        sound: Sound::Silent,
        lifetime: Lifetime::UntilWithdrawn,
        buttons: vec![Button {
            key: "open".to_string(),
            label: "Learn more".to_string(),
        }],
        after_press: AfterPress::Goes,
    };
}

/// The requests among the calls.
fn added(calls: &[Call]) -> Vec<Request> {
    return calls
        .iter()
        .filter_map(|call| {
            return match call {
                Call::Add(request) => Some(request.clone()),
                _ => None,
            };
        })
        .collect();
}

#[test]
fn replace_keeps_the_identifier_and_withdraw_removes_it() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let mut poster = Poster::on_board(connect_to(&board));
    let mut shown = poster.post(&notice(Urgency::Normal), None).unwrap();
    let other = poster.post(&notice(Urgency::Low), None).unwrap();
    poster.replace(&mut shown, &notice(Urgency::Normal)).unwrap();
    poster.withdraw(&shown).unwrap();
    let calls = center.taken();
    let requests = added(&calls);
    assert_eq!(requests[0].identifier, requests[2].identifier);
    assert_ne!(requests[0].identifier, requests[1].identifier);
    assert_ne!(shown.id(), other.id());
    assert_eq!((requests[0].arrival, requests[1].arrival), (Arrival::Shown, Arrival::Quiet));
    assert_eq!(calls.last(), Some(&Call::Remove(requests[0].identifier.clone())));
    // With nobody to hear them, no buttons are offered.
    assert_eq!(requests[0].category, None);
}

#[test]
fn a_press_reaches_the_callback_with_the_buttons_key() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let mut poster = Poster::on_board(connect_to(&board));
    let keys = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&keys);
    let _shown = poster
        .post(&notice(Urgency::Normal), Some(on_press(move |key| return into.lock().unwrap().push(key.to_string()))))
        .unwrap();
    let identifier = added(&center.taken())[0].identifier.clone();
    board.heard(&identifier, Heard::Button("open".to_string()));
    assert_eq!(*keys.lock().unwrap(), vec!["open".to_string()]);
}

#[test]
fn without_the_permission_nothing_is_shown_and_nothing_is_asked() {
    for (permission, not_asked_yet) in [(Permission::NotAsked, true), (Permission::Refused, false)] {
        let (center, board) = RecordingCenter::with(permission);
        let mut poster = Poster::on_board(connect_to(&board));
        let error = poster.post(&notice(Urgency::Normal), None).err().unwrap();
        if not_asked_yet {
            assert_eq!(error, NotificationError::NotAskedYet);
        } else {
            assert!(matches!(error, NotificationError::Refused(_)), "{error:?}");
        }
        assert_eq!(poster.permission(), permission);
        assert_eq!(center.taken(), vec![Call::Permission, Call::Permission]);
    }
}

// The test binary is in no app bundle. `ask_permission` is never called here:
// on a Mac where this ran inside a bundle it would put a question on the screen.
#[test]
fn outside_an_app_bundle_there_is_no_service_and_nothing_ends_the_program() {
    let identity = AppIdentity {
        bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
        windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
        icon_file: None,
        desktop_entry: "monochromatic.music-player".to_string(),
        app_name: "Music Player".to_string(),
        app_icon: "multimedia-player".to_string(),
    };
    let mut poster = Poster::session(identity);
    assert_eq!(poster.permission(), Permission::NothingToAsk);
    let outcome = poster.post(&notice(Urgency::Normal), None).err();
    assert!(matches!(outcome, Some(NotificationError::NoService(_))), "{outcome:?}");
}
