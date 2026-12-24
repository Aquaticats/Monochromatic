//! What `read` makes of what was heard,
//! without a call into Windows.

/// Imports what is tested.
use super::{
    Indicator,
    ProgressNotification,
    ProgressSignal,
};
/// Imports the app's words,
/// how a job ends and what the person did.
use crate::what_every_system_shares::progress_view::{
    ProgressAction,
    ProgressEnd,
    ProgressLook,
};
/// Imports the notice a failure becomes.
use crate::what_every_system_shares::notice::Notice;
/// Imports the reason a post can fail.
use crate::what_every_system_shares::notification_error::NotificationError;
/// Imports the lock around the list the stand-in for posting writes into.
use std::sync::Mutex;
/// Imports what the app says of itself.
use crate::what_every_system_shares::notice::AppIdentity;
/// Imports the record of one toast and what is heard of it.
use crate::windows::posted_toast::{
    Heard,
    PostedToast,
};

/// An indicator number `serial` that is up as far as `read` knows.
fn up(serial: u32) -> ProgressNotification {
    let identity = AppIdentity {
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
    progress.up = Some(Indicator {
        toast: PostedToast::new("id", "tag".to_string(), "group", true, String::new(), None, |_| {}),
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

#[test]
fn the_buttons_are_read_and_the_body_is_not() {
    let mut progress = up(2);
    assert_eq!(progress.read(&signal(2, "button:pause")), Some(ProgressAction::PauseAsked));
    assert_eq!(progress.read(&signal(2, "button:resume")), Some(ProgressAction::ResumeAsked));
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
/// What the stand-in was asked to post,
/// as title and body.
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
    progress.tell = record;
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
