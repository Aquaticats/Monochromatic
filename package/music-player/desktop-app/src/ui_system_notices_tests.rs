//! Each message that the window hears of is sorted as D148 says:
//! what came about by itself is reported to the notifier and not drawn,
//! what the person just did is answered in the window.

use std::path::PathBuf;
use std::time::Duration;

use music_player::command::Update;
use music_player::peakcache::keystore::KeystorePromptResult;
use music_player::state_and_event_notification::LastingState;
use slint::{
    ComponentHandle,
    Model,
};
use truepeak_core::{
    KeystoreAnswer,
    KeystoreNoticeEvent,
    KeystoreScreenRows,
};

use super::Report;
use crate::AppWindow;
use crate::keystore_notices::{
    observe_event_at,
    prompt_finished,
    refresh_at,
};
use crate::ui_test_support::{
    focus_label,
    focused_accessible,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

fn texts(app: &AppWindow) -> Vec<String> {
    return app
        .get_feedback_items()
        .iter()
        .map(|item| return item.text.to_string())
        .collect();
}

/// The states and events reported so far,
/// each as a short name.
fn names(reports: &std::cell::RefCell<Vec<Report>>) -> Vec<String> {
    return reports
        .borrow()
        .iter()
        .map(|report| {
            return match report {
                Report::Began(state, words) => format!("began {state:?}: {}", words.title),
                Report::Ended(state) => format!("ended {state:?}"),
                Report::Happened(words) => format!("happened: {}", words.title),
            };
        })
        .collect();
}

fn window() -> AppWindow {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    crate::keystore_notices::set_prompt_record_only();
    crate::keystore_notices::set_test_clock(Duration::ZERO);
    crate::keystore_notices::attach_window(&app);
    load_library(&app);
    return app;
}

/// A keyring that needs the person while rows wait,
/// told two seconds after the folder opened.
fn lock_keyring(app: &AppWindow) {
    observe_event_at(app, KeystoreNoticeEvent::FolderOpened, Duration::ZERO);
    observe_event_at(
        app,
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou),
        Duration::ZERO,
    );
    observe_event_at(
        app,
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        Duration::ZERO,
    );
    refresh_at(app, Duration::from_secs(2));
}

#[test]
fn a_missing_sound_output_is_a_lasting_notification_and_play_is_answered_in_the_window() {
    let app = window();
    let reports = super::record();
    crate::ui_screen::apply_update(
        &app,
        &Update::AudioUnavailable {
            reason: "audio error: core connect: CreationFailed".to_string(),
        },
    );
    assert_eq!(
        names(&reports),
        vec!["began NoSoundOutput: No sound output"]
    );
    assert!(
        texts(&app).is_empty(),
        "nothing is drawn for what came about by itself"
    );
    assert!(app.get_sound_output_missing());
    crate::ui_screen::apply_update(&app, &Update::PlayUnheard);
    crate::ui_screen::apply_update(&app, &Update::PlayUnheard);
    assert_eq!(
        texts(&app),
        vec![crate::ui_notices::audio_unavailable_message().to_string()]
    );
    assert_eq!(reports.borrow().len(), 1, "Play posts nothing");
    crate::ui_screen::apply_update(&app, &Update::AudioOutputBack);
    assert!(!app.get_sound_output_missing(), "the line goes");
    assert_eq!(reports.borrow().len(), 2, "the notification is withdrawn");
    crate::ui_screen::apply_update(&app, &Update::AudioOutputLost);
    assert!(app.get_sound_output_missing(), "the line is back at once");
    assert_eq!(
        reports.borrow().len(),
        2,
        "nothing is posted at the moment of a loss"
    );
}

#[test]
fn a_folder_gone_is_one_lasting_notification_and_a_press_is_answered_in_the_window() {
    let app = window();
    let reports = super::record();
    crate::ui_screen::apply_update(
        &app,
        &Update::FolderGone {
            name: "Music".to_string(),
            ejected: false,
        },
    );
    assert!(app.get_folder_missing(), "the line under the title says it");
    assert_eq!(
        names(&reports),
        vec!["began FolderNotThere: Folder not there"]
    );
    assert!(
        texts(&app).is_empty(),
        "nothing is drawn for what came about by itself"
    );
    crate::ui_screen::apply_update(
        &app,
        &Update::TapFolderGone {
            name: "Music".to_string(),
        },
    );
    assert_eq!(
        texts(&app),
        vec!["The folder “Music” is not there right now.".to_string()]
    );
    crate::ui_screen::apply_update(&app, &Update::FolderBack);
    assert!(!app.get_folder_missing());
    assert_eq!(names(&reports)[1], "ended FolderNotThere");
}

