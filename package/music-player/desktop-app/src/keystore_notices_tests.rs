//! Tests that drive each broken-keystore notice through the shared decider with a test clock.
//!
//! What:
//! the pure tests feed `AppKeystoreNotices` events at chosen elapsed times and check each notice
//! shows at its delay and goes on its gone event;
//! the window tests drive the same paths through `apply_update`,
//! the overlay and Settings,
//! and count the system prompt requests of the Unlock path.
//! Why:
//! the design timed two notices at two seconds,
//! made one show once per launch and one go on a track pick,
//! and requires the system prompt to be asked once per launch and never again automatically after a dismissal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deno test file for keystore_notices.ts
//! ```

/// Imports everything the notice model exposes.
use crate::keystore_notices_model::{
    AppKeystoreNotices,
    keystore_word,
    notice_text,
    screen_rows,
    settings_notice_text,
};
/// Imports the software-rendered window and its element box helper for pixel and geometry checks.
use crate::ui_render_support::{
    Rendered,
    box_of,
};
/// Imports the screen state and measure type used to classify rows.
use crate::ui_screen_view::ScreenState;
/// Imports the window and update helpers of the window tests.
use crate::ui_test_support::{
    focus_label,
    fresh_window_at,
    tap,
};
/// Imports the testing backend element handle used to find overlay elements by id.
use i_slint_backend_testing::ElementHandle;
/// Imports the update message type the window tests apply.
use music_player::command::Update;
use music_player::track_measure::TrackMeasure;
/// Imports the pointer and window event types the rendered test dispatches.
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
/// Imports the handle and position types the rendered test needs.
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
};
/// Imports the shared cell and counted pointer types the action callback records into.
use std::cell::Cell;
use std::rc::Rc;
/// Imports the duration type the test clock supplies.
use std::time::Duration;
/// Imports the shared decider types the tests drive.
use truepeak_core::{
    KeystoreAnswer,
    KeystoreNotice,
    KeystoreNoticeEvent,
    KeystoreScreenRows,
};

/// The zero duration every fixture starts from.
const ZERO: Duration = Duration::ZERO;

/// Build the waiting state at time zero:
/// a folder opened,
/// the keystore needs the person,
/// rows wait.
/// Why:
/// every waiting-notice test starts from those three facts and varies only the next event or time.
fn waiting_at_zero() -> AppKeystoreNotices {
    let mut notices = AppKeystoreNotices::new();
    notices.observe(KeystoreNoticeEvent::FolderOpened, ZERO);
    notices.observe(
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou),
        ZERO,
    );
    notices.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
        ZERO,
    );
    return notices;
}

/// Build a screen state with one track on its selected page,
/// no measure,
/// and no unplayable mark.
/// Why:
/// the row-classification tests vary only whether the store is open and whether a measure exists.
fn one_screen_row() -> ScreenState {
    let mut state = ScreenState {
        paths: vec![std::path::PathBuf::from("/music/album/one.flac")].into(),
        ..ScreenState::default()
    };
    state.set_names(vec!["album/one.flac".to_string()]);
    return state;
}

#[test]
fn waiting_notice_shows_at_two_seconds_and_goes_when_the_secret_opens() {
    let mut notices = waiting_at_zero();
    let before = Duration::from_millis(1_999);
    assert!(
        !notices.decide(before).waiting_for_keyring,
        "the waiting notice stays hidden before two seconds"
    );
    let at = Duration::from_secs(2);
    assert!(
        notices.decide(at).waiting_for_keyring,
        "the waiting notice shows at two seconds"
    );
    let gone = notices.observe(KeystoreNoticeEvent::SecretOpened, at);
    assert!(
        !gone.waiting_for_keyring,
        "opening the secret clears the waiting notice"
    );
}

