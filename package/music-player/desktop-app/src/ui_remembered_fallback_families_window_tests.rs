//! Window tests of the fallback font families the player remembers between starts.
//!
//! What:
//! each test builds the real window on the testing backend,
//! writes or reads the cache file of this test thread,
//! loads invented song names in other scripts,
//! scrolls the real track list with the wheel where the case asks,
//! and reads the cache file and the window's SystemUi families.
//! Why:
//! a listener meets the fonts the window draws with and the rows a screen reader hears;
//! the remembered families must be today's first covering families,
//! and the cases of a missing,
//! broken or stale file and a family that is gone must leave the window whole.

/// Import the element handle that finds drawn rows by their markup id.
use i_slint_backend_testing::ElementHandle;
/// Import the fontique types used to compute the family today's system order draws with.
use slint::fontique_013::fontique::{
    Attributes,
    GenericFamily,
    QueryFamily,
    QueryStatus,
};
/// Import the window event type for a real wheel scroll.
use slint::platform::WindowEvent;
/// Import the component handle and logical position types.
use slint::{
    ComponentHandle,
    LogicalPosition,
};

/// Import the window under test.
use crate::AppWindow;
/// Import the update application.
use crate::ui_screen::apply_update;
/// Import the window-test helpers.
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
};
/// Import the engine update type and its window application.
use music_player::command::Update;

/// The family the bundled font is registered under.
const BUNDLED_FAMILY: &str = "Roboto Flex";
/// One remembered family name stands on each line of this file in the cache folder.
const CACHE_FILE_NAME: &str = "font-families-that-draw-names.txt";
/// An invented Chinese song name whose characters are Han.
const CHINESE_NAME: &str = "纸上的风筝";
/// An invented Japanese song name whose characters are Hiragana.
const JAPANESE_NAME: &str = "ひらがなのうた";
/// An invented Korean song name whose characters are Hangul.
const KOREAN_NAME: &str = "한국어 노래";
/// An invented Arabic song name whose characters are Arabic.
const ARABIC_NAME: &str = "طائرة ورقية";
/// An invented Hebrew song name whose characters are Hebrew.
const HEBREW_NAME: &str = "שיר מומצא";
/// An invented Thai song name whose characters are Thai.
const THAI_NAME: &str = "เพลงที่แต่งขึ้น";
/// An invented Devanagari song name whose characters are Devanagari.
const DEVANAGARI_NAME: &str = "गीत जो बनाया गया";
/// The seven scripts' invented names the remembering must follow today's order for.
const SEVEN_SCRIPT_NAMES: [&str; 7] = [
    CHINESE_NAME,
    JAPANESE_NAME,
    KOREAN_NAME,
    ARABIC_NAME,
    HEBREW_NAME,
    THAI_NAME,
    DEVANAGARI_NAME,
];
/// A wide unfolded window whose panes fit eight rows.
const WIDE_WINDOW: (f32, f32) = (1200.0, 800.0);

/// What:
/// `cache_file` gives this test thread's remembered family file path and names its folder.
/// Why:
/// every test thread has a cache folder of its own under the build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheFile(): string {
///   keepRecordsInScratch();
///   return join(identity.cacheFolder()!, CACHE_FILE_NAME);
/// }
/// ```
fn cache_file() -> std::path::PathBuf {
    crate::ui_test_support::keep_records_in_scratch();
    let folder = music_player::identity::cache_folder().expect("a cache folder for the test");
    return folder.join(CACHE_FILE_NAME);
}

/// What:
/// `load_names` shows the given invented song names in the window's track list.
/// Why:
/// the list shows whatever the engine reports,
/// so the test reports its own queue the way the app does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadNames(app: AppWindow, names: string[]): void {
///   applyUpdate(app, { kind: "library", paths: names.map(n => "/nonexistent/" + n) });
///   applyUpdate(app, { kind: "queue", names });
///   settle();
/// }
/// ```
fn load_names(
    app: &AppWindow,
    names: &[String],
) {
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    apply_update(app, &Update::Library(paths.into()));
    apply_update(app, &Update::Queue(names.to_vec().into()));
    settle();
}