/// A folder whose watch the system refused is said once as a lasting notification (D148),
/// and withdrawn when a later walk finds the watch standing.
#[test]
fn a_refused_folder_watch_is_a_lasting_notification_and_is_withdrawn() {
    let app = window();
    let reports = super::record();
    crate::ui_screen::apply_update(
        &app,
        &Update::FolderWatchRefused {
            name: "Music".to_string(),
            refused: true,
        },
    );
    assert!(
        texts(&app).is_empty(),
        "nothing is drawn for what came about by itself"
    );
    assert_eq!(
        names(&reports),
        vec!["began FolderWatchRefused: New songs may not appear right away"]
    );
    let body: String = match &reports.borrow()[0] {
        Report::Began(_, words) => words.body.clone(),
        other => panic!("expected a began report, got {other:?}"),
    };
    assert_eq!(
        body,
        "The player can't see changes to the folder “Music” on its own, so a song you add now appears when you switch back to the window."
    );
    crate::ui_screen::apply_update(
        &app,
        &Update::FolderWatchRefused {
            name: "Music".to_string(),
            refused: false,
        },
    );
    assert_eq!(
        names(&reports),
        vec![
            "began FolderWatchRefused: New songs may not appear right away",
            "ended FolderWatchRefused",
        ]
    );
}

/// A person who ejected the drive gets no notification,
/// and the line under the title still says the folder is away.
#[test]
fn a_folder_gone_by_eject_is_said_under_the_title_and_posts_nothing() {
    let app = window();
    let reports = super::record();
    crate::ui_screen::apply_update(
        &app,
        &Update::FolderGone {
            name: "Music".to_string(),
            ejected: true,
        },
    );
    assert!(app.get_folder_missing(), "the line under the title says it");
    assert!(
        reports.borrow().is_empty(),
        "nothing is posted after an eject"
    );
    assert!(
        texts(&app).is_empty(),
        "nothing is drawn for what the person just did"
    );
    crate::ui_screen::apply_update(&app, &Update::FolderBack);
    assert!(
        !app.get_folder_missing(),
        "the line goes when the folder is back"
    );
}

#[test]
fn a_tapped_file_that_cannot_be_opened_is_answered_in_the_window_once_and_marked() {
    let app = window();
    let reports = super::record();
    let update = Update::TapUnplayable(PathBuf::from("/music/album/broken.flac"));
    crate::ui_screen::apply_update(&app, &update);
    crate::ui_screen::apply_update(&app, &update);
    assert_eq!(
        texts(&app),
        vec!["broken.flac can't be played.".to_string()]
    );
    assert!(
        crate::ui_screen::read_screen()
            .unplayable
            .contains(&PathBuf::from("/music/album/broken.flac"))
    );
    assert!(reports.borrow().is_empty());
}

#[test]
fn a_tapped_file_the_system_denies_is_answered_in_the_window_and_not_marked() {
    let app = window();
    let reports = super::record();
    crate::ui_screen::apply_update(
        &app,
        &Update::TapDenied(PathBuf::from("/music/album/closed.flac")),
    );
    assert_eq!(
        texts(&app),
        vec!["Your system does not let the player read closed.flac.".to_string()]
    );
    assert!(crate::ui_screen::read_screen().unplayable.is_empty());
    assert!(reports.borrow().is_empty());
}

#[test]
fn a_removed_file_is_a_notification_and_not_a_message_in_the_window() {
    let app = window();
    let reports = super::record();
    crate::ui_screen::apply_update(
        &app,
        &Update::FileGone {
            path: PathBuf::from("/music/album/gone.flac"),
            was_playing: true,
        },
    );
    assert_eq!(names(&reports), vec!["happened: Track removed"]);
    let Report::Happened(words) = reports.borrow()[0].clone() else {
        panic!("an event");
    };
    assert_eq!(
        words.body,
        "gone.flac was removed from the folder, so playback stopped."
    );
    assert!(texts(&app).is_empty());
}

