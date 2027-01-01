//! Window tests of what a screen reader is told when a search finds nothing.
//!
//! The query field keeps the keyboard while a person types,
//! so the message under it is said only when it is a live region.

use i_slint_backend_testing::{
    AccessibleLiveness,
    ElementHandle,
};
use music_player::keymap::ShortcutAction;

use crate::AppWindow;
use crate::ui_search_model::SearchView;
use crate::ui_test_shortcuts::press;
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    settle,
};

/// What:
/// `show_message` gives the Search page no result,
/// the words `title` in their place and `query` in the field.
/// Why:
/// the Search service answers on a worker thread;
/// the test needs its message at once.
fn show_message(
    app: &AppWindow,
    query: &str,
    title: &str,
) {
    let view = SearchView {
        rows: Vec::new(),
        results: Vec::new(),
        status_title: title.to_owned(),
        status_detail: String::new(),
    };
    app.set_search_query(query.into());
    crate::ui_search_apply::show_view(app, view, query, false);
    settle();
    advance(200);
}

/// What:
/// `message` returns the one headline the Search page shows in place of results.
/// Why:
/// both halves of the test ask the same element what a screen reader is given.
fn message(app: &AppWindow) -> ElementHandle {
    let mut found: Vec<ElementHandle> =
        ElementHandle::find_by_element_id(app, "SearchPage::status-title-text").collect();
    assert_eq!(found.len(), 1, "one headline is shown");
    return found.remove(0);
}

/// What:
/// `a_search_that_finds_nothing_says_so_while_the_field_keeps_the_keyboard` opens Search in both layouts,
/// asks the headline of the empty field,
/// and then the one of a word that no name has.
/// Why:
/// Orca said nothing when "No results" came up on 2026-12-28.
/// The invitation of the empty field stays silent,
/// because the name of the field has just said the same.
#[test]
fn a_search_that_finds_nothing_says_so_while_the_field_keeps_the_keyboard() {
    for width in [443.0, 850.0] {
        let (app, _host) = fresh_window_at(width, 900.0);
        press(&app, ShortcutAction::Search);
        advance(32);
        crate::ui_search_apply::install_rows_model(&app);
        show_message(&app, "", "Search your music");
        assert_ne!(
            message(&app).accessible_live_region(),
            Some(AccessibleLiveness::Polite),
            "the invitation of the empty field is not announced at {width}"
        );
        show_message(&app, "zebra", "No results for zebra");
        let nothing_found = message(&app);
        assert_eq!(
            nothing_found.accessible_label().as_deref(),
            Some("No results for zebra"),
            "at {width}"
        );
        assert_eq!(
            nothing_found.accessible_live_region(),
            Some(AccessibleLiveness::Polite),
            "the message is announced when it comes at {width}"
        );
        assert_eq!(
            focus_label(&app),
            "search-field",
            "the field keeps the keyboard at {width}"
        );
    }
}