/// What:
/// `wheel_at` sends one mouse-wheel scroll at a window position.
/// Why:
/// scrolling brings a row that was out of view onto the screen through the real event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wheelAt(app: AppWindow, x: number, y: number, deltaY: number): void {
///   app.window.dispatchEvent(new PointerMoved(x, y));
///   app.window.dispatchEvent(new PointerScrolled(x, y, deltaY));
///   advance(400);
/// }
/// ```
fn wheel_at(
    app: &AppWindow,
    x: f32,
    y: f32,
    delta_y: f32,
) {
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(x, y),
    });
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: LogicalPosition::new(x, y),
        delta_x: 0.0,
        delta_y,
    });
    advance(400);
}

/// What:
/// `expected_names_for` asks the window's font collection which family today's system order
/// first draws each character the bundled font lacks with.
/// Why:
/// the remembered file must name exactly the families today's order chooses,
/// by construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedNamesFor(texts: string[]): string[] { ... }
/// ```
fn expected_names_for(texts: &[&str]) -> Vec<String> {
    let result = i_slint_core::context::with_existing_context(|context| {
        let mut guard = context.font_context().borrow_mut();
        let parley_context = &mut guard.inner;
        let fontique_context = &mut *parley_context;
        let bundled_id = fontique_context
            .collection
            .family_id(BUNDLED_FAMILY)
            .expect("the bundled font is registered");
        let bundled_font = {
            let mut query = fontique_context
                .collection
                .query(&mut fontique_context.source_cache);
            query.set_families(std::iter::once(QueryFamily::Id(bundled_id)));
            let mut found = None;
            query.matches_with(|font| {
                found = Some(font.clone());
                return QueryStatus::Stop;
            });
            found.expect("the bundled family has a font")
        };
        let bundled_charmap = bundled_font.charmap();
        let mut missing: Vec<char> = Vec::new();
        for text in texts {
            for character in text.chars() {
                if character.is_whitespace() || character.is_control() {
                    continue;
                }
                if missing.contains(&character) {
                    continue;
                }
                let covered = bundled_font.in_unicode_range(character)
                    && bundled_charmap
                        .as_ref()
                        .and_then(|charmap| return charmap.map(character))
                        .is_some_and(|glyph| return glyph != 0);
                if !covered {
                    missing.push(character);
                }
            }
        }
        let today: Vec<slint::fontique_013::fontique::FamilyId> = fontique_context
            .collection
            .generic_families(GenericFamily::SystemUi)
            .collect();
        let mut remaining = missing;
        let mut selected: Vec<slint::fontique_013::fontique::FamilyId> = Vec::new();
        {
            let mut query = fontique_context
                .collection
                .query(&mut fontique_context.source_cache);
            query.set_families(today.iter().copied().map(QueryFamily::Id));
            query.set_attributes(Attributes::default());
            query.matches_with(|font| {
                let font_charmap = font.charmap();
                let mut resolved_any = false;
                remaining.retain(|character| {
                    let covers = font.in_unicode_range(*character)
                        && font_charmap
                            .as_ref()
                            .and_then(|charmap| return charmap.map(*character))
                            .is_some_and(|glyph| return glyph != 0);
                    if covers {
                        resolved_any = true;
                        return false;
                    }
                    return true;
                });
                if resolved_any {
                    let family_id = font.family.0;
                    if !selected.contains(&family_id) {
                        selected.push(family_id);
                    }
                }
                if remaining.is_empty() {
                    return QueryStatus::Stop;
                }
                return QueryStatus::Continue;
            });
        }
        let mut names: Vec<String> = Vec::new();
        for family_id in selected {
            if let Some(name) = fontique_context.collection.family_name(family_id) {
                names.push(name.to_owned());
            }
        }
        return names;
    });
    return result.expect("the testing platform exists");
}

