//! Tests of the indicator on a recording center.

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
///     The indicator under test sits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecordingCenter } from './recording_center';
/// ```
use crate::macos::recording_center::RecordingCenter;

/// What:
///     `connect_to` belongs to the stand-in center.
/// Why:
///     The indicator needs a way to the test's board.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect_to } from './recording_center';
/// ```
use crate::macos::recording_center::connect_to;

/// What:
///     `AppIdentity` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     A look carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppIdentity } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AppIdentity;

/// What:
///     `Permission` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     Each test sets one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Permission } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Permission;

/// What:
///     `PauseWords` are the Pause button's two labels.
/// Why:
///     The test indicator can pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PauseWords } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::PauseWords;

/// What:
///     Everything the file under test declares,
///     private names too (`super` is the module around this one,
///     `*` all of it).
/// Why:
///     The tests are about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as subject from './progress';
/// ```
use super::*;

/// An indicator on `board`,
/// and the list its signals land in.
fn indicator(board: &Arc<Board>) -> (ProgressNotification, Arc<Mutex<Vec<ProgressSignal>>>) {
    // What:
    //     `Arc` is a shared owner, `Mutex` a lock, `Vec::new()` an empty list.
    // Why:
    //     The callback writes, the test reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signals: ProgressSignal[] = [];
    // ```
    let signals = Arc::new(Mutex::new(Vec::new()));
    // What:
    //     A second handle to the same list.
    // Why:
    //     The closure takes this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const into = signals;
    // ```
    let into = Arc::clone(&signals);
    let look = ProgressLook {
        identity: AppIdentity {
            windows_toast_body_scheme: None,
            bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
            windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
            icon_file: None,
            desktop_entry: "monochromatic.music-player".to_string(),
            app_name: "Music Player".to_string(),
            app_icon: "multimedia-player".to_string(),
        },
        title: "Copying files".to_string(),
        pause: Some(PauseWords {
            pause: "Pause".to_string(),
            resume: "Resume".to_string(),
        }),
    };
    // What:
    //     `move |signal|` is an arrow function that takes `into` with it; `.lock().expect("…")` opens the lock.
    // Why:
    //     It records each signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (signal) => { into.push(signal); return true; }
    // ```
    let built = ProgressNotification::on_board(look, connect_to(board), move |signal| {
        into.lock().expect("not poisoned").push(signal);
        return true;
    });
    return (built, signals);
}

/// A view saying `text`.
fn view(
    text: &str,
    paused: bool,
) -> ProgressView {
    return ProgressView {
        percent: 1,
        text: text.to_string(),
        paused,
    };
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
fn one_quiet_notification_is_replaced_and_withdrawn() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (mut progress, _signals) = indicator(&board);
    progress
        .open(&view("1 of 3", false))
        .expect("the indicator opens");
    // The same words again: nothing is delivered.
    progress
        .update(&view("1 of 3", false))
        .expect("the indicator is updated");
    progress
        .update(&view("2 of 3", false))
        .expect("the indicator is updated");
    progress
        .close(&ProgressEnd::Finished)
        .expect("the indicator closes");
    let calls = center.taken();
    // What:
    //     `Vec<&Request>` is a list of borrowed requests; `.filter_map(f)` keeps what `f` answers `Some` for;
    //     `_` is every other case.
    // Why:
    //     Only the deliveries are wanted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const adds = calls.flatMap(...);
    // ```
    let adds: Vec<&Request> = calls
        .iter()
        .filter_map(|call| {
            return match call {
                Call::Add(request) => Some(request),
                _ => None,
            };
        })
        .collect();
    // What:
    //     `assert_eq!` compares; `::<Vec<_>>` says to collect into a list, `_` lets the compiler name the items;
    //     `vec![..]` writes a list.
    // Why:
    //     The bodies in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(adds.map((r) => r.body)).toEqual([...]);
    // ```
    assert_eq!(
        adds.iter()
            .map(|request| return request.body.as_str())
            .collect::<Vec<_>>(),
        vec!["1 of 3", "2 of 3"]
    );
    // `assert!` fails unless true; `.all(f)` is `every`.
    assert!(
        adds.iter()
            .all(|request| return request.arrival == Arrival::Quiet
                && request.sound == Sound::Silent)
    );
    assert_eq!(adds[0].identifier, adds[1].identifier);
    assert_eq!(
        calls.last(),
        Some(&Call::Remove(adds[0].identifier.clone()))
    );
}