#[test]
fn waiting_notice_goes_when_a_lock_or_keystore_opens_and_when_another_folder_opens() {
    let at = Duration::from_secs(2);
    for gone_event in [
        KeystoreNoticeEvent::LockOpened,
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::Opened([9_u8; 32])),
    ] {
        let mut notices = waiting_at_zero();
        assert!(notices.decide(at).waiting_for_keyring);
        assert!(
            !notices.observe(gone_event, at).waiting_for_keyring,
            "the waiting notice goes on {gone_event:?}"
        );
    }
    let mut notices = waiting_at_zero();
    assert!(notices.decide(at).waiting_for_keyring);
    let second_folder = Duration::from_secs(3);
    assert!(
        !notices
            .observe(KeystoreNoticeEvent::FolderOpened, second_folder)
            .waiting_for_keyring,
        "another folder clears the waiting notice at once"
    );
    assert!(
        !notices
            .decide(second_folder + Duration::from_millis(1_999))
            .waiting_for_keyring,
        "the new folder keeps the notice hidden before its own two seconds"
    );
    assert!(
        notices
            .decide(second_folder + Duration::from_secs(2))
            .waiting_for_keyring,
        "the new folder shows the notice after its own two seconds"
    );
}

#[test]
fn ask_is_granted_once_and_a_dismissed_prompt_forbids_another_automatic_ask() {
    let mut notices = AppKeystoreNotices::new();
    notices.observe(KeystoreNoticeEvent::FolderOpened, ZERO);
    notices.observe(
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou),
        ZERO,
    );
    assert!(
        notices
            .observe(
                KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
                ZERO,
            )
            .may_ask_unlock,
        "the first waiting state grants the system prompt once"
    );
    assert!(
        !notices.decide(Duration::from_millis(1)).may_ask_unlock,
        "the permission is consumed by the first grant"
    );
    let mut dismissed = AppKeystoreNotices::new();
    dismissed.observe(KeystoreNoticeEvent::FolderOpened, ZERO);
    dismissed.observe(
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou),
        ZERO,
    );
    dismissed.observe(KeystoreNoticeEvent::PromptDismissed, ZERO);
    assert!(
        !dismissed
            .observe(
                KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
                ZERO,
            )
            .may_ask_unlock,
        "a dismissed prompt forbids another automatic ask this launch"
    );
    let later = Duration::from_secs(5);
    dismissed.observe(KeystoreNoticeEvent::FolderOpened, later);
    assert!(
        !dismissed
            .observe(
                KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Waiting),
                later,
            )
            .may_ask_unlock,
        "a later folder asks nothing automatically after a dismissal"
    );
}

#[test]
fn measuring_again_notice_shows_at_two_seconds_and_goes_when_rows_are_measured() {
    let mut notices = AppKeystoreNotices::new();
    notices.observe(
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: true,
        },
        ZERO,
    );
    notices.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        ZERO,
    );
    assert!(
        !notices.decide(Duration::from_millis(1_999)).measuring_again,
        "the measuring-again notice stays hidden before two seconds"
    );
    let at = Duration::from_secs(2);
    assert!(
        notices.decide(at).measuring_again,
        "the measuring-again notice shows at two seconds"
    );
    assert!(
        !notices
            .observe(
                KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measured),
                at,
            )
            .measuring_again,
        "measured rows clear the measuring-again notice"
    );
    let later = Duration::from_secs(10);
    notices.observe(
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: true,
        },
        later,
    );
    notices.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        later,
    );
    assert!(
        !notices
            .decide(later + Duration::from_secs(2))
            .measuring_again,
        "the measuring-again notice shows only once per launch"
    );
}

#[test]
fn measuring_again_needs_an_older_generation() {
    let mut notices = AppKeystoreNotices::new();
    notices.observe(
        KeystoreNoticeEvent::NewGenerationStarted {
            older_exists: false,
        },
        ZERO,
    );
    notices.observe(
        KeystoreNoticeEvent::RowsChanged(KeystoreScreenRows::Measuring),
        ZERO,
    );
    assert!(
        !notices.decide(Duration::from_secs(2)).measuring_again,
        "a first generation starts no measuring-again notice"
    );
}

