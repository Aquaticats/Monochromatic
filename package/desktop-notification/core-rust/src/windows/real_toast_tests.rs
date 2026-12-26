//! Real toasts in a signed-in session of Windows.
//! Ignored in an ordinary run,
//! because they write the current person's registry and show toasts;
//! run them on a disposable machine with `cargo test -- --ignored --test-threads=1`.

/// What:
///     `ToastNotificationManager` is Windows' door to an app's toasts:
///     it shows them and lists and removes the ones that are up.
/// Why:
///     It lists the toasts Windows holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The Notification constructor and registration.getNotifications().
/// ```
use ::windows::UI::Notifications::ToastNotificationManager;

/// What:
///     `HSTRING` is Windows' own kind of text,
///     in 16 bit units.
/// Why:
///     The id goes to Windows in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use ::windows::core::HSTRING;

/// What:
///     `Poster` posts ordinary notifications.
/// Why:
///     Under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Poster } from './poster';
/// ```
use crate::windows::Poster;

/// What:
///     `ProgressNotification` shows the progress of a job.
/// Why:
///     Under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressNotification } from './progress';
/// ```
use crate::windows::ProgressNotification;

/// What:
///     `register` writes the app's registry key.
/// Why:
///     Each test makes its own entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { register } from './registration';
/// ```
use crate::windows::register;

/// What:
///     `unregister` deletes it again.
/// Why:
///     Each test takes it away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unregister } from './registration';
/// ```
use crate::windows::unregister;

/// What:
///     `AfterPress` says whether a press leaves the notification up.
/// Why:
///     A notice needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AfterPress;

/// What:
///     `AppIdentity` is who the app is to each system.
/// Why:
///     Each test has an app of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppIdentity } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AppIdentity;

/// What:
///     `Lifetime` says how long a notification stays.
/// Why:
///     A notice needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Lifetime } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Lifetime;

/// What:
///     `Notice` is one notification's words and settings,
///     the same on every system.
/// Why:
///     What is posted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Notice;

/// What:
///     `Permission` is what a system says about being allowed to notify.
/// Why:
///     The setting is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Permission } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Permission;

/// What:
///     `Sound` says whether a notification may make a sound.
/// Why:
///     The tests are silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

/// What:
///     `Urgency` says how much a notification asks for attention.
/// Why:
///     The tests show no banner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Urgency } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Urgency;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     A refusal is checked by its case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// What:
///     `ProgressEnd` says how a job ended.
/// Why:
///     Both kinds of end are tried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressEnd } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressEnd;

/// What:
///     `ProgressLook` is the app's title and button words for a kind of job.
/// Why:
///     The indicator needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressLook } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressLook;

/// What:
///     `ProgressView` is one moment of a job.
/// Why:
///     What the bar shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressView } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressView;

/// What:
///     An identity of this test run alone.
///     `format!` builds a `String` from a pattern whose `{}` places are filled in;
///     the `!` marks a macro,
///     code written out while the program is built.
/// Why:
///     The process number keeps runs apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `text ${value}`
/// ```
fn identity(name: &str) -> AppIdentity {
    let id = format!("Monochromatic.Test.{name}.{}", std::process::id());
    return AppIdentity {
        windows_toast_body_scheme: None,
        bundle_identifier: id.clone(),
        windows_app_user_model_id: id,
        icon_file: None,
        desktop_entry: name.to_string(),
        app_name: "Toast test".to_string(),
        app_icon: String::new(),
    };
}

/// A notice with this title and body that stays in the notification center without a banner.
fn quiet(
    title: &str,
    body: &str,
) -> Notice {
    return Notice {
        title: title.to_string(),
        body: body.to_string(),
        urgency: Urgency::Low,
        channel: None,
        sound: Sound::Silent,
        lifetime: Lifetime::UntilWithdrawn,
        buttons: Vec::new(),
        after_press: AfterPress::Stays,
    };
}

/// What:
///     The tags of the app's toasts that Windows has.
///     `Vec<T>` is a growable list;
///     `Vec::new()` and `vec![..]` build one.
///     Its sibling `&[T]` only borrows a list.
/// Why:
///     What Windows holds is what counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// T[]
/// ```
fn tags(id: &str) -> Vec<String> {
    let history = ToastNotificationManager::History()
        .and_then(|history| return history.GetHistoryWithId(&HSTRING::from(id)))
        .expect("Windows lists the app's toasts");
    return history
        .into_iter()
        .map(|toast| return toast.Tag().expect("a toast has a tag").to_string_lossy())
        .collect();
}

/// What:
///     `#[test]` marks a function the test runner calls;
///     the test fails when it panics.
/// Why:
///     These run only when asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('name', () => {});
/// ```
#[test]
// What:
//     `#[ignore = "why"]` skips a test unless the runner is asked for skipped tests too.
// Why:
//     They write the registry and show toasts.
//
// In TS you'd write (pseudocode):
// ```ts
// test.skip('name', () => {});
// ```
#[ignore = "shows real toasts; needs a signed-in Windows session"]
fn an_unregistered_app_has_no_service() {
    let who = identity("unregistered");
    let mut poster = Poster::session(who.clone());
    // What:
    //     `assert_eq!(a, b)` fails the test when the two differ; `assert!(x)` when `x` is false.
    // Why:
    //     Each test reads what came out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(a).toEqual(b);
    // ```
    assert_eq!(poster.permission(), Permission::NothingToAsk);
    let answered = poster.post(&quiet("title", "body"), None);
    // What:
    //     `matches!(value, pattern)` is true when the value is of that case.
    // Why:
    //     The kind of the refusal matters, not its words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value.kind === 'x'
    // ```
    assert!(
        matches!(answered, Err(NotificationError::NoService(_))),
        "{:?}",
        answered.err()
    );
    // What:
    //     `.expect("words")` takes the success value out, and ends the test with those words on a failure.
    // Why:
    //     Undoing what was never done succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // A throw fails the test by itself.
    // ```
    unregister(&who).expect("undoing nothing succeeds");
}

