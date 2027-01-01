//! Window tests of what a screen reader is given in the File details window (D197).
//!
//! What:
//! the tests open File details over the player with the real track list focused,
//! ask the focused element for its role and name,
//! check the group that names the window and the song it is about,
//! read the one accessible text each fact gives,
//! and check that each closing key returns the keyboard and the spoken element to the row that had it.
//! Why:
//! the dialog keeps its Close button,
//! its facts and its group,
//! and only its focused element,
//! roles and names prove
//! what a screen reader is told;
//! a name left on a drawn text beside it is not what the keyboard lands on.

use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;
use std::time::{
    Duration,
    Instant,
};

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
    ElementQuery,
};
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
};

use crate::AppWindow;
use crate::ui_host::Host;
use crate::ui_test_support::{
    RecordingHost,
    advance,
    chord,
    file_details_rows,
    focus_label,
    focused_accessible,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// Longer than any step of these tests takes on a loaded host.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;
/// The label of the dialog's Close focus stop,
/// reported to `Focus.label`.
const CLOSE_STOP_LABEL: &str = "details-close";
/// The spoken name of the dialog's Close button.
const CLOSE_SPOKEN_NAME: &str = "Close file details";
/// The name of the dialog's accessible group.
const WINDOW_NAME: &str = "File details";
/// The sample song in the fixture folder,
/// whose facts the dialog shows.
const SAMPLE_NAME: &str = "invented-matroska.mka";
/// The keyboard stop of the track list before the dialog opens.
const TRACK_LIST_LABEL: &str = "track-list";
/// The keys that close the dialog,
/// paired with the names the key helper sends for them.
const CLOSING_KEYS: [(&str, &str); 3] = [("Escape", "Escape"), ("Return", "Enter"), ("Space", " ")];
/// The width of the window every test uses.
const WINDOW_WIDTH: f32 = 1200.0;
/// The height of the window every test uses.
const WINDOW_HEIGHT: f32 = 800.0;
/// The width a window is given before its facts open.
const NARROW_WIDTH: f32 = 443.0;

/// What:
/// `sample_path` gives the path of the invented Matroska file the package ships for tests.
/// Why:
/// its real facts fill the dialog without a held drive or a fake reader,
/// and the test checks the dialog's own model against the accessible texts it draws.
fn sample_path() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixture")
        .join(SAMPLE_NAME);
}

/// What:
/// `open_file_details` opens the dialog on a file with `show_details` and waits for its rows.
/// Why:
/// the production opening path sets the name,
/// reads the facts and sets `details-open`,
/// so its focus change and accessible tree are the ones a person hears.
fn open_file_details(
    app: &AppWindow,
    host: &dyn Host,
    path: &Path,
) {
    crate::ui_file_details::show_details(app, host, SAMPLE_NAME, path);
    let end = Instant::now() + PATIENCE;
    while !app.get_details_open() || app.get_file_details().reading {
        assert!(Instant::now() < end, "the file details never opened");
        crate::ui_file_details::deliver(app);
        std::thread::yield_now();
    }
    advance(32);
    settle();
}

/// What:
/// `song_window` builds a window with the library loaded and a song path,
/// without opening the dialog.
/// Why:
/// every test starts from the player page where the track menu asks for File details.
fn song_window() -> (AppWindow, std::rc::Rc<RecordingHost>) {
    let (app, host) = fresh_window_at(WINDOW_WIDTH, WINDOW_HEIGHT);
    load_library(&app);
    advance(64);
    return (app, host);
}

/// What:
/// `focus_track_list` puts the keyboard on the track list and moves its ring onto a row.
/// Why:
/// the dialog must give the keyboard and the spoken row back to the track list,
/// not to the window's key scope.
fn focus_track_list(app: &AppWindow) {
    chord(app, &["Alt"], "2");
    advance(64);
    tap(app, "Down");
    advance(64);
}

/// What:
/// `file_details_group` finds the accessible group named `File details`.
/// Why:
/// the focused Close button lives inside it,
/// and its description carries the song the facts are about.
fn file_details_group(app: &AppWindow) -> ElementHandle {
    return ElementQuery::from_root(app)
        .match_descendants()
        .match_accessible_role(AccessibleRole::Groupbox)
        .match_accessible_label(WINDOW_NAME)
        .find_first()
        .expect("the File details group");
}