#[test]
fn last_track_line_shows_on_launch_reopen_and_goes_on_track_pick() {
    let mut notices = AppKeystoreNotices::new();
    notices.observe(KeystoreNoticeEvent::LaunchFolderReopened, ZERO);
    assert!(
        notices
            .observe(KeystoreNoticeEvent::FirstAlbumListed, ZERO)
            .last_track_not_reopened,
        "the launch's reopened folder that listed its first album unopened shows the line"
    );
    assert!(
        !notices
            .observe(KeystoreNoticeEvent::TrackPicked, ZERO)
            .last_track_not_reopened,
        "picking a track clears the line"
    );
    let mut plain_open = AppKeystoreNotices::new();
    plain_open.observe(KeystoreNoticeEvent::FolderOpened, ZERO);
    assert!(
        !plain_open
            .observe(KeystoreNoticeEvent::FirstAlbumListed, ZERO)
            .last_track_not_reopened,
        "a folder opened later shows no launch line"
    );
    let mut opened = AppKeystoreNotices::new();
    opened.observe(KeystoreNoticeEvent::LaunchFolderReopened, ZERO);
    opened.observe(KeystoreNoticeEvent::LockOpened, ZERO);
    assert!(
        !opened
            .observe(KeystoreNoticeEvent::FirstAlbumListed, ZERO)
            .last_track_not_reopened,
        "a folder whose lock opened before the first album shows no line"
    );
}

#[test]
fn no_keyring_notice_shows_in_settings_only_and_goes_when_a_keystore_answers() {
    let mut notices = AppKeystoreNotices::new();
    let decision = notices.observe(
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::Unreachable),
        ZERO,
    );
    assert!(
        decision.no_keyring,
        "an unreachable keystore shows the line"
    );
    assert!(
        settings_notice_text(decision).starts_with("No "),
        "the no-keyring line is worded for Settings"
    );
    let answered = notices.observe(
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou),
        ZERO,
    );
    assert!(
        !answered.no_keyring && settings_notice_text(answered).is_empty(),
        "a keystore answer clears the no-keyring line"
    );
    let again = notices.observe(
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::Unreachable),
        Duration::from_secs(1),
    );
    assert!(
        !again.no_keyring,
        "a later unreachable answer does not bring the line back"
    );
}

#[test]
fn screen_rows_classify_waiting_measuring_measured_and_unplayable() {
    let mut state = one_screen_row();
    assert_eq!(
        screen_rows(&state, false),
        KeystoreScreenRows::Waiting,
        "missing peaks with the store closed are waiting rows"
    );
    assert_eq!(
        screen_rows(&state, true),
        KeystoreScreenRows::Measuring,
        "missing peaks with the store open are measuring rows"
    );
    let path = state.paths[0].clone();
    state.measures.insert(
        &path,
        TrackMeasure {
            duration_secs: Some(120.0),
            peak_dbtp: Some(-1.0),
            peak_exact: true,
        },
    );
    assert_eq!(
        screen_rows(&state, true),
        KeystoreScreenRows::Measured,
        "an exact peak marks the row measured"
    );
    let mut unplayable = one_screen_row();
    let unplayable_path = unplayable.paths[0].clone();
    unplayable.unplayable.insert(unplayable_path);
    assert_eq!(
        screen_rows(&unplayable, true),
        KeystoreScreenRows::Measured,
        "an unplayable row is not waiting or measuring"
    );
}

#[test]
fn notice_wording_uses_the_platform_keystore_word_and_the_design_sentences() {
    let word = keystore_word();
    assert_eq!(
        notice_text(KeystoreNotice::WaitingForKeyring),
        format!("True peaks here are waiting for your {word}")
    );
    assert_eq!(
        notice_text(KeystoreNotice::MeasuringAgain),
        format!(
            "Measuring again: your {word} isn't answering, so earlier results can't be read yet"
        )
    );
    assert_eq!(
        notice_text(KeystoreNotice::LastTrackNotReopened),
        "The last track couldn't be reopened"
    );
    let no_keyring = notice_text(KeystoreNotice::NoKeyring);
    assert!(
        no_keyring.contains("protected only by your music files' sizes and times"),
        "the Settings line keeps the design's explanation; got {no_keyring:?}"
    );
}

