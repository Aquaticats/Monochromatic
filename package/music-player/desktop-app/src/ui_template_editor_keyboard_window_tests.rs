//! Window tests of the keyboard staying in the template editor while its lists change under it.
//!
//! An element that goes away while it holds the keyboard leaves the window with no focused element,
//! and then Escape and every shortcut are dead until a click.

use i_slint_backend_testing::{
    AccessibleLiveness,
    ElementHandle,
};
use music_player::command::Update;
use music_player::keymap::ShortcutAction;

use crate::AppWindow;
use crate::ui_test_shortcuts::press;
use crate::ui_test_support::{
    LIBRARY,
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// Widths of the two layouts:
/// the editor on a page of its own,
/// and beside the list of Settings.
const WIDTHS: [f32; 2] = [443.0, 850.0];

/// What:
/// `open_editor` loads the test library and opens the first template.
/// Why:
/// every test starts from the editor in one of its two layouts.
fn open_editor(app: &AppWindow) {
    load_library(app);
    crate::ui_settings::open_settings(app);
    advance(32);
    app.invoke_settings_open_template(0);
    advance(200);
    settle();
}

/// What:
/// `tab_until` presses Tab until the element called `wanted` has the keyboard.
/// Why:
/// a person reaches these buttons with Tab,
/// and only a key shows whether the window still hears keys.
fn tab_until(
    app: &AppWindow,
    wanted: &str,
) {
    for _ in 0..40 {
        if focus_label(app) == wanted {
            return;
        }
        tap(app, "Tab");
    }
    panic!("Tab never reached {wanted}, last {}", focus_label(app));
}

/// What:
/// `inserting_a_field_by_keyboard_leaves_the_keyboard_on_its_row` presses Return twice on one row of the fields,
/// and then Tab.
/// Why:
/// each press changes the template and with it every value in the list.
/// Heard with Orca on 2026-12-28:
/// the first press took the keyboard away.
#[test]
fn inserting_a_field_by_keyboard_leaves_the_keyboard_on_its_row() {
    for width in WIDTHS {
        let (app, _host) = fresh_window_at(width, 900.0);
        open_editor(&app);
        tab_until(&app, "insert-field-2");
        let mut text = app.get_editor_text().to_string();
        for press_count in 1..=2 {
            tap(&app, "Enter");
            settle();
            let longer = app.get_editor_text().to_string();
            assert!(
                longer.len() > text.len(),
                "press {press_count} inserted the field at {width}: {longer}"
            );
            assert_eq!(
                focus_label(&app),
                "insert-field-2",
                "after press {press_count} at {width}"
            );
            text = longer;
        }
        tap(&app, "Tab");
        assert_eq!(focus_label(&app), "insert-field-3", "at {width}");
    }
}

/// What:
/// `a_mistake_in_the_template_is_told_once_while_the_keyboard_is_elsewhere` makes a template that does not apply by
/// inserting one field twice,
/// and then a third time.
/// Why:
/// the red text is all that says the template is not used,
/// and Orca said nothing of it on 2026-12-28.
/// A text that stays the same keeps its element,
/// because a new one would be said again with every key.
#[test]
fn a_mistake_in_the_template_is_told_once_while_the_keyboard_is_elsewhere() {
    for width in WIDTHS {
        let (app, _host) = fresh_window_at(width, 900.0);
        open_editor(&app);
        tab_until(&app, "insert-field-0");
        tap(&app, "Enter");
        tap(&app, "Enter");
        settle();
        let texts: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&app, "TemplateEditor::line-text").collect();
        assert_eq!(texts.len(), 1, "one mistake is shown at {width}");
        assert_eq!(
            texts[0].accessible_live_region(),
            Some(AccessibleLiveness::Polite),
            "at {width}"
        );
        let words = texts[0].accessible_label();
        let shown = app.get_editor_mistakes();
        tap(&app, "Enter");
        settle();
        let texts_after: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&app, "TemplateEditor::line-text").collect();
        assert_eq!(texts_after.len(), 1, "still one mistake at {width}");
        assert_eq!(texts_after[0].accessible_label(), words, "the same one");
        assert!(
            app.get_editor_mistakes() == shown,
            "the text kept its element at {width}"
        );
    }
}

/// What:
/// `a_template_opened_on_a_page_of_its_own_has_the_keyboard_on_back` opens a template in the narrow window with Return.
/// Why:
/// the list that had the keyboard is gone with its page,
/// and the page of the permissions starts on Back too.
#[test]
fn a_template_opened_on_a_page_of_its_own_has_the_keyboard_on_back() {
    let (app, _host) = fresh_window_at(WIDTHS[0], 900.0);
    load_library(&app);
    crate::ui_settings::open_settings(&app);
    advance(32);
    assert_eq!(focus_label(&app), "settings-list");
    tap(&app, "Enter");
    advance(200);
    settle();
    assert_eq!(focus_label(&app), "editor-back");
}

/// What:
/// `a_song_that_starts_leaves_the_keyboard_on_the_row_of_a_field` lets the next song start while a row has the
/// keyboard.
/// Why:
/// the list shows values of the song that plays,
/// so it changes without a key.
#[test]
fn a_song_that_starts_leaves_the_keyboard_on_the_row_of_a_field() {
    for width in WIDTHS {
        let (app, _host) = fresh_window_at(width, 900.0);
        open_editor(&app);
        tab_until(&app, "insert-field-1");
        crate::ui_screen::apply_update(
            &app,
            &Update::NowPlaying {
                index: Some(2),
                name: LIBRARY[2].to_owned(),
                duration: 200.0,
            },
        );
        settle();
        tap(&app, "Tab");
        assert_eq!(focus_label(&app), "insert-field-2", "at {width}");
    }
}

/// What:
/// `a_keyring_that_opens_gives_the_keyboard_on_unlock_to_the_list_of_settings` takes the line of a locked keyring away
/// while its button has the keyboard.
/// Why:
/// a person presses Unlock and types the password in a window of the system,
/// and the line is gone when they come back.
#[test]
fn a_keyring_that_opens_gives_the_keyboard_on_unlock_to_the_list_of_settings() {
    for width in WIDTHS {
        let (app, _host) = fresh_window_at(width, 900.0);
        load_library(&app);
        crate::ui_settings::open_settings(&app);
        app.set_keyring_waiting_line("The keyring is locked".into());
        settle();
        tab_until(&app, "settings-keyring-unlock");
        app.set_keyring_waiting_line("".into());
        settle();
        advance(32);
        assert_eq!(focus_label(&app), "settings-list", "at {width}");
    }
}

/// What:
/// `resetting_a_template_by_keyboard_puts_the_keyboard_in_its_text` resets a changed template from the button,
/// once with Return and once with the shortcut.
/// Why:
/// the button goes away as it is used.
/// The text beside it is what has changed.
#[test]
fn resetting_a_template_by_keyboard_puts_the_keyboard_in_its_text() {
    for width in WIDTHS {
        for by_shortcut in [false, true] {
            let (app, _host) = fresh_window_at(width, 900.0);
            open_editor(&app);
            tab_until(&app, "insert-field-0");
            tap(&app, "Enter");
            settle();
            assert!(app.get_editor_can_reset(), "the template differs now");
            tab_until(&app, "reset");
            if by_shortcut {
                press(&app, ShortcutAction::EditorReset);
            } else {
                tap(&app, "Enter");
            }
            settle();
            advance(32);
            assert!(!app.get_editor_can_reset(), "the template is reset");
            assert_eq!(
                focus_label(&app),
                "template-field",
                "at {width}, by shortcut {by_shortcut}"
            );
        }
    }
}
