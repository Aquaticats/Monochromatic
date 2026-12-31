//! Window tests that a screen reader walking a page piece by piece meets each text once.
//!
//! What:
//! one test builds every page of the window and walks its accessible tree the way AccessKit does,
//! asking each accessible text whether the element of its own row already says the same words.
//! Why:
//! Slint gives every drawn Text a name of its own unless the file says no,
//! so a listener who goes through the window piece by piece heard a track row,
//! then its title and second line again,
//! heard Open folder twice and each Settings row's drawn lines after the row itself,
//! and heard every piece of a split Search result after the result.
//! Only the accessible tree the window hands over shows that duplication.

/// Imports the recording host and the real-key helpers the other window tests share.
use crate::ui_test_support::{
    RecordingHost,
    advance,
    chord,
    fresh_window_at,
    load_library,
    settle,
    tap,
};
/// Imports the accessor that reads one accessible property of an item.
use i_slint_core::accessibility::{
    AccessibleStringProperty,
    accessible_descendents,
};
/// Imports the item handle and how a walk climbs to an item's parent.
use i_slint_core::item_tree::{
    ItemRc,
    ParentItemTraversalMode,
};
/// Imports the accessible role an item reports.
use i_slint_core::items::AccessibleRole;
/// Imports the window's inner state,
/// where the component and open popups live.
use i_slint_core::window::WindowInner;
/// Imports the component handle that the window tests use.
use slint::ComponentHandle;

/// Imports the window under test.
use crate::AppWindow;

/// What:
/// `ROW_ANCESTOR_MAX_HEIGHT_FACTOR` is how many times the taller of a text and the element under it
/// their lowest common ancestor may stand and still count as one row.
/// Why:
/// a row is small beside the page or list that holds many rows;
/// a page heading and a control that it does not sit in share only the whole page.
const ROW_ANCESTOR_MAX_HEIGHT_FACTOR: f32 = 4.0;

/// What:
/// `WalkedItem` is one accessible item found by the walk with the properties its row can already say.
/// Why:
/// the test compares each accessible Text with the other accessible items on the same page,
/// and needs the item itself to find their lowest common ancestor.
struct WalkedItem {
    item: ItemRc,
    role: AccessibleRole,
    label: String,
    description: String,
    value: String,
    height: f32,
    visible: bool,
}

/// What:
/// `walk` collects each accessible item under `root` and beneath every accessible item it meets.
/// Why:
/// AccessKit builds the same tree with `accessible_descendents` and then recurses into each accessible child.
fn walk(
    root: ItemRc,
    found: &mut Vec<WalkedItem>,
) {
    if root.is_accessible() {
        let label = root
            .accessible_string_property(AccessibleStringProperty::Label)
            .map(|text| return text.to_string())
            .unwrap_or_default();
        let description = root
            .accessible_string_property(AccessibleStringProperty::Description)
            .map(|text| return text.to_string())
            .unwrap_or_default();
        let value = root
            .accessible_string_property(AccessibleStringProperty::Value)
            .map(|text| return text.to_string())
            .unwrap_or_default();
        let height = root.geometry().size.height;
        found.push(WalkedItem {
            item: root.clone(),
            role: root.accessible_role(),
            label,
            description,
            value,
            height,
            visible: root.is_visible(),
        });
    }
    for child in accessible_descendents(&root) {
        walk(child, found);
    }
}

/// What:
/// `all_accessible_items` walks the window's component and every open popup.
/// Why:
/// the song menu lives in a popup component of its own,
/// and a screen reader walking the window reaches it too.
fn all_accessible_items(app: &AppWindow) -> Vec<WalkedItem> {
    let inner = WindowInner::from_pub(app.window());
    let mut found: Vec<WalkedItem> = Vec::new();
    walk(ItemRc::new_root(inner.component()), &mut found);
    for popup in inner.active_popups().iter() {
        walk(ItemRc::new_root(popup.component.clone()), &mut found);
    }
    return found;
}

/// What:
/// `lowest_common_ancestor` climbs the first item's parents and finds the first one that also holds the second.
/// Why:
/// that item is the row or page in which both stand.
fn lowest_common_ancestor(
    first: &ItemRc,
    second: &ItemRc,
) -> Option<ItemRc> {
    let mut ancestors: Vec<ItemRc> = Vec::new();
    let mut current = Some(first.clone());
    while let Some(item) = current {
        ancestors.push(item.clone());
        current = item.parent_item(ParentItemTraversalMode::FindAllParents);
    }
    let mut second_current = Some(second.clone());
    while let Some(item) = second_current {
        if ancestors.iter().any(|ancestor| return ancestor == &item) {
            return Some(item);
        }
        second_current = item.parent_item(ParentItemTraversalMode::FindAllParents);
    }
    return None;
}