#[test]
fn the_window_holds_waiting_from_two_seconds_asks_once_and_unlock_asks_again() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::keystore_notices::set_prompt_record_only();
    crate::keystore_notices::set_test_clock(Duration::ZERO);
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::FolderOpened,
        Duration::ZERO,
    );
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou),
        Duration::ZERO,
    );
    crate::ui_screen::apply_update(
        &app,
        &Update::Library(vec![std::path::PathBuf::from("/music/album/one.flac")].into()),
    );
    crate::ui_screen::apply_update(
        &app,
        &Update::Queue(vec!["album/one.flac".to_string()].into()),
    );
    crate::keystore_notices::set_test_clock(Duration::ZERO);
    crate::keystore_notices::refresh_at(&app, Duration::ZERO);
    assert_eq!(
        crate::keystore_notices::prompt_requests(),
        1,
        "the decider's permission asks the system prompt once"
    );
    crate::keystore_notices::refresh_at(&app, Duration::from_millis(1_999));
    assert!(
        !app.get_keyring_waiting(),
        "nothing is told before two seconds"
    );
    crate::keystore_notices::refresh_at(&app, Duration::from_secs(2));
    assert!(app.get_keyring_waiting(), "the state holds at two seconds");
    assert_eq!(
        app.get_feedback_items().iter().count(),
        0,
        "the window draws no message"
    );
    assert_eq!(
        crate::keystore_notices::prompt_requests(),
        1,
        "later ticks do not ask the system prompt again"
    );
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::PromptDismissed,
        Duration::from_secs(3),
    );
    crate::keystore_notices::set_test_clock(Duration::from_secs(3));
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::FolderOpened,
        Duration::from_secs(3),
    );
    crate::keystore_notices::refresh_at(&app, Duration::from_secs(5));
    assert_eq!(
        crate::keystore_notices::prompt_requests(),
        1,
        "a dismissed prompt forbids another automatic ask this launch"
    );
    crate::keystore_notices::unlock_pressed(&app);
    assert_eq!(
        crate::keystore_notices::prompt_requests(),
        2,
        "the Unlock button asks the system prompt once when pressed"
    );
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::Opened([5_u8; 32])),
        Duration::from_secs(5),
    );
    assert!(
        !app.get_keyring_waiting(),
        "the state ends when the keystore opens"
    );
}

#[test]
fn the_window_shows_the_settings_line_only_in_settings_and_clears_it_on_an_answer() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::keystore_notices::set_test_clock(Duration::ZERO);
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::Unreachable),
        Duration::ZERO,
    );
    crate::ui_settings::open_settings(&app);
    let line = app.get_keystore_notice().to_string();
    assert_eq!(
        line,
        notice_text(KeystoreNotice::NoKeyring),
        "Settings shows the no-keystore line"
    );
    assert!(
        app.get_feedback_items()
            .iter()
            .all(|item| return item.text.as_str() != line),
        "the no-keystore line is not in the overlay"
    );
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou),
        Duration::from_secs(1),
    );
    assert!(
        app.get_keystore_notice().is_empty(),
        "a keystore answer clears the Settings line"
    );
}