/// What:
/// `expected_fact_texts` builds the texts a screen reader should find inside the dialog's group from the dialog's
/// own row model.
/// Why:
/// each fact is one text,
/// with its label and value together,
/// so a test comparing the whole set catches a loose label or value left beside it.
fn expected_fact_texts(app: &AppWindow) -> Vec<String> {
    let rows = file_details_rows(app);
    let mut expected: Vec<String> = Vec::new();
    for row in rows {
        // The group's description names the file, so the drawn file-name line adds no text of its own.
        if row.heading.is_empty()
            && row.cells.row_count() == 0
            && row.label.is_empty()
            && row.value.as_str() == SAMPLE_NAME
        {
            continue;
        }
        if row.cells.row_count() > 0 {
            for index in 0..row.cells.row_count() {
                let Some(cell) = row.cells.row_data(index) else {
                    continue;
                };
                if cell.label.is_empty() && cell.value.is_empty() {
                    continue;
                }
                let text: String = if cell.label.is_empty() {
                    cell.value.to_string()
                } else if cell.value.is_empty() {
                    cell.label.to_string()
                } else {
                    format!("{}, {}", cell.label, cell.value)
                };
                expected.push(text);
            }
            continue;
        }
        if !row.heading.is_empty() {
            expected.push(row.heading.to_string());
            continue;
        }
        if row.label.is_empty() && row.value.is_empty() {
            continue;
        }
        let text: String = if row.label.is_empty() {
            row.value.to_string()
        } else if row.value.is_empty() {
            row.label.to_string()
        } else {
            format!("{}, {}", row.label, row.value)
        };
        expected.push(text);
    }
    expected.sort();
    return expected;
}

/// What:
/// `actual_fact_texts` lists every accessible text inside the dialog's group.
/// Why:
/// the drawn inner texts are hidden from assistive technology,
/// so the list must equal the combined facts exactly.
fn actual_fact_texts(group: &ElementHandle) -> Vec<String> {
    let mut actual: Vec<String> = Vec::new();
    for element in group
        .query_descendants()
        .match_accessible_role(AccessibleRole::Text)
        .find_all()
    {
        let text: String = element.accessible_label().unwrap_or_default().to_string();
        actual.push(text);
    }
    actual.sort();
    return actual;
}

/// What:
/// `open_on_sample` opens File details on the sample fixture after focusing the track list,
/// and returns the label and spoken element the dialog replaced.
/// Why:
/// each closing test needs the same starting point.
fn open_on_sample(
    app: &AppWindow,
    host: &dyn Host,
) -> (String, (AccessibleRole, Option<String>)) {
    focus_track_list(app);
    let before_label: String = focus_label(app);
    let before_spoken = focused_accessible(app);
    let path = sample_path();
    open_file_details(app, host, &path);
    return (before_label, before_spoken);
}

/// What:
/// `opening_file_details_focuses_close_in_the_named_group_with_the_song_and_closing_gives_the_keyboard_back` opens
/// the dialog over the track list,
/// asks the focused element and the group for their answers,
/// and closes with Escape.
/// Why:
/// before this the dialog left the keyboard on the list behind it and the focused element was the list row;
/// the focused element must be the Close button inside the named group,
/// and closing must return the same row and spoken element.
#[test]
fn opening_file_details_focuses_close_in_the_named_group_with_the_song_and_closing_gives_the_keyboard_back()
 {
    let (app, host) = song_window();
    let (before_label, before_spoken) = open_on_sample(&app, host.as_ref());
    assert_eq!(before_label, TRACK_LIST_LABEL);
    let details = app.get_file_details();
    assert_eq!(details.name, SAMPLE_NAME);
    assert_eq!(
        focus_label(&app),
        CLOSE_STOP_LABEL,
        "Close holds the keyboard while File details is open"
    );
    let (focused_role, focused_name) = focused_accessible(&app);
    assert_eq!(focused_role, AccessibleRole::Button);
    assert_eq!(
        focused_name.as_deref(),
        Some(CLOSE_SPOKEN_NAME),
        "the focused element is the Close button"
    );
    let group = file_details_group(&app);
    assert_eq!(
        group.accessible_label().as_deref(),
        Some(WINDOW_NAME),
        "the group names the window"
    );
    assert_eq!(
        group.accessible_description().as_deref(),
        Some(details.name.as_str()),
        "the group describes the song it is about"
    );
    assert!(
        group
            .query_descendants()
            .match_accessible_label(CLOSE_SPOKEN_NAME)
            .find_first()
            .is_some(),
        "the focused Close button is inside the group"
    );
    // Tab must not reach the player behind the dialog.
    tap(&app, "Tab");
    settle();
    assert_eq!(
        focus_label(&app),
        CLOSE_STOP_LABEL,
        "Tab leaves the keyboard on Close"
    );
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::Button, Some(CLOSE_SPOKEN_NAME.to_owned())),
        "the focused element stays Close"
    );
    tap(&app, "Escape");
    advance(32);
    settle();
    assert!(!app.get_details_open(), "Escape closes File details");
    assert_eq!(
        focus_label(&app),
        before_label,
        "the track list holds the keyboard again"
    );
    assert_eq!(
        focused_accessible(&app),
        before_spoken,
        "the track row that had the keyboard before is spoken again"
    );
}

/// What:
/// `escape_return_and_space_each_close_file_details_and_give_the_keyboard_back` opens the dialog afresh for each
/// closing key and checks where the keyboard and the spoken element return.
/// Why:
/// the keys must keep closing the dialog,
/// and each must restore the element that had the keyboard before.
#[test]
fn escape_return_and_space_each_close_file_details_and_give_the_keyboard_back() {
    for (name, key) in CLOSING_KEYS {
        let (app, host) = song_window();
        let (before_label, before_spoken) = open_on_sample(&app, host.as_ref());
        tap(&app, key);
        advance(32);
        settle();
        assert!(!app.get_details_open(), "{name} closes File details");
        assert_eq!(
            focus_label(&app),
            before_label,
            "{name} returns the keyboard"
        );
        assert_eq!(
            focused_accessible(&app),
            before_spoken,
            "{name} returns the spoken element"
        );
    }
}

