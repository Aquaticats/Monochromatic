//! Tests of what the board asks of the center,
//! its errors and the presses.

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
///     `Call` belongs to the stand-in center.
/// Why:
///     Assertions list the expected calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Call } from './recording_center';
/// ```
use crate::macos::recording_center::Call;

/// What:
///     `RecordingCenter` belongs to the stand-in center.
/// Why:
///     The board under test sits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecordingCenter } from './recording_center';
/// ```
use crate::macos::recording_center::RecordingCenter;

/// What:
///     Everything the file under test declares,
///     private names too (`super` is the module around this one,
///     `*` all of it).
/// Why:
///     The tests are about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as subject from './board';
/// ```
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
    // What:
    //     `Arc` is a shared owner, `Mutex` a lock, `Vec::new()` an empty list.
    // Why:
    //     The hearer writes, the test reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard: Heard[] = [];
    // ```
    let heard = Arc::new(Mutex::new(Vec::new()));
    // What:
    //     A second handle to the same list; `&` lends the first.
    // Why:
    //     The closure takes this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const into = heard;
    // ```
    let into = Arc::clone(&heard);
    let buttons = Buttons {
        offered: vec![Button {
            key: "open".to_string(),
            label: "Learn more".to_string(),
        }],
        after_press,
        reports_dismissal: false,
        // What:
        //     `move |what|` is an arrow function that takes `into` with it; `.lock().expect("…")` opens the lock and
        //     fails the test if a thread had panicked.
        // Why:
        //     It records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hearer: (what) => into.push(what),
        // ```
        hearer: Arc::new(move |what| return into.lock().expect("not poisoned").push(what)),
    };
    return (buttons, heard);
}

// What:
//     `#[test]` marks a function as one test. `.expect("…")` takes the value out of a `Result` and fails the
//     test on an error.
// Why:
//     The test runner calls it.
//
// In TS you'd write (pseudocode):
// ```ts
// test('...', () => {});
// ```
#[test]
fn buttons_are_registered_before_the_delivery_and_only_once() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    board
        .put(request("a"), Some(buttons(AfterPress::Goes).0))
        .expect("the board takes the notification");
    let calls = center.taken();
    // What:
    //     Takes a list of exactly these two apart and names what they carry; `else` runs for any other list.
    //     `panic!` fails the test; `{calls:?}` prints the list.
    // Why:
    //     Order and contents are checked at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first, second] = calls; if (!matches) throw new Error();
    // ```
    let [Call::Categories(registered), Call::Add(delivered)] = calls.as_slice() else {
        panic!("unexpected calls: {calls:?}");
    };
    assert_eq!(delivered.category.as_ref(), Some(&registered[0].identifier));
    board
        .put(request("b"), Some(buttons(AfterPress::Goes).0))
        .expect("the board takes the notification");
    // `assert!` fails the test unless true; `matches!` asks for the shape; `_` any value; `.as_slice()` lends the list.
    assert!(matches!(center.taken().as_slice(), [Call::Add(_)]));
}

#[test]
fn a_press_that_goes_removes_the_notification_and_is_heard_once() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (offered, heard) = buttons(AfterPress::Goes);
    board
        .put(request("a"), Some(offered))
        .expect("the board takes the notification");
    center.taken();
    board.heard("a", Heard::Button("open".to_string()));
    board.heard("a", Heard::Button("open".to_string()));
    // What:
    //     `assert_eq!` compares two values (`!` marks a macro); `vec![..]` writes a list.
    // Why:
    //     The whole list of calls must match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(center.taken()).toEqual([...]);
    // ```
    assert_eq!(center.taken(), vec![Call::Remove("a".to_string())]);
    assert_eq!(
        *heard.lock().expect("not poisoned"),
        vec![Heard::Button("open".to_string())]
    );
}

#[test]
fn a_press_that_stays_delivers_the_notification_again_quietly() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (offered, heard) = buttons(AfterPress::Stays);
    board
        .put(request("a"), Some(offered))
        .expect("the board takes the notification");
    center.taken();
    board.heard("a", Heard::Button("open".to_string()));
    let calls = center.taken();
    let [Call::Add(again)] = calls.as_slice() else {
        panic!("unexpected calls: {calls:?}");
    };
    assert_eq!(
        (again.arrival, again.sound),
        (Arrival::Quiet, Sound::Silent)
    );
    assert_eq!(heard.lock().expect("not poisoned").len(), 1);
}

#[test]
fn another_notification_or_an_unknown_key_is_not_heard() {
    let (_center, board) = RecordingCenter::with(Permission::Allowed);
    let (offered, heard) = buttons(AfterPress::Stays);
    board
        .put(request("a"), Some(offered))
        .expect("the board takes the notification");
    board.heard("b", Heard::Button("open".to_string()));
    board.heard("a", Heard::Button("other".to_string()));
    assert!(heard.lock().expect("not poisoned").is_empty());
}

#[test]
fn a_refused_delivery_leaves_no_record() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    // `*` writes through the guard; `Some` is the present case.
    *center.refusal.lock().expect("not poisoned") =
        Some(NotificationError::Other("no".to_string()));
    let (offered, heard) = buttons(AfterPress::Goes);
    assert_eq!(
        board.put(request("a"), Some(offered)),
        Err(NotificationError::Other("no".to_string()))
    );
    board.heard("a", Heard::Button("open".to_string()));
    assert!(heard.lock().expect("not poisoned").is_empty());
}

#[test]
fn only_a_person_not_yet_asked_is_asked() {
    // What:
    //     A loop over pairs, each taken apart into two names.
    // Why:
    //     One test for every permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [before, asked] of [...]) {}
    // ```
    for (before, asked) in [
        (Permission::NotAsked, true),
        (Permission::Refused, false),
        (Permission::Allowed, false),
    ] {
        let (center, board) = RecordingCenter::with(before);
        board.ask_permission().expect("the permission is asked");
        assert_eq!(center.taken().contains(&Call::Ask), asked, "{before:?}");
    }
}