/// What:
/// `system_ui_names` lists the families behind `SystemUi` in the order the window asks them now.
/// Why:
/// what stands first there decides which font draws a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemUiNames(): string[] { return collection.genericFamilies("SystemUi").map(id => collection.familyName(id)); }
/// ```
fn system_ui_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let result = i_slint_core::context::with_existing_context(|context| {
        let mut guard = context.font_context().borrow_mut();
        let collection = &mut guard.inner.collection;
        let families: Vec<slint::fontique_013::fontique::FamilyId> = collection
            .generic_families(GenericFamily::SystemUi)
            .collect();
        for family_id in families {
            if let Some(name) = collection.family_name(family_id) {
                names.push(name.to_owned());
            }
        }
    });
    result.expect("the testing platform exists");
    return names;
}

/// What:
/// `cache_lines` reads the remembered family names from this thread's cache file.
/// Why:
/// a missing file holds no names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheLines(path: string): string[] {
///   try { return readFileSync(path, "utf8").split("\n").map(l => l.trim()).filter(Boolean); }
///   catch { return []; }
/// }
/// ```
fn cache_lines(path: &std::path::Path) -> Vec<String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(_error) => return Vec::new(),
    };
    return text
        .lines()
        .map(str::trim)
        .filter(|line| return !line.is_empty())
        .map(str::to_owned)
        .collect();
}

/// A start with no cache file writes the families that draw the visible Chinese,
/// Japanese and Arabic names.
#[test]
fn no_cache_file_yet_writes_the_families_that_draw_the_visible_names() {
    let names: Vec<String> = vec![
        format!("Aster Vale/{CHINESE_NAME}.flac"),
        format!("Aster Vale/{ARABIC_NAME}.flac"),
        format!("Aster Vale/{JAPANESE_NAME}.flac"),
    ];
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    let path = cache_file();
    assert!(
        !path.exists(),
        "a fresh test cache folder holds no remembered file yet"
    );
    load_names(&app, &names);
    advance(200);
    let written = cache_lines(&path);
    let expected = expected_names_for(&[CHINESE_NAME, ARABIC_NAME, JAPANESE_NAME]);
    assert_eq!(
        written, expected,
        "the cache names the families today's system order draws the visible names with"
    );
}

/// After the first picture the player writes the families for all seven scripts,
/// each the one today's system order first draws it with.
#[test]
fn seven_scripts_are_remembered_as_the_families_today_s_order_first_draws_them() {
    let names: Vec<String> = SEVEN_SCRIPT_NAMES
        .iter()
        .map(|name| return format!("Aster Vale/{name}.flac"))
        .collect();
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    let path = cache_file();
    load_names(&app, &names);
    advance(200);
    let written = cache_lines(&path);
    let expected = expected_names_for(&SEVEN_SCRIPT_NAMES);
    assert_eq!(
        written, expected,
        "the cache names the family today's system order chooses for each of the seven scripts"
    );
}

/// A broken cache file with invalid text is replaced with the families of the visible names.
#[test]
fn a_broken_cache_file_is_replaced_after_the_first_picture() {
    let path = cache_file();
    std::fs::create_dir_all(path.parent().expect("the cache file has a folder"))
        .expect("make the test cache folder");
    std::fs::write(&path, b"\xff\xfenot a font\n").expect("write the broken cache file");
    let names: Vec<String> = vec![format!("Aster Vale/{CHINESE_NAME}.flac")];
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    load_names(&app, &names);
    advance(200);
    let written = cache_lines(&path);
    let expected = expected_names_for(&[CHINESE_NAME]);
    assert_eq!(
        written, expected,
        "the broken file is replaced by the families of the visible name"
    );
}

/// A remembered family that is no longer installed is left out at the next start,
/// and the cache written after the first picture names the installed family again.
#[test]
fn a_remembered_family_that_is_gone_is_left_out_and_the_cache_is_rewritten() {
    let path = cache_file();
    std::fs::create_dir_all(path.parent().expect("the cache file has a folder"))
        .expect("make the test cache folder");
    std::fs::write(&path, "Family That Is Surely Not Installed\n")
        .expect("write a remembered gone family");
    let names: Vec<String> = vec![format!("Aster Vale/{CHINESE_NAME}.flac")];
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    load_names(&app, &names);
    advance(200);
    let written = cache_lines(&path);
    let expected = expected_names_for(&[CHINESE_NAME]);
    assert_eq!(
        written, expected,
        "a gone family leaves the cache and the installed family stands"
    );
    assert!(
        !written
            .iter()
            .any(|name| return name == "Family That Is Surely Not Installed"),
        "the gone family is not remembered again"
    );
}

