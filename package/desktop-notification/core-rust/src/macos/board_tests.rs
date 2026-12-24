//! Tests of what the board asks of the center,
//! its errors and the presses.

/// Imports the lock that collects what was heard.
use std::sync::Mutex;

/// Imports the stand-in center.
use crate::macos::recording_center::{
    Call,
    RecordingCenter,
};
use super::*;

/// A request with an invented title.
fn request(identifier: &str) -> Request {
    return Request {
        identifier: identifier.to_string(),
        title: "A title".to_string(),
        body: "A body".to_string(),
        arrival: Arrival::Shown,
        sound: Sound::Allowed,
        category: None,
    };
}

/// One button,
/// and the list that receives what is heard.
fn buttons(after_press: AfterPress) -> (Buttons, Arc<Mutex<Vec<Heard>>>) {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&heard);
    let buttons = Buttons {
        offered: vec![Button {
            key: "open".to_string(),
            label: "Learn more".to_string(),
        }],
        after_press,
        reports_dismissal: false,
        hearer: Arc::new(move |what| return into.lock().unwrap().push(what)),
    };
    return (buttons, heard);
}

#[test]
fn buttons_are_registered_before_the_delivery_and_only_once() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    board.put(request("a"), Some(buttons(AfterPress::Goes).0)).unwrap();
    let calls = center.taken();
    let [Call::Categories(registered), Call::Add(delivered)] = calls.as_slice() else {
        panic!("unexpected calls: {calls:?}");
    };
    assert_eq!(delivered.category.as_ref(), Some(&registered[0].identifier));
    board.put(request("b"), Some(buttons(AfterPress::Goes).0)).unwrap();
    assert!(matches!(center.taken().as_slice(), [Call::Add(_)]));
}

#[test]
fn a_press_that_goes_removes_the_notification_and_is_heard_once() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (offered, heard) = buttons(AfterPress::Goes);
    board.put(request("a"), Some(offered)).unwrap();
    center.taken();
    board.heard("a", Heard::Button("open".to_string()));
    board.heard("a", Heard::Button("open".to_string()));
    assert_eq!(center.taken(), vec![Call::Remove("a".to_string())]);
    assert_eq!(*heard.lock().unwrap(), vec![Heard::Button("open".to_string())]);
}

#[test]
fn a_press_that_stays_delivers_the_notification_again_quietly() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (offered, heard) = buttons(AfterPress::Stays);
    board.put(request("a"), Some(offered)).unwrap();
    center.taken();
    board.heard("a", Heard::Button("open".to_string()));
    let calls = center.taken();
    let [Call::Add(again)] = calls.as_slice() else {
        panic!("unexpected calls: {calls:?}");
    };
    assert_eq!((again.arrival, again.sound), (Arrival::Quiet, Sound::Silent));
    assert_eq!(heard.lock().unwrap().len(), 1);
}

#[test]
fn another_notification_or_an_unknown_key_is_not_heard() {
    let (_center, board) = RecordingCenter::with(Permission::Allowed);
    let (offered, heard) = buttons(AfterPress::Stays);
    board.put(request("a"), Some(offered)).unwrap();
    board.heard("b", Heard::Button("open".to_string()));
    board.heard("a", Heard::Button("other".to_string()));
    assert!(heard.lock().unwrap().is_empty());
}

#[test]
fn a_refused_delivery_leaves_no_record() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    *center.refusal.lock().unwrap() = Some(NotificationError::Other("no".to_string()));
    let (offered, heard) = buttons(AfterPress::Goes);
    assert_eq!(board.put(request("a"), Some(offered)), Err(NotificationError::Other("no".to_string())));
    board.heard("a", Heard::Button("open".to_string()));
    assert!(heard.lock().unwrap().is_empty());
}

#[test]
fn only_a_person_not_yet_asked_is_asked() {
    for (before, asked) in [
        (Permission::NotAsked, true),
        (Permission::Refused, false),
        (Permission::Allowed, false),
    ] {
        let (center, board) = RecordingCenter::with(before);
        board.ask_permission().unwrap();
        assert_eq!(center.taken().contains(&Call::Ask), asked, "{before:?}");
    }
}