#[test]
#[ignore = "shows real toasts; needs a signed-in Windows session"]
fn post_replace_and_withdraw_keep_one_toast_and_then_none() {
    let who = identity("poster");
    register(&who).expect("registers");
    let mut poster = Poster::session(who.clone());
    // Windows has nothing to say of an app before its first toast.
    assert_eq!(poster.permission(), Permission::NothingToAsk);
    let mut shown = poster.post(&quiet("first", "body"), None).expect("posts");
    assert_eq!(poster.permission(), Permission::Allowed);
    let id = who.windows_app_user_model_id.as_str();
    assert_eq!(tags(id).len(), 1);
    poster
        .replace(&mut shown, &quiet("second", "body"))
        .expect("replaces");
    assert_eq!(tags(id).len(), 1);
    poster.withdraw(&shown).expect("withdraws");
    assert_eq!(tags(id), Vec::<String>::new());
    poster
        .withdraw(&shown)
        .expect("withdrawing twice is nothing");
    unregister(&who).expect("unregisters");
    let after = poster.post(&quiet("third", "body"), None);
    assert!(
        matches!(after, Err(NotificationError::NoService(_))),
        "{:?}",
        after.err()
    );
}

#[test]
#[ignore = "shows real toasts; needs a signed-in Windows session"]
fn hostile_and_very_long_names_are_taken() {
    let who = identity("hostile");
    register(&who).expect("registers");
    let mut poster = Poster::session(who.clone());
    let names = [
        "\"quoted\" 'single' <tag a=\"b\"/> &amp; & ]]> <!--",
        "control \u{0}\u{1}\u{7}\u{1b}[31m\u{7f}\u{85}\u{9f}\u{fffe} end",
        "👩‍👩‍👧 שלום مرحبا \u{202e}gpj.exe {progressValue}",
    ];
    // What:
    //     `for x in list` runs the block once for each item.
    // Why:
    //     Each hostile name is posted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const x of list) {}
    // ```
    for name in names {
        let shown = poster.post(&quiet(name, name), None);
        assert!(shown.is_ok(), "{name:?}: {:?}", shown.err());
    }
    let long = "長".repeat(1_000_000);
    let shown = poster.post(&quiet(&long, &long), None);
    assert!(shown.is_ok(), "{:?}", shown.err());
    assert_eq!(tags(&who.windows_app_user_model_id).len(), names.len() + 1);
    unregister(&who).expect("unregisters");
    assert_eq!(tags(&who.windows_app_user_model_id), Vec::<String>::new());
}

#[test]
#[ignore = "shows real toasts; needs a signed-in Windows session"]
fn progress_is_one_toast_that_is_updated_and_withdrawn() {
    let who = identity("progress");
    register(&who).expect("registers");
    let look = ProgressLook {
        identity: who.clone(),
        title: "Analyzing".to_string(),
        pause: None,
    };
    let mut progress = ProgressNotification::session(look, |_| return true);
    // What:
    //     `|input| ...` is a function written in place; `move` before it makes it take the variables it uses with it instead of borrowing them.
    // Why:
    //     Each step of the job differs in its number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (input) => ...
    // ```
    let view = |percent: u32| {
        return ProgressView {
            percent,
            text: format!("{percent} of 100"),
            paused: false,
        };
    };
    progress.open(&view(1)).expect("opens");
    progress.update(&view(60)).expect("updates");
    progress
        .update(&ProgressView {
            paused: true,
            ..view(60)
        })
        .expect("shows the paused toast");
    assert_eq!(tags(&who.windows_app_user_model_id).len(), 1);
    progress.close(&ProgressEnd::Finished).expect("closes");
    assert_eq!(tags(&who.windows_app_user_model_id), Vec::<String>::new());
    progress.open(&view(1)).expect("opens again");
    progress
        .close(&ProgressEnd::Failed("the disk is full".to_string()))
        .expect("closes and tells");
    // The progress toast's tag is "job"; the one left is the notification that says why.
    let left = tags(&who.windows_app_user_model_id);
    assert_eq!(left.len(), 1, "{left:?}");
    assert_ne!(left[0], "job");
    unregister(&who).expect("unregisters");
}

#[test]
#[ignore = "writes the current person's registry"]
fn registering_writes_only_what_is_missing_or_different() {
    let mut who = identity("register");
    assert!(register(&who).expect("writes a missing entry"));
    assert!(!register(&who).expect("leaves an entry as asked"));
    who.app_name = "Another name".to_string();
    assert!(register(&who).expect("writes a different name"));
    who.icon_file = Some(std::path::PathBuf::from("C:\\an\\icon.ico"));
    assert!(register(&who).expect("writes an added icon"));
    assert!(!register(&who).expect("leaves it"));
    who.icon_file = None;
    assert!(register(&who).expect("takes the icon away"));
    assert!(!register(&who).expect("leaves it"));
    unregister(&who).expect("unregisters");
}