/// What:
/// `says` reports whether one accessible item carries the words of `text`.
/// Why:
/// a row may join its title and second line with a comma or name a value in its description or value,
/// so the words are looked for in all three,
/// and a trailing percent sign on the drawn text is dropped because a slider's value is a plain number.
fn says(
    owner: &WalkedItem,
    text: &str,
) -> bool {
    let needle = text.trim().trim_end_matches('%');
    if needle.is_empty() {
        return false;
    }
    let parts = [&owner.label, &owner.description, &owner.value];
    // A group names a whole page or card, so only its exact words repeat a text inside it; a short heading
    // like File inside File details is its own text.
    if owner.role == AccessibleRole::Groupbox {
        return parts.iter().any(|part| return part.trim() == needle);
    }
    // A one-letter text repeats an element only when that element says the letter alone, never as part of a word.
    if needle.chars().count() <= 1 {
        return parts.iter().any(|part| return part.trim() == needle);
    }
    return parts.iter().any(|part| return part.contains(needle));
}

/// What:
/// `repeating_texts` lists every accessible Text whose words another accessible item of its row already says.
/// Why:
/// each entry names the page,
/// the drawn text and the element that already carries it,
/// so a failed run shows a listener what was said twice.
fn repeating_texts(
    page: &str,
    app: &AppWindow,
) -> Vec<String> {
    let items = all_accessible_items(app);
    let mut found: Vec<String> = Vec::new();
    for text in items
        .iter()
        .filter(|item| return item.role == AccessibleRole::Text && item.visible)
    {
        if text.label.trim().is_empty() {
            continue;
        }
        for owner in items.iter() {
            if owner.item == text.item
                || !owner.visible
                || owner.role == AccessibleRole::Text
                || owner.role == AccessibleRole::None
                || owner.role == AccessibleRole::List
                || owner.role == AccessibleRole::RadioGroup
            {
                continue;
            }
            if !says(owner, &text.label) {
                continue;
            }
            let Some(row) = lowest_common_ancestor(&text.item, &owner.item) else {
                continue;
            };
            let row_height = row.geometry().size.height;
            let taller = text.height.max(owner.height);
            if row_height > taller * ROW_ANCESTOR_MAX_HEIGHT_FACTOR {
                continue;
            }
            found.push(format!(
                "{page}: text {:?} repeats {:?} {:?}",
                text.label, owner.role, owner.label
            ));
        }
    }
    found.sort();
    found.dedup();
    return found;
}

/// What:
/// `Checker` collects each page's repeated texts so one run reports every page.
/// Why:
/// a failed run before the mend names every place a listener met a text twice,
/// not only the first page.
struct Checker {
    repeats: Vec<String>,
}

impl Checker {
    /// What:
    /// `check` adds every text that repeats an element of its row on `app`.
    /// Why:
    /// the one test calls it on every page and on both layouts of the window.
    fn check(
        &mut self,
        page: &str,
        app: &AppWindow,
    ) {
        self.repeats.extend(repeating_texts(page, app));
    }

    /// What:
    /// `finish` fails with every repeated text found on any page.
    /// Why:
    /// one failure lists what a screen reader walking the pages meets twice.
    fn finish(self) {
        assert!(
            self.repeats.is_empty(),
            "a screen reader walking the pages meets a text twice:\n{}",
            self.repeats.join("\n")
        );
    }
}

/// What:
/// `focus_stop` presses Tab until the named focus stop holds the keyboard.
/// Why:
/// the template editor's Reset button appears only after a real edit,
/// and Tab is how a person reaches the field row that makes the edit.
fn focus_stop(
    app: &AppWindow,
    wanted: &str,
) {
    for _ in 0..64 {
        if app.global::<crate::Focus>().get_label().as_str() == wanted {
            return;
        }
        tap(app, "Tab");
        settle();
    }
    panic!("Tab never reached {wanted}");
}

/// What:
/// `sample_path` is the invented Matroska file the package ships for the File details tests.
/// Why:
/// opening File details reads real facts from it without a held drive or a fake reader.
fn sample_path() -> std::path::PathBuf {
    return std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixture")
        .join("invented-matroska.mka");
}

