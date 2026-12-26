//! Window test of the template editor's wording for a field the example track has no value for (D137).
//! What:
//! the test opens Settings on a library whose tracks have not been measured,
//! opens the Track rows editor and reads the value line of every field row.
//! Why:
//! D137 replaces "No value yet",
//! which read as a value still loading,
//! with "None for this track",
//! and only a drawn window shows which of the two the field list actually paints.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use i_slint_backend_testing::ElementHandle;

use crate::ui_test_support::{
    fresh_window_at,
    load_library,
    settle,
};

/// What:
/// `WINDOW_WIDTH_PX` is the single-form width,
/// where a tap on a template row opens the editor page.
/// Why:
/// the field list is drawn on Settings' own page in this form,
/// so the page has to be opened the way a person opens it.
const WINDOW_WIDTH_PX: f32 = 443.0;

/// What:
/// `WINDOW_HEIGHT_PX` is tall enough for the whole Settings list and the editor page.
const WINDOW_HEIGHT_PX: f32 = 900.0;

/// What:
/// `EMPTY_FIELD_WORDS` is what D137 makes a field with no value for the example track read.
const EMPTY_FIELD_WORDS: &str = "None for this track";

/// What:
/// `SUPERSEDED_EMPTY_FIELD_WORDS` is the wording D137 replaced,
/// which must not be drawn any more.
const SUPERSEDED_EMPTY_FIELD_WORDS: &str = "No value yet";

/// What:
/// `drawn_texts` lists the text of every element in the window.
/// Why:
/// the field rows draw their value in a Text with no id,
/// so the test reads all the drawn texts and counts the wordings.
fn drawn_texts(app: &crate::AppWindow) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    for element in ElementHandle::find_by_element_type_name(app, "Text").collect::<Vec<_>>() {
        if let Some(label) = element.accessible_label() {
            texts.push(label.to_string());
        }
    }
    return texts;
}

/// What:
/// `open_track_rows_editor` opens Settings and then the first template's editor,
/// as a person does with a tap.
fn open_track_rows_editor() -> crate::AppWindow {
    let (app, _host) = fresh_window_at(WINDOW_WIDTH_PX, WINDOW_HEIGHT_PX);
    load_library(&app);
    crate::ui_settings::open_settings(&app);
    settle();
    let rows: Vec<ElementHandle> =
        ElementHandle::find_by_element_id(&app, "SettingsPage::row-touch").collect();
    assert!(
        !rows.is_empty(),
        "the Settings list draws its template rows"
    );
    rows[0].invoke_accessible_default_action();
    settle();
    return app;
}

/// D137:
/// a field whose example track has no value reads "None for this track",
/// and the old wording is gone.
#[test]
fn a_field_without_a_value_reads_none_for_this_track() {
    let app = open_track_rows_editor();
    let texts = drawn_texts(&app);
    let empty = texts
        .iter()
        .filter(|text| return text.as_str() == EMPTY_FIELD_WORDS)
        .count();
    let superseded = texts
        .iter()
        .filter(|text| return text.as_str() == SUPERSEDED_EMPTY_FIELD_WORDS)
        .count();
    assert!(
        empty > 0,
        "the unmeasured fields say {EMPTY_FIELD_WORDS:?}; drawn texts: {texts:?}"
    );
    assert_eq!(superseded, 0, "the superseded wording is not drawn");
}

/// D137:
/// a field whose example track does have a value shows that value,
/// not the empty wording.
#[test]
fn a_field_with_a_value_keeps_its_value() {
    let app = open_track_rows_editor();
    let texts = drawn_texts(&app);
    assert!(
        texts.iter().any(|text| return text == "Abba"),
        "the Folder field shows its value; drawn texts: {texts:?}"
    );
    assert!(
        texts.iter().any(|text| return text == "01 Waterloo"),
        "the Title field shows its value"
    );
}