#[test]
fn pause_then_resume_then_dismissal_are_read() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (mut progress, signals) = indicator(&board);
    progress
        .open(&view("1 of 3", false))
        .expect("the indicator opens");
    let identifier = progress.up.as_ref().unwrap().identifier.clone();
    // What:
    //     A closure kept in a variable; `&mut` lends the indicator for changing; `.pop()` takes the last signal.
    // Why:
    //     Three steps are played the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (open, heard) => { ...; return open.read(signals.pop()!); };
    // ```
    let read = |open: &mut ProgressNotification, heard: Heard| {
        board.heard(&identifier, heard);
        let signal = signals.lock().expect("not poisoned").pop().unwrap();
        return open.read(&signal);
    };
    assert_eq!(
        read(&mut progress, Heard::Button(PAUSE.to_string())),
        Some(ProgressAction::PauseAsked)
    );
    center.taken();
    progress
        .update(&view("1 of 3", true))
        .expect("the indicator is updated");
    let calls = center.taken();
    // What:
    //     Takes the first call out if it is a registration, else runs the `else`; `panic!` fails the test.
    // Why:
    //     The button's label is checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first] = calls;
    // ```
    let Some(Call::Categories(registered)) = calls.first() else {
        panic!("unexpected calls: {calls:?}");
    };
    assert!(
        registered
            .iter()
            .any(|category| return category.buttons[0].label == "Resume")
    );
    assert_eq!(
        read(&mut progress, Heard::Button(RESUME.to_string())),
        Some(ProgressAction::ResumeAsked)
    );
    board.heard(&identifier, Heard::Dismissed);
    // An update arrives between the dismissal and its reading, and delivers it again.
    progress
        .update(&view("2 of 3", true))
        .expect("the indicator is updated");
    let signal = signals.lock().expect("not poisoned").pop().unwrap();
    center.taken();
    assert_eq!(progress.read(&signal), Some(ProgressAction::Dismissed));
    assert_eq!(center.taken(), vec![Call::Remove(identifier.clone())]);
    progress
        .update(&view("3 of 3", false))
        .expect("the indicator is updated");
    assert!(
        center.taken().is_empty(),
        "a dismissed indicator stays gone"
    );
}

#[test]
fn without_the_permission_no_indicator_opens() {
    let (center, board) = RecordingCenter::with(Permission::NotAsked);
    let (mut progress, _signals) = indicator(&board);
    assert_eq!(
        progress.open(&view("1 of 3", false)),
        Err(NotificationError::NotAskedYet)
    );
    assert_eq!(center.taken(), vec![Call::Permission]);
}

#[test]
fn a_signal_of_another_notification_is_not_read() {
    let (_center, board) = RecordingCenter::with(Permission::Allowed);
    let (mut progress, _signals) = indicator(&board);
    progress
        .open(&view("1 of 3", false))
        .expect("the indicator opens");
    let other = ProgressSignal {
        identifier: "another".to_string(),
        heard: Heard::Button(PAUSE.to_string()),
    };
    assert_eq!(progress.read(&other), None);
}

#[test]
fn a_failed_job_withdraws_the_progress_and_tells_why_on_its_own() {
    let (center, board) = RecordingCenter::with(Permission::Allowed);
    let (mut progress, _signals) = indicator(&board);
    progress
        .open(&view("1 of 3", false))
        .expect("the indicator opens");
    let identifier = progress.up.as_ref().unwrap().identifier.clone();
    center.taken();
    progress
        .close(&ProgressEnd::Failed("The disk is full".to_string()))
        .expect("the indicator closes");
    let calls = center.taken();
    // What:
    //     Takes a list of exactly these three apart and names what they carry.
    // Why:
    //     Order and contents at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [removal, , add] = calls;
    // ```
    let [Call::Remove(removed), Call::Permission, Call::Add(told)] = calls.as_slice() else {
        panic!("unexpected calls: {calls:?}");
    };
    // `*` reads the text behind the borrowed `removed`.
    assert_eq!(*removed, identifier);
    assert_ne!(told.identifier, identifier);
    assert_eq!(
        (told.title.as_str(), told.body.as_str()),
        ("Copying files", "The disk is full")
    );
    assert_eq!(
        (told.arrival, told.sound, told.category.as_ref()),
        (Arrival::Shown, Sound::Allowed, None)
    );
}

#[test]
fn a_failure_without_the_permission_answers_as_a_post_does() {
    let (center, board) = RecordingCenter::with(Permission::NotAsked);
    let (mut progress, _signals) = indicator(&board);
    let failed = ProgressEnd::Failed("The disk is full".to_string());
    assert_eq!(progress.close(&failed), Err(NotificationError::NotAskedYet));
    assert_eq!(center.taken(), vec![Call::Permission]);
}