/// What:
/// `open_file_details` opens the File details dialog over the player and waits for its facts.
/// Why:
/// the production path sets the dialog's group,
/// rows and Close button in the accessible tree the walk reads.
fn open_file_details(
    app: &AppWindow,
    host: &dyn crate::ui_host::Host,
) {
    let path = sample_path();
    crate::ui_file_details::show_details(app, host, "invented-matroska.mka", &path);
    let end = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while !app.get_details_open() || app.get_file_details().reading {
        assert!(std::time::Instant::now() < end, "File details never opened");
        crate::ui_file_details::deliver(app);
        std::thread::yield_now();
    }
    advance(32);
    settle();
}

/// What:
/// `split_result_view` builds one track result whose title and parent line are split at a match.
/// Why:
/// the Search page draws each piece in its own Text,
/// and the test needs the pieces a real query produces.
fn split_result_view() -> crate::ui_search_model::SearchView {
    use search_core::search_results::{
        SearchResult,
        SearchResultKind,
    };
    let row = crate::ui_search_model::SearchRowView {
        kind: 1,
        title: vec![
            crate::ui_search_model::Segment {
                text: "01 ".to_owned(),
                emphasized: false,
            },
            crate::ui_search_model::Segment {
                text: "Harb".to_owned(),
                emphasized: true,
            },
            crate::ui_search_model::Segment {
                text: "our Clock".to_owned(),
                emphasized: false,
            },
        ],
        parent: vec![
            crate::ui_search_model::Segment {
                text: "Night ".to_owned(),
                emphasized: false,
            },
            crate::ui_search_model::Segment {
                text: "Ferry".to_owned(),
                emphasized: true,
            },
        ],
        has_parent: true,
        current: false,
        playing: false,
        spoken: "01 Harbour Clock, Track, Night Ferry".to_owned(),
        index: 0,
    };
    let result = SearchResult {
        kind: SearchResultKind::Track,
        name: "01 Harbour Clock".to_owned(),
        parent_context: Some("Night Ferry".to_owned()),
        index_in_library: Some(0),
        name_in_library: "Night Ferry/01 Harbour Clock.mp3".to_owned(),
        folder_name: "Night Ferry".to_owned(),
        tier: 0,
        name_highlights: Vec::new(),
        parent_highlights: Vec::new(),
    };
    return crate::ui_search_model::SearchView {
        rows: vec![row],
        results: vec![result],
        status_title: String::new(),
        status_detail: String::new(),
    };
}

