//! What `read` makes of what was heard,
//! without a call into Windows.

/// What:
///     `Indicator` is the progress indicator that is up.
/// Why:
///     The test puts one up without showing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Indicator } from './progress';
/// ```
use super::Indicator;

/// What:
///     `ProgressNotification` shows the progress of a job.
/// Why:
///     The type under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressNotification } from './progress';
/// ```
use super::ProgressNotification;

/// What:
///     `ProgressSignal` is something heard about an indicator.
/// Why:
///     The test makes the signals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressSignal } from './progress';
/// ```
use super::ProgressSignal;

/// What:
///     `ProgressAction` is what the person asked of a progress indicator.
/// Why:
///     What `read` answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressAction } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressAction;

/// What:
///     `ProgressEnd` says how a job ended.
/// Why:
///     How the job ends in the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressEnd } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressEnd;

/// What:
///     `ProgressLook` is the app's title and button words for a kind of job.
/// Why:
///     An indicator needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressLook } from '../what_every_system_shares/progress_view';
/// ```
use crate::what_every_system_shares::progress_view::ProgressLook;

/// What:
///     `Notice` is one notification's words and settings,
///     the same on every system.
/// Why:
///     What the stand-in is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Notice;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     The stand-in answers like the real posting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// What:
///     `Mutex` is the standard library's lock:
///     one holder at a time reaches the value inside.
///     Its sibling `RwLock` lets many read at once.
/// Why:
///     The stand-in writes a list the test reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so there is nothing to lock.
/// ```
use std::sync::Mutex;

/// What:
///     `AppIdentity` is who the app is to each system.
/// Why:
///     An indicator needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppIdentity } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AppIdentity;

/// What:
///     `Heard` is what Windows reports of a toast.
/// Why:
///     The test says what Windows heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard } from './posted_toast';
/// ```
use crate::windows::posted_toast::Heard;

/// What:
///     `PostedToast` is the record of one toast.
/// Why:
///     An indicator holds one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PostedToast } from './posted_toast';
/// ```
use crate::windows::posted_toast::PostedToast;

/// What:
///     An indicator number `serial` that is up as far as `read` knows.
///     `fn name(input: Type) -> Type` declares a function;
///     the type after `->` is what it hands back.
/// Why:
///     Every test starts from an indicator that is up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function name(input: Type): Type
/// ```
fn up(serial: u32) -> ProgressNotification {
    let identity = AppIdentity {
        windows_toast_body_scheme: None,
        bundle_identifier: String::new(),
        windows_app_user_model_id: "Monochromatic.Test.Read".to_string(),
        icon_file: None,
        desktop_entry: String::new(),
        app_name: String::new(),
        app_icon: String::new(),
    };
    let mut progress = ProgressNotification::session(
        ProgressLook {
            identity,
            title: String::new(),
            pause: None,
        },
        |_| return true,
    );
    // What:
    //     `Option<T>` is a value of type `T` or nothing; `Some(...)` is the case with a value.
    // Why:
    //     The indicator is up as far as `read` knows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // T | undefined
    // ```
    progress.up = Some(Indicator {
        toast: PostedToast::new(
            "id",
            "tag".to_string(),
            "group",
            true,
            String::new(),
            None,
            |_| {},
        ),
        serial,
        paused: false,
    });
    return progress;
}

/// What Windows reported of indicator number `serial`.
fn signal(
    serial: u32,
    arguments: &str,
) -> ProgressSignal {
    return ProgressSignal {
        serial,
        heard: Heard::Pressed(arguments.to_string()),
    };
}

/// What:
///     `#[test]` marks a function the test runner calls;
///     the test fails when it panics.
/// Why:
///     Only a button of this indicator counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('name', () => {});
/// ```
#[test]
fn the_buttons_are_read_and_the_body_is_not() {
    let mut progress = up(2);
    // What:
    //     `assert_eq!(a, b)` fails the test when the two differ; `assert!(x)` when `x` is false.
    // Why:
    //     Each test reads what came out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(a).toEqual(b);
    // ```
    assert_eq!(
        progress.read(&signal(2, "button:pause")),
        Some(ProgressAction::PauseAsked)
    );
    assert_eq!(
        progress.read(&signal(2, "button:resume")),
        Some(ProgressAction::ResumeAsked)
    );
    assert_eq!(progress.read(&signal(2, "body")), None);
}

#[test]
fn a_signal_of_an_earlier_indicator_is_ignored() {
    let mut progress = up(2);
    assert_eq!(progress.read(&signal(1, "button:pause")), None);
}

#[test]
fn a_dismissal_takes_the_indicator_away() {
    let mut progress = up(2);
    let dismissed = ProgressSignal {
        serial: 2,
        heard: Heard::Dismissed,
    };
    assert_eq!(progress.read(&dismissed), Some(ProgressAction::Dismissed));
    assert_eq!(progress.read(&signal(2, "button:pause")), None);
}
/// What:
///     What the stand-in was asked to post,
///     as title and body.
///     `Mutex` is a lock around a value:
///     `.lock()` waits for it and hands out a guard,
///     and dropping the guard releases it.
/// Why:
///     A plain function cannot capture a list,
///     so the list stands beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so nothing to lock.
/// ```
static TOLD: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// The stand-in for posting.
fn record(
    _identity: &AppIdentity,
    notice: &Notice,
) -> Result<(), NotificationError> {
    TOLD.lock()
        .expect("no other holder")
        .push((notice.title.clone(), notice.body.clone()));
    return Ok(());
}

#[test]
fn a_failed_job_says_why_and_another_end_says_nothing() {
    let mut progress = up(2);
    // Nothing up, as after the person closed it: no call into Windows is made for the removal.
    progress.up = None;
    progress.look.title = "Analyzing".to_string();
    // What:
    //     `fn(..) -> ..` as a type is a plain function handed around as a value, one that captures nothing.
    // Why:
    //     The stand-in takes the place of the posting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (identity: AppIdentity) => void
    // ```
    progress.tell = record;
    // What:
    //     `.expect("words")` takes the success value out, and ends the test with those words on a failure.
    // Why:
    //     Closing must succeed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // A throw fails the test by itself.
    // ```
    progress.close(&ProgressEnd::Finished).expect("closes");
    progress.close(&ProgressEnd::Stopped).expect("closes");
    progress
        .close(&ProgressEnd::Failed("the disk is full".to_string()))
        .expect("closes");
    assert_eq!(
        *TOLD.lock().expect("no other holder"),
        [("Analyzing".to_string(), "the disk is full".to_string())]
    );
}