/// A stale remembered family that is later in today's order than the family that covers the name
/// is corrected after the first picture,
/// and the next start begins with the corrected family.
#[test]
fn a_stale_remembered_family_is_corrected_after_the_first_picture_and_the_next_start_uses_it() {
    crate::ui_test_support::init_platform();
    let path = cache_file();
    std::fs::create_dir_all(path.parent().expect("the cache file has a folder"))
        .expect("make the test cache folder");
    // What:
    // `_probe` is a first window with no cache file that registers the bundled font in the testing context.
    // Why:
    // the expected family's walk reads the bundled font's character map before this test writes the stale file.
    let (_probe_app, _probe_host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    let names: Vec<String> = vec![format!("Aster Vale/{CHINESE_NAME}.flac")];
    let expected = expected_names_for(&[CHINESE_NAME]);
    if expected.is_empty() {
        return;
    }
    let first_expected = expected[0].clone();
    let system_families: Vec<String> = system_ui_names();
    let stale = system_families
        .iter()
        .rev()
        .find(|name| return **name != first_expected)
        .expect("the system order holds another family besides the first covering one");
    std::fs::write(&path, format!("{stale}\n")).expect("write the stale remembered family");
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    load_names(&app, &names);
    advance(200);
    let corrected = cache_lines(&path);
    assert_eq!(
        corrected, expected,
        "the first picture corrects the cache to the family today's order first draws the name with"
    );
    // The next start reads the corrected cache and puts its family at the head.
    let (_next_app, _next_host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    let next_order: Vec<String> = system_ui_names();
    assert_eq!(
        next_order.first(),
        Some(&first_expected),
        "the next start puts the corrected family at the head of SystemUi"
    );
}

/// A remembered family stands first for the first picture only:
/// it may also hold signs that an earlier family draws,
/// and a name seen later looks as it always did.
#[test]
fn today_s_order_applies_again_once_the_first_picture_has_settled() {
    let path = cache_file();
    std::fs::create_dir_all(path.parent().expect("the cache file has a folder"))
        .expect("make the test cache folder");
    // A window without a cache file shows today's order.
    let (_probe_app, _probe_host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    let todays_order: Vec<String> = system_ui_names();
    let last: &String = todays_order.last().expect("a family behind SystemUi");
    std::fs::write(&path, format!("{last}\n")).expect("write the remembered family");
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    assert_eq!(
        system_ui_names().first(),
        Some(last),
        "the remembered family stands first when the window is made"
    );
    // Latin names alone are enough: what is scrolled into view later can be in any script.
    load_names(&app, &[String::from("Aster Vale/Still Water.flac")]);
    advance(200);
    assert_eq!(
        system_ui_names(),
        todays_order,
        "the order the system gives applies to every name after the first picture"
    );
}

/// A script first scrolled into view is remembered after the scroll rests,
/// and the row a screen reader hears keeps its whole name.
#[test]
fn a_script_first_seen_while_scrolling_is_remembered_and_its_row_is_built() {
    let mut names: Vec<String> = (0..2100)
        .map(|number| return format!("Big/Track {number:05}.mp3"))
        .collect();
    names[2090] = format!("Big/{KOREAN_NAME}.mp3");
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    let path = cache_file();
    load_names(&app, &names);
    advance(200);
    assert!(
        cache_lines(&path).is_empty(),
        "Latin rows need no remembered fallback family"
    );
    wheel_at(&app, 900.0, 300.0, -200000.0);
    let written = cache_lines(&path);
    let expected = expected_names_for(&[KOREAN_NAME]);
    assert_eq!(
        written, expected,
        "the Korean row first scrolled into view is remembered"
    );
    let labels: Vec<String> = ElementHandle::find_by_element_id(&app, "SongRow::row-touch")
        .filter_map(|row| return row.accessible_label())
        .map(|label| return label.to_string())
        .collect();
    assert!(
        labels
            .iter()
            .any(|label| return label.starts_with(KOREAN_NAME)),
        "a screen reader hears the whole Korean name after scrolling: {labels:?}"
    );
}