/// What:
/// `every_page_gives_each_text_once` walks the accessible tree of every page and refuses any text that repeats its row.
/// Why:
/// a screen reader walking a window piece by piece meets the pages the keyboard reaches and the texts nobody
/// focuses,
/// so each page is built by its real opening path and checked whole.
#[test]
fn every_page_gives_each_text_once() {
    let mut checker = Checker {
        repeats: Vec::new(),
    };
    // The folded player: header, Open folder pill, track rows and deck.
    let (folded_app, _folded_host) = fresh_window_at(443.0, 900.0);
    load_library(&folded_app);
    advance(64);
    checker.check("folded player", &folded_app);

    // The folder picker opened over the folded player: letter rail and folder names.
    folded_app.invoke_toggle_picker(false);
    advance(200);
    settle();
    checker.check("folder picker folded", &folded_app);

    // The unfolded player: both headers, the letter rail and folder names, track rows and deck.
    let (unfolded_app, _unfolded_host) = fresh_window_at(850.0, 900.0);
    load_library(&unfolded_app);
    advance(64);
    checker.check("unfolded player", &unfolded_app);

    // The short window, where the deck is the round button.
    let (short_app, _short_host) = fresh_window_at(443.0, 360.0);
    load_library(&short_app);
    advance(64);
    checker.check("short player", &short_app);

    // A player with no folder open: the first-run message.
    let (first_run_app, _first_run_host) = fresh_window_at(900.0, 600.0);
    crate::ui_screen::apply_update(
        &first_run_app,
        &music_player::command::Update::SourceRoot(None),
    );
    settle();
    checker.check("first run", &first_run_app);

    // The song menu over a track row.
    let (menu_app, _menu_host) = fresh_window_at(850.0, 900.0);
    load_library(&menu_app);
    advance(64);
    chord(&menu_app, &["Alt"], "2");
    advance(64);
    tap(&menu_app, "Down");
    advance(64);
    tap(&menu_app, "Menu");
    advance(32);
    assert!(menu_app.get_menu_open(), "the song menu opened");
    checker.check("song menu", &menu_app);

    // Search with a result split at its match, and with a search that finds nothing.
    let (search_app, _search_host) = fresh_window_at(850.0, 900.0);
    load_library(&search_app);
    advance(64);
    crate::ui_test_shortcuts::press(&search_app, music_player::keymap::ShortcutAction::Search);
    advance(32);
    crate::ui_search_apply::install_rows_model(&search_app);
    crate::ui_search_apply::show_view(&search_app, split_result_view(), "harb", false);
    settle();
    advance(200);
    checker.check("search results", &search_app);
    let empty = crate::ui_search_model::SearchView {
        rows: Vec::new(),
        results: Vec::new(),
        status_title: "No results for zebra".to_owned(),
        status_detail: String::new(),
    };
    search_app.set_search_query("zebra".into());
    crate::ui_search_apply::show_view(&search_app, empty, "zebra", false);
    settle();
    advance(200);
    checker.check("search empty", &search_app);

    // Settings in one pane and in two: template rows, switches, slider and page rows.
    for width in [443.0, 850.0] {
        let (settings_app, _settings_host) = fresh_window_at(width, 1800.0);
        load_library(&settings_app);
        crate::ui_settings::open_settings(&settings_app);
        advance(32);
        settle();
        checker.check(&format!("settings at {width}"), &settings_app);

        // Text size page.
        settings_app.invoke_settings_open_text_size();
        advance(200);
        settle();
        checker.check(&format!("text size at {width}"), &settings_app);

        // Memory page.
        let (memory_app, _memory_host) = fresh_window_at(width, 1800.0);
        load_library(&memory_app);
        crate::ui_settings::open_settings(&memory_app);
        advance(32);
        settle();
        memory_app.invoke_settings_open_memory();
        advance(200);
        settle();
        checker.check(&format!("memory at {width}"), &memory_app);

        // Permissions page, with the notification row a system with that permission shows.
        let (permissions_app, _permissions_host) = fresh_window_at(width, 1800.0);
        load_library(&permissions_app);
        crate::ui_settings::open_settings(&permissions_app);
        advance(32);
        settle();
        permissions_app.invoke_settings_open_permissions();
        advance(200);
        settle();
        permissions_app.set_notifications_row(true);
        permissions_app.set_notifications_status("Allowed".into());
        settle();
        checker.check(&format!("permissions at {width}"), &permissions_app);

        // Licenses page.
        let (licenses_app, _licenses_host) = fresh_window_at(width, 1800.0);
        load_library(&licenses_app);
        crate::ui_settings::open_settings(&licenses_app);
        advance(32);
        settle();
        licenses_app.invoke_settings_open_licenses();
        advance(200);
        settle();
        checker.check(&format!("licenses at {width}"), &licenses_app);

        // Template editor, on its own page and beside the list, and after an edit that offers Reset.
        let (editor_app, _editor_host) = fresh_window_at(width, 1800.0);
        load_library(&editor_app);
        crate::ui_settings::open_settings(&editor_app);
        advance(32);
        settle();
        editor_app.invoke_settings_open_template(0);
        advance(200);
        settle();
        checker.check(&format!("template editor at {width}"), &editor_app);
        focus_stop(&editor_app, "insert-field-2");
        tap(&editor_app, "Enter");
        settle();
        advance(100);
        assert!(
            editor_app.get_editor_can_reset(),
            "the edit offers Reset at {width}"
        );
        checker.check(&format!("template editor edited at {width}"), &editor_app);
    }

    // A message with Undo over the player.
    let (feedback_app, _feedback_host) = fresh_window_at(850.0, 900.0);
    crate::ui_overlays::wire_messages(&feedback_app);
    load_library(&feedback_app);
    advance(64);
    crate::ui_overlays::show_undo(
        &feedback_app,
        "Moved 01 Waterloo.mp3 to the trash",
        std::path::PathBuf::from("/nonexistent-trash/01 Waterloo.mp3"),
    );
    settle();
    advance(100);
    checker.check("feedback message", &feedback_app);

    // File details over the player.
    let (details_app, details_host): (AppWindow, std::rc::Rc<RecordingHost>) =
        fresh_window_at(1200.0, 800.0);
    load_library(&details_app);
    advance(64);
    open_file_details(&details_app, details_host.as_ref());
    checker.check("file details", &details_app);
    checker.finish();
}
