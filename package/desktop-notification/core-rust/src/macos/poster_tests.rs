//! Tests of the poster on a recording center,
//! and of the real session outside an app bundle.

/// Import the lock.
/// What:
///     `Mutex` is the standard library's lock:
/// it holds a value and lets one thread at a time reach it.
///     Its sibling `RwLock` lets many read at once.
/// Why:
///     A callback records what it is given,
/// and it may run on any thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so there is nothing to lock.
/// ```
use std::sync::Mutex;

/// What:
///     `Heard` is what the person did.
/// Why:
///     A test plays the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard } from './board';
/// ```
use crate::macos::board::Heard;

/// What:
///     `Call` belongs to the stand-in center.
/// Why:
///     Assertions read the calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Call } from './recording_center';
/// ```
use crate::macos::recording_center::Call;

/// What:
///     `RecordingCenter` belongs to the stand-in center.
/// Why:
///     The poster under test sits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecordingCenter } from './recording_center';
/// ```
use crate::macos::recording_center::RecordingCenter;

/// What:
///     `connect_to` belongs to the stand-in center.
/// Why:
///     The poster needs a way to the test's board.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect_to } from './recording_center';
/// ```
use crate::macos::recording_center::connect_to;

/// What:
///     `AfterPress` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     The test notice says one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AfterPress;

/// What:
///     `Button` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     It has a button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Button } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Button;

/// What:
///     `Lifetime` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     A notice states one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Lifetime } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Lifetime;

/// What:
///     `Sound` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     It states one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

/// What:
///     `on_press` makes an `OnPress` of a function.
/// Why:
///     The test hears presses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { onPress } from '../what_every_system_shares/press';
/// ```
use crate::what_every_system_shares::press::on_press;

/// What:
///     Everything the file under test declares,
///     private names too (`super` is the module around this one,
///     `*` all of it).
/// Why:
///     The tests are about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as subject from './poster';
/// ```
use super::*;

/// A notice with one button.
fn notice(urgency: Urgency) -> Notice {
    return Notice {
        title: "A title".to_string(),
        body: "A body".to_string(),
        urgency,
        channel: None,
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
        // What:
        //     `.filter_map(f)` keeps what `f` answers `Some` for; `match` picks by case and `_` is every other case.
        // Why:
        //     Only the deliveries are wanted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.flatMap((c) => c.kind === 'add' ? [c.request] : [])
        // ```
        .filter_map(|call| {
            return match call {
                Call::Add(request) => Some(request.clone()),
                _ => None,
            };
        })
        .collect();
}

// What:
//     `#[test]` marks a function as one test; `.expect("…")` takes the value out and fails the test on an error.
// Why:
//     The test runner calls it.
//
// In TS you'd write (pseudocode):
// ```ts
// test('...', () => {});
// ```
#[test]
fn replace_keeps_the_identifier_and_withdraw_removes_it() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    // What:
    //     `mut` allows changing the variable; `&board` lends the board.
    // Why:
    //     Posting changes the poster.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const poster = Poster.onBoard(connectTo(board));
    // ```
    let mut poster = Poster::on_board(connect_to(&board));
    let mut shown = poster
        .post(&notice(Urgency::Normal), None)
        .expect("the notification is posted");
    let other = poster
        .post(&notice(Urgency::Low), None)
        .expect("the notification is posted");
    // `&mut` lends for changing, `&` for reading.
    poster
        .replace(&mut shown, &notice(Urgency::Normal))
        .expect("the notification is replaced");
    poster
        .withdraw(&shown)
        .expect("the notification is withdrawn");
    let calls = center.taken();
    let requests = added(&calls);
    assert_eq!(requests[0].identifier, requests[2].identifier);
    // `assert_ne!` fails the test when the two are equal.
    assert_ne!(requests[0].identifier, requests[1].identifier);
    assert_ne!(shown.id(), other.id());
    assert_eq!(
        (requests[0].arrival, requests[1].arrival),
        (Arrival::Shown, Arrival::Quiet)
    );
    assert_eq!(
        calls.last(),
        Some(&Call::Remove(requests[0].identifier.clone()))
    );
    // With nobody to hear them, no buttons are offered.
    assert_eq!(requests[0].category, None);
}

#[test]
fn critical_urgency_arrives_as_normal_urgency_does() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let mut poster = Poster::on_board(connect_to(&board));
    poster
        .post(&notice(Urgency::Critical), None)
        .expect("the notification is posted");
    assert_eq!(added(&center.taken())[0].arrival, Arrival::Shown);
}

#[test]
fn a_press_reaches_the_callback_with_the_buttons_key() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let mut poster = Poster::on_board(connect_to(&board));
    // What:
    //     A list shared between the test and the callback, behind a lock.
    // Why:
    //     The callback records keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keys: string[] = [];
    // ```
    let keys = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&keys);
    let _shown = poster
        // What:
        //     `move |key|` is an arrow function that takes `into` with it; `.to_string()` copies the borrowed key.
        // Why:
        //     The key outlives the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // onPress((key) => into.push(key))
        // ```
        .post(
            &notice(Urgency::Normal),
            Some(on_press(move |key| {
                return into.lock().expect("not poisoned").push(key.to_string());
            })),
        )
        .expect("the notification is posted");
    let identifier = added(&center.taken())[0].identifier.clone();
    board.heard(&identifier, Heard::Button("open".to_string()));
    assert_eq!(
        *keys.lock().expect("not poisoned"),
        vec!["open".to_string()]
    );
}

#[test]
fn without_the_permission_nothing_is_shown_and_nothing_is_asked() {
    // A loop over pairs, taken apart into two names.
    for (permission, not_asked_yet) in [(Permission::NotAsked, true), (Permission::Refused, false)]
    {
        let (center, board) = RecordingCenter::with(permission);
        let mut poster = Poster::on_board(connect_to(&board));
        // What:
        //     `.err()` keeps the failure of a `Result` as an `Option`; `.unwrap()` demands there is one.
        // Why:
        //     The test wants the failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = expectThrow(() => poster.post(notice));
        // ```
        let error = poster.post(&notice(Urgency::Normal), None).err().unwrap();
        if not_asked_yet {
            assert_eq!(error, NotificationError::NotAskedYet);
        } else {
            // `matches!` asks for the case whatever it carries; `{error:?}` prints it on failure.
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
        windows_toast_body_scheme: None,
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
    assert!(
        matches!(outcome, Some(NotificationError::NoService(_))),
        "{outcome:?}"
    );
}