/// What:
/// `each_fact_in_the_file_details_window_is_one_accessible_text` opens the dialog on the shipped Matroska fixture
/// and compares the accessible texts inside its group with the combined facts of its own row model.
/// Why:
/// a screen reader's own keys go through each fact as one text such as `Format, FLAC in Matroska, 16-bit`,
/// never as separate label and value texts.
#[test]
fn each_fact_in_the_file_details_window_is_one_accessible_text() {
    let (app, host) = fresh_window_at(NARROW_WIDTH, WINDOW_HEIGHT);
    load_library(&app);
    advance(64);
    let path = sample_path();
    open_file_details(&app, host.as_ref(), &path);
    let group = file_details_group(&app);
    let expected = expected_fact_texts(&app);
    let actual = actual_fact_texts(&group);
    assert!(
        expected.iter().any(|text| return text.contains("Format, ")),
        "the fixture has a Format fact: {expected:?}"
    );
    assert_eq!(
        actual, expected,
        "every fact is one accessible text with its label and value together"
    );
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for text in &actual {
        *counts.entry(text.clone()).or_insert(0) += 1;
    }
    assert!(
        counts.values().all(|count| return *count == 1),
        "no fact text appears twice: {counts:?}"
    );
}

/// What:
/// `a_lying_fold_keeps_the_keyboard_close_target_and_spoken_facts_unchanged` puts a made-up lying fold across the
/// dialog and checks the focused Close button,
/// its at-least 48 px target off the band,
/// Tab and the spoken facts.
/// Why:
/// the one card carries the fold strip on its rows,
/// so the keyboard and what a screen reader hears must not change.
#[test]
fn a_lying_fold_keeps_the_keyboard_close_target_and_spoken_facts_unchanged() {
    const FOLD_WINDOW_HEIGHT: f32 = 1200.0;
    let (app, host) = fresh_window_at(NARROW_WIDTH, FOLD_WINDOW_HEIGHT);
    load_library(&app);
    advance(64);
    let path = sample_path();
    open_file_details(&app, host.as_ref(), &path);
    let before_label = focus_label(&app);
    let before_spoken = focused_accessible(&app);
    let expected = expected_fact_texts(&app);
    let header = ElementHandle::find_by_element_id(&app, "FileDetailsDialog::header")
        .next()
        .expect("the File details header");
    let centre = header.absolute_position().y + header.size().height / 2.0;
    let fold = music_player::fold::FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: 0.0,
            top: centre - 20.0,
            right: NARROW_WIDTH,
            bottom: centre + 20.0,
        },
        orientation: music_player::fold::FoldOrientation::Lying,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
    let band = music_player::fold::lying_band(&fold, NARROW_WIDTH, FOLD_WINDOW_HEIGHT)
        .expect("the lying fold crosses the window");
    crate::ui_fold::apply_answer(&app, &fold);
    settle();
    advance(200);
    assert_eq!(focus_label(&app), before_label, "Close keeps the keyboard");
    assert_eq!(
        focused_accessible(&app),
        before_spoken,
        "Close is still spoken"
    );
    for id in [
        "FileDetailsDialog::close-touch",
        "FileDetailsDialog::close-stop",
    ] {
        let element = ElementHandle::find_by_element_id(&app, id)
            .next()
            .expect("the Close target");
        let position = element.absolute_position();
        let size = element.size();
        assert!(
            size.width >= 48.0 && size.height >= 48.0,
            "{id} is {} by {} px",
            size.width,
            size.height
        );
        let top = position.y;
        let bottom = position.y + size.height;
        assert!(
            !(bottom > band.0 + 0.5 && top < band.1 - 0.5),
            "{id} at y {top}..{bottom} sits on the lying fold band {band:?}"
        );
    }
    let group = file_details_group(&app);
    assert_eq!(
        actual_fact_texts(&group),
        expected,
        "a screen reader hears every fact once across the fold"
    );
    tap(&app, "Tab");
    settle();
    assert_eq!(focus_label(&app), before_label, "Tab stays on Close");
}

/// What:
/// `a_click_outside_closes_file_details_and_returns_the_keyboard` checks the pointer dismissal path restores focus too.
/// Why:
/// the TouchArea backdrop calls dismiss without a key,
/// and the element that had the keyboard must still get it back.
#[test]
fn a_click_outside_closes_file_details_and_returns_the_keyboard() {
    let (app, host) = song_window();
    let (before_label, before_spoken) = open_on_sample(&app, host.as_ref());
    let position = LogicalPosition::new(16.0, 16.0);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    advance(32);
    settle();
    assert!(
        !app.get_details_open(),
        "a click outside the card closes File details"
    );
    assert_eq!(focus_label(&app), before_label, "the keyboard returns");
    assert_eq!(
        focused_accessible(&app),
        before_spoken,
        "the spoken element returns"
    );
}