#[test]
fn a_locked_keyring_is_told_once_across_folders_with_unlock_and_ends_when_it_opens() {
    let app = window();
    let reports = super::record();
    lock_keyring(&app);
    let word = crate::keystore_notices_model::keystore_word();
    let title = format!("began KeyringWaiting: True peaks are waiting for your {word}");
    assert_eq!(names(&reports), vec![title.clone()]);
    let Report::Began(_, words) = reports.borrow()[0].clone() else {
        panic!("a state");
    };
    assert!(words.unlock);
    // Another folder takes the rules' own notice down; the keyring is still closed.
    observe_event_at(
        &app,
        KeystoreNoticeEvent::FolderOpened,
        Duration::from_secs(3),
    );
    refresh_at(&app, Duration::from_secs(9));
    assert_eq!(names(&reports), vec![title.clone()]);
    assert!(app.get_keyring_waiting());
    observe_event_at(
        &app,
        KeystoreNoticeEvent::SecretOpened,
        Duration::from_secs(10),
    );
    assert_eq!(
        names(&reports),
        vec![title, "ended KeyringWaiting".to_string()]
    );
    assert!(!app.get_keyring_waiting());
    assert!(texts(&app).is_empty());
}

#[test]
fn the_keyrings_line_in_settings_has_unlock_while_the_keyring_waits() {
    let app = window();
    lock_keyring(&app);
    assert_eq!(
        app.get_keyring_waiting_line().to_string(),
        crate::keystore_notices_model::notice_text(
            truepeak_core::KeystoreNotice::WaitingForKeyring
        )
    );
    crate::ui_settings::open_settings(&app);
    let before = crate::keystore_notices::prompt_requests();
    let button = i_slint_backend_testing::ElementHandle::find_by_element_id(
        &app,
        "SettingsPage::unlock-touch",
    )
    .next()
    .expect("the Settings line offers Unlock");
    settle();
    let size = button.size();
    assert!(
        size.width >= 48.0 && size.height >= 48.0,
        "the target is {size:?}"
    );
    let corner = button.absolute_position();
    let position =
        slint::LogicalPosition::new(corner.x + size.width / 2.0, corner.y + size.height / 2.0);
    let left = slint::platform::PointerEventButton::Left;
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerPressed {
            position,
            button: left,
        });
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position,
            button: left,
        });
    assert_eq!(crate::keystore_notices::prompt_requests(), before + 1);
    observe_event_at(
        &app,
        KeystoreNoticeEvent::SecretOpened,
        Duration::from_secs(10),
    );
    assert!(app.get_keyring_waiting_line().is_empty());
}

#[test]
fn the_keyrings_unlock_is_named_when_focused() {
    let app = window();
    lock_keyring(&app);
    crate::ui_settings::open_settings(&app);
    settle();
    for _ in 0..32 {
        tap(&app, "Tab");
        if focus_label(&app) == "settings-keyring-unlock" {
            break;
        }
    }
    assert_eq!(focus_label(&app), "settings-keyring-unlock");
    assert_eq!(
        focused_accessible(&app),
        (
            i_slint_backend_testing::AccessibleRole::Button,
            Some("Unlock".to_owned()),
        )
    );
}

#[test]
fn measuring_again_lasts_until_the_rows_are_measured() {
    let app = window();
    let reports = super::record();
    observe_event_at(
        &app,
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: true,
        },
        Duration::ZERO,
    );
    observe_event_at(
        &app,
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        Duration::ZERO,
    );
    refresh_at(&app, Duration::from_secs(2));
    observe_event_at(
        &app,
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measured),
        Duration::from_secs(3),
    );
    assert_eq!(
        names(&reports),
        vec![
            "began MeasuringAgain: Measuring again",
            "ended MeasuringAgain"
        ]
    );
    assert_eq!(
        reports.borrow()[1],
        Report::Ended(LastingState::MeasuringAgain)
    );
    assert!(texts(&app).is_empty());
}

#[test]
fn a_last_track_that_could_not_be_reopened_happens_once() {
    let app = window();
    let reports = super::record();
    observe_event_at(
        &app,
        KeystoreNoticeEvent::LaunchFolderReopened,
        Duration::ZERO,
    );
    observe_event_at(&app, KeystoreNoticeEvent::FirstAlbumListed, Duration::ZERO);
    observe_event_at(
        &app,
        KeystoreNoticeEvent::TrackPicked,
        Duration::from_secs(1),
    );
    assert_eq!(
        names(&reports),
        vec!["happened: The last track couldn't be reopened"]
    );
    assert!(texts(&app).is_empty());
}