#[test]
fn a_message_action_button_has_a_48px_hit_area_and_shows_hover_pressed_and_keyboard_focus() {
    let rendered = Rendered::new(443, 900);
    crate::ui_overlays::show_undo(
        &rendered.app,
        "Moved one.flac to trash",
        std::path::PathBuf::from("/music/one.flac"),
    );
    rendered.wait(300);
    let target = ElementHandle::find_by_element_id(&rendered.app, "FeedbackOverlay::action-target")
        .next()
        .expect("the action action target should show");
    let touch = ElementHandle::find_by_element_id(&rendered.app, "FeedbackOverlay::action-touch")
        .next()
        .expect("the action touch area should show");
    let (x, y, width, height) = box_of(&target);
    let (touch_x, touch_y, touch_width, touch_height) = box_of(&touch);
    println!("action-target hit area: {width} x {height}");
    assert!(
        width >= 48.0 && height >= 48.0,
        "the action target is {width} x {height}, below 48 x 48"
    );
    assert_eq!(
        (touch_x, touch_y, touch_width, touch_height),
        (x, y, width, height),
        "the touch area is the whole action target"
    );
    let hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let action_hits = Rc::clone(&hits);
    rendered.app.on_feedback_action(move |id| {
        if id.as_str().starts_with("undo-") {
            action_hits.set(action_hits.get() + 1);
        }
    });
    rendered.move_pointer_to(1.0, 1.0);
    rendered.wait(200);
    let baseline = rendered.frame();
    rendered.move_pointer_to(x + width / 2.0, y + height / 2.0);
    let hovered = rendered.frame();
    assert!(
        baseline.differing_box(&hovered).is_some(),
        "hovering the action button changes its pixels"
    );
    let center = LogicalPosition::new(x + width / 2.0, y + height / 2.0);
    rendered
        .app
        .window()
        .dispatch_event(WindowEvent::PointerPressed {
            position: center,
            button: PointerEventButton::Left,
        });
    rendered.wait(160);
    let pressed = rendered.frame();
    assert!(
        hovered.differing_box(&pressed).is_some(),
        "pressing the action button changes its hovered pixels"
    );
    rendered
        .app
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: center,
            button: PointerEventButton::Left,
        });
    rendered.wait(160);
    assert_eq!(
        hits.get(),
        1,
        "clicking the action button activates it once"
    );
    rendered.move_pointer_to(1.0, 1.0);
    rendered.wait(200);
    hits.set(0);
    let mut reached = false;
    for _ in 0..30 {
        tap(&rendered.app, "Tab");
        rendered.wait(16);
        if focus_label(&rendered.app) == "feedback-action" {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab reaches the action button");
    let (ring_on, ring_off) = rendered.ring_frames();
    assert!(
        ring_on.differing_box(&ring_off).is_some(),
        "keyboard focus draws the visible focus ring on the action button"
    );
    tap(&rendered.app, "Enter");
    rendered.wait(50);
    assert_eq!(hits.get(), 1, "Enter activates the action button once");
}

/// What:
///     `a_cached_measure_without_an_exact_peak_counts_as_waiting` applies the `CachedMeasures` that a locked page lookup
///     delivers for its visible rows and checks the notice decision treats those rows as waiting.
/// Why:
///     The page lookup now delivers visible-row measures through `CachedMeasures`;
///     the row classification must read that update and count non-exact rows as waiting for the waiting notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("cached measures without exact peaks leave rows waiting", () => { ... });
/// ```
#[test]
fn a_cached_measure_without_an_exact_peak_counts_as_waiting() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::keystore_notices::set_test_clock(Duration::ZERO);
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::FolderOpened,
        Duration::ZERO,
    );
    crate::keystore_notices::observe_event_at(
        &app,
        KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou),
        Duration::ZERO,
    );
    let path = std::path::PathBuf::from("/music/album/one.flac");
    crate::ui_screen::apply_update(&app, &Update::Library(vec![path.clone()].into()));
    crate::ui_screen::apply_update(
        &app,
        &Update::Queue(vec!["album/one.flac".to_string()].into()),
    );
    // What:     Apply the default measure a page lookup delivers when it has no decision for the row.
    // Why:      The measure carries no exact peak, which must keep the row classified as waiting.
    crate::ui_screen::apply_update(
        &app,
        &Update::CachedMeasures(vec![(path, TrackMeasure::default())]),
    );
    crate::keystore_notices::set_test_clock(Duration::ZERO);
    crate::keystore_notices::refresh_at(&app, Duration::ZERO);
    crate::keystore_notices::refresh_at(&app, Duration::from_secs(2));
    assert!(
        app.get_keyring_waiting(),
        "rows whose cached measure has no exact peak count as waiting"
    );
}