#[test]
fn an_unlock_the_person_asked_for_that_fails_is_answered_in_the_window() {
    let app = window();
    let word = crate::keystore_notices_model::keystore_word();
    // The player's own first ask: nobody waits for an answer.
    prompt_finished(&app, KeystorePromptResult::Dismissed);
    assert!(texts(&app).is_empty());
    crate::keystore_notices::unlock_pressed(&app);
    prompt_finished(&app, KeystorePromptResult::Dismissed);
    assert_eq!(texts(&app), vec![format!("Your {word} is still locked")]);
    crate::keystore_notices::unlock_pressed(&app);
    prompt_finished(
        &app,
        KeystorePromptResult::Answered(KeystoreAnswer::Unreachable),
    );
    // One pill at a time: the newer message takes the older one's place.
    let unanswered = vec![format!("Your {word} isn't answering")];
    assert_eq!(texts(&app), unanswered);
    crate::keystore_notices::unlock_pressed(&app);
    prompt_finished(
        &app,
        KeystorePromptResult::Answered(KeystoreAnswer::Opened([1_u8; 32])),
    );
    assert_eq!(
        texts(&app),
        unanswered,
        "an unlock that worked says nothing"
    );
}

/// What the controller says about the open folder's levels,
/// heard by the window.
fn levels_need_keyring(
    app: &AppWindow,
    needed: bool,
) {
    crate::ui_screen::apply_update(app, &Update::LevelsNeedKeyring(needed));
}

#[test]
fn a_folder_that_holds_its_levels_after_a_locked_keyring_waits_for_no_keyring() {
    let app = window();
    let reports = super::record();
    lock_keyring(&app);
    assert!(app.get_keyring_waiting(), "the refusing folder waits");
    // A writable folder is chosen: it opens, and the private cache sleeps.
    observe_event_at(
        &app,
        KeystoreNoticeEvent::FolderOpened,
        Duration::from_secs(3),
    );
    levels_need_keyring(&app, false);
    refresh_at(&app, Duration::from_secs(9));
    assert!(
        !app.get_keyring_waiting(),
        "Settings holds no waiting state"
    );
    assert!(app.get_keyring_waiting_line().is_empty());
    assert_eq!(names(&reports).len(), 2, "{:?}", names(&reports));
    assert_eq!(names(&reports)[1], "ended KeyringWaiting");
    // A folder that needs the keyring again is told so again.
    observe_event_at(
        &app,
        KeystoreNoticeEvent::FolderOpened,
        Duration::from_secs(10),
    );
    levels_need_keyring(&app, true);
    refresh_at(&app, Duration::from_secs(13));
    assert!(
        app.get_keyring_waiting(),
        "the locked keyring is told for the refusing folder"
    );
}

#[test]
fn a_folder_that_turns_writable_while_open_takes_the_waiting_notice_down() {
    let app = window();
    let reports = super::record();
    lock_keyring(&app);
    assert!(
        app.get_keyring_waiting(),
        "the folder waits while it needs the keyring"
    );
    levels_need_keyring(&app, false);
    assert!(!app.get_keyring_waiting(), "the line in Settings goes");
    assert!(app.get_keyring_waiting_line().is_empty());
    assert_eq!(names(&reports)[1], "ended KeyringWaiting");
}

/// The private cache starts anew while the open folder's rows are measured.
fn generation_started_anew(app: &AppWindow) {
    observe_event_at(app, KeystoreNoticeEvent::FolderOpened, Duration::ZERO);
    observe_event_at(
        app,
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: true,
        },
        Duration::ZERO,
    );
}

#[test]
fn measuring_again_does_not_come_for_the_folder_chosen_next() {
    let app = window();
    let reports = super::record();
    generation_started_anew(&app);
    observe_event_at(
        &app,
        KeystoreNoticeEvent::FolderOpened,
        Duration::from_secs(1),
    );
    crate::ui_screen::apply_update(&app, &Update::AnotherFolderOpened);
    refresh_at(&app, Duration::from_secs(9));
    assert!(names(&reports).is_empty(), "{:?}", names(&reports));
}

#[test]
fn a_shown_measuring_again_goes_with_its_folder() {
    let app = window();
    let reports = super::record();
    generation_started_anew(&app);
    refresh_at(&app, Duration::from_secs(2));
    assert_eq!(
        names(&reports),
        vec!["began MeasuringAgain: Measuring again"]
    );
    crate::ui_screen::apply_update(&app, &Update::AnotherFolderOpened);
    assert_eq!(names(&reports)[1], "ended MeasuringAgain");
}

#[test]
fn a_folder_that_holds_its_levels_measures_nothing_again_for_a_keyring() {
    let app = window();
    let reports = super::record();
    generation_started_anew(&app);
    crate::keystore_notices::set_test_clock(Duration::from_secs(1));
    levels_need_keyring(&app, false);
    refresh_at(&app, Duration::from_secs(9));
    assert!(names(&reports).is_empty(), "{:?}", names(&reports));
}
