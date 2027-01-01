//! Window tests that no drawn text of the three growing pages is cut or overlaps another when the system text
//! scale is 100,
//! 130 or 200 percent.
//!
//! What:
//! each test builds the real window,
//! loads invented track and folder names (with Japanese names whose fallback
//! font has a taller line than Roboto Flex),
//! sets the text scale through the shared table,
//! projects,
//! and walks every
//! visible `Text` of the page in the item tree.
//! Why:
//! a height that was typed around one text size cuts a line or runs it into the next at a larger scale,
//! and only
//! the drawn tree knows how tall the actual line is for the actual script.

/// Imports the element handle that gives the page's box in the window.
use i_slint_backend_testing::ElementHandle;
/// Imports the absolute window position helper.
use i_slint_core::builtin_functions::item_absolute_position;
/// Imports the item handle that walks an item's children.
use i_slint_core::item_tree::ItemRc;
/// Imports the two builtin text item types so the walk reads the drawn string.
use i_slint_core::items::{
    ComplexText,
    ItemRef,
    SimpleText,
};
/// Imports the orientation the layout question takes.
use i_slint_core::layout::Orientation;
/// Imports the window inner state so the test can walk items from the window root.
use i_slint_core::window::WindowInner;
/// Imports the component handle that reaches the window's globals.
use slint::ComponentHandle;
/// Imports the model wrappers for the Search result rows.
use slint::{
    ModelRc,
    VecModel,
};

/// Imports the window under test.
use crate::AppWindow;
/// Imports the track row type so the height test can read what the window shows.
use crate::ui_screen_rows::ListRow;
/// Imports the offset lookup the tests read rows with.
use crate::ui_screen_scroll::row_at_px;
/// Imports the window builder and timer helpers shared by window tests.
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
};
/// Imports the text scale entry point.
use crate::ui_text_scale::set_text_scale;

/// The factors the tests check:
/// 100,
/// 130 and 200 percent.
const FACTORS: [f32; 3] = [1.0, 1.3, 2.0];
/// The narrow folded window width in logical pixels.
const NARROW_WIDTH: f32 = 443.0;
/// The wide unfolded window width in logical pixels.
const WIDE_WIDTH: f32 = 1200.0;
/// The window height in logical pixels.
const WINDOW_HEIGHT: f32 = 900.0;
/// How far a drawn box may fall under the measured natural line and still count as holding it.
const HEIGHT_TOLERANCE_PX: f32 = 0.5;
/// How much two drawn text boxes may share an edge and still count as apart.
const OVERLAP_TOLERANCE_PX: f32 = 0.5;

/// One drawn text with its place in the window.
struct DrawnText {
    /// The words the item holds.
    words: String,
    /// Left edge in the window.
    x: f32,
    /// Top edge in the window.
    y: f32,
    /// Box width.
    width: f32,
    /// Box height.
    height: f32,
    /// Natural line height the text needs at its width.
    needed_height: f32,
}

/// What:
/// `words_of` reads the drawn string out of the two builtin text items.
/// Why:
/// Slint picks `SimpleText` for a plain line and `ComplexText` for a styled one,
/// and the walk needs both.
fn words_of(item: &ItemRc) -> Option<String> {
    let borrowed = item.borrow();
    if let Some(text) = ItemRef::downcast_pin::<ComplexText>(borrowed) {
        return Some(text.text().to_string());
    }
    let simple_borrowed = item.borrow();
    if let Some(text) = ItemRef::downcast_pin::<SimpleText>(simple_borrowed) {
        return Some(text.text().to_string());
    }
    return None;
}

/// What:
/// `type_names_of` reads the component type names of an item.
/// Why:
/// the page components are found by their Slint type name so the walk stays inside the page under test,
/// not the
/// panes that remain behind it.
fn type_names_of(item: &ItemRc) -> Vec<String> {
    let Some(entries) = item.element_type_names_and_ids(0) else {
        return Vec::new();
    };
    return entries
        .into_iter()
        .map(|(name, _id)| return name.to_string())
        .collect();
}

/// What:
/// `find_page` finds the first visible item whose component type is `page` inside `item`.
/// Why:
/// the window keeps pages behind the one on screen and builds both layouts,
/// so only the page subtree is the one
/// a listener sees.
fn find_page(
    item: &ItemRc,
    page: &str,
) -> Option<ItemRc> {
    if item.is_visible()
        && item.geometry().size.width > 0.0
        && item.geometry().size.height > 0.0
        && type_names_of(item).iter().any(|name| return name == page)
    {
        return Some(item.clone());
    }
    let mut child = item.first_child();
    while let Some(next) = child {
        if let Some(found) = find_page(&next, page) {
            return Some(found);
        }
        child = next.next_sibling();
    }
    return None;
}

/// What:
/// `collect_texts` walks the window's items and records every visible non-empty `Text`.
/// Why:
/// the walk is what a reader sees,
/// whichever Slint element id a text happens to have.
fn collect_texts(
    item: &ItemRc,
    app: &AppWindow,
    texts: &mut Vec<DrawnText>,
) {
    if item.is_visible()
        && let Some(words) = words_of(item)
        && !words.is_empty()
    {
        let geometry = item.geometry();
        let position = item_absolute_position(item.clone());
        let width = geometry.size.width;
        let height = geometry.size.height;
        let adapter = WindowInner::from_pub(app.window()).window_adapter();
        let borrowed = item.borrow();
        let natural = borrowed
            .as_ref()
            .layout_info(Orientation::Vertical, width, &adapter, item);
        texts.push(DrawnText {
            words,
            x: position.x,
            y: position.y,
            width,
            height,
            needed_height: natural.preferred,
        });
    }
    let mut child = item.first_child();
    while let Some(next) = child {
        collect_texts(&next, app, texts);
        child = next.next_sibling();
    }
}

/// What:
/// `check_page` walks the page named `page` and returns every fault found.
/// Why:
/// one helper checks both faults the task names on all three pages and at every scale,
/// and reports every fault
/// with the words and the boxes so a failure names the text that broke.
fn check_page(
    app: &AppWindow,
    page: &str,
) -> Vec<String> {
    let Some(page_box) = ElementHandle::find_by_element_type_name(app, page)
        .map(|element| {
            let position = element.absolute_position();
            let size = element.size();
            return (position.x, position.y, size.width, size.height);
        })
        .find(|(_x, _y, width, height)| return *width > 0.0 && *height > 0.0)
    else {
        return vec![format!("{page}: the page is not drawn")];
    };
    let inner = WindowInner::from_pub(app.window());
    let root = ItemRc::new_root(inner.component());
    let Some(page_item) = find_page(&root, page) else {
        return vec![format!("{page}: the page is not drawn")];
    };
    let mut all: Vec<DrawnText> = Vec::new();
    collect_texts(&page_item, app, &mut all);
    let texts: Vec<DrawnText> = all
        .into_iter()
        .filter(|text| {
            let center_x = text.x + text.width / 2.0;
            let center_y = text.y + text.height / 2.0;
            return center_x >= page_box.0 - 0.5
                && center_x <= page_box.0 + page_box.2 + 0.5
                && center_y >= page_box.1 - 0.5
                && center_y <= page_box.1 + page_box.3 + 0.5;
        })
        .collect();
    let mut faults: Vec<String> = Vec::new();
    for text in &texts {
        if text.height + HEIGHT_TOLERANCE_PX < text.needed_height {
            faults.push(format!(
                "{page}: {:?} at ({:.1},{:.1}) {:.1}x{:.1} is cut: box {:.1} px tall, line needs {:.1} px",
                text.words, text.x, text.y, text.width, text.height, text.height, text.needed_height
            ));
        }
    }
    for (index, first) in texts.iter().enumerate() {
        for second in texts.iter().skip(index + 1) {
            let overlap_width =
                (first.x + first.width).min(second.x + second.width) - first.x.max(second.x);
            let overlap_height =
                (first.y + first.height).min(second.y + second.height) - first.y.max(second.y);
            if overlap_width > OVERLAP_TOLERANCE_PX && overlap_height > OVERLAP_TOLERANCE_PX {
                faults.push(format!(
                    "{page}: {:?} ({:.1},{:.1}) {:.1}x{:.1} overlaps {:?} ({:.1},{:.1}) {:.1}x{:.1} by {:.1} by {:.1} px",
                    first.words, first.x, first.y, first.width, first.height,
                    second.words, second.x, second.y, second.width, second.height,
                    overlap_width, overlap_height
                ));
            }
        }
    }
    return faults;
}

/// What:
/// `invented_names` builds a small library with Japanese names,
/// long names and more than one folder.
/// Why:
/// the fallback font of Japanese has a taller line than Roboto Flex,
/// a long name ends in dots,
/// and a second folder
/// brings a subfolder header row into the song list.
fn invented_names() -> Vec<String> {
    return vec![
        "音楽/ひかりの庭.mp3".to_owned(),
        "音楽/夜の川を渡って長い名前の歌.mp3".to_owned(),
        "音楽/星の降る夜.mp3".to_owned(),
        "音楽/a track whose name is much longer than the narrow pane can show on one line.mp3"
            .to_owned(),
        "音楽/アルバム/朝の光.mp3".to_owned(),
        "音楽/アルバム/風の便り.mp3".to_owned(),
        "第二のフォルダ/朝の光.mp3".to_owned(),
        "第二のフォルダ/風の便り.mp3".to_owned(),
        "Drittes Ordnerlied/01 Morgen.mp3".to_owned(),
        "Drittes Ordnerlied/02 Abend.mp3".to_owned(),
    ];
}

/// What:
/// `load_names` gives the window a library of the given names and makes the second one play.
/// Why:
/// the song list and the folder picker show whatever the engine reports.
fn load_names(
    app: &AppWindow,
    names: &[String],
) {
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(
        app,
        &music_player::command::Update::Library(paths.clone().into()),
    );
    crate::ui_screen::apply_update(
        app,
        &music_player::command::Update::Queue(names.to_vec().into()),
    );
    crate::ui_screen::update_state(|state| {
        for path in &paths {
            state.measures.insert(
                path,
                music_player::track_measure::TrackMeasure {
                    duration_secs: Some(200.0),
                    peak_dbtp: Some(-1.0),
                    peak_exact: true,
                },
            );
        }
    });
    crate::ui_screen::apply_update(
        app,
        &music_player::command::Update::NowPlaying {
            index: Some(1),
            name: names[1].clone(),
            duration: 200.0,
        },
    );
    settle();
}

/// What:
/// `search_rows` builds the Search result rows the tests draw:
/// Japanese titles and long ones,
/// one with a parent.
/// Why:
/// Search draws its own row with a title and a parent line,
/// and both grow with the scale.
fn search_rows() -> Vec<crate::SearchRow> {
    let segment = |text: &str| {
        return crate::SearchSegment {
            text: text.into(),
            emphasized: false,
        };
    };
    let row = |kind: i32, title: &str, parent: Option<&str>, index: i32| {
        return crate::SearchRow {
            kind,
            title_first: ModelRc::new(VecModel::from(vec![segment(title)])),
            title_second: ModelRc::new(VecModel::from(Vec::new())),
            title_cut: false,
            title_full: title.into(),
            parent_first: match parent {
                Some(text) => ModelRc::new(VecModel::from(vec![segment(text)])),
                None => ModelRc::new(VecModel::from(Vec::new())),
            },
            parent_second: ModelRc::new(VecModel::from(Vec::new())),
            parent_cut: false,
            parent_full: parent.unwrap_or("").into(),
            has_parent: parent.is_some(),
            current: false,
            playing: false,
            spoken: slint::SharedString::new(),
            index,
        };
    };
    return vec![
        row(1, "ひかりの庭", Some("音楽"), 0),
        row(0, "第二のフォルダ", None, 1),
        row(
            1,
            "a track whose name is much longer than the narrow pane can show on one line",
            Some("音楽"),
            2,
        ),
    ];
}

/// The song list shows no cut text and no overlapping text at 100,
/// 130 and 200 percent in wide and narrow
/// windows.
#[test]
fn the_song_list_holds_every_line_at_100_130_and_200_percent() {
    let names = invented_names();
    let mut faults: Vec<String> = Vec::new();
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        for factor in FACTORS {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_names(&app, &names);
            set_text_scale(&app, factor);
            crate::ui_screen::project(&app);
            advance(64);
            for fault in check_page(&app, "TrackListPane") {
                faults.push(format!("width {width}, factor {factor}: {fault}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "cut or overlapping text on the song list:\n{}",
        faults.join("\n")
    );
}

/// The folder names and their heading letters show no cut text and no overlapping text at 100,
/// 130 and 200
/// percent in wide and narrow windows.
#[test]
fn the_folder_picker_holds_every_line_at_100_130_and_200_percent() {
    let names = invented_names();
    let mut faults: Vec<String> = Vec::new();
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        for factor in FACTORS {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_names(&app, &names);
            if width < WIDE_WIDTH {
                crate::ui_screen::update_state(|state| {
                    state.picker_open = true;
                });
            }
            set_text_scale(&app, factor);
            crate::ui_screen::project(&app);
            advance(64);
            for fault in check_page(&app, "FolderPickerPane") {
                faults.push(format!("width {width}, factor {factor}: {fault}"));
            }
            crate::ui_screen::update_state(|state| {
                state.text_sizes = state
                    .text_sizes
                    .with(music_player::text_size::TextElement::FolderName, 32);
            });
            crate::ui_screen::project(&app);
            advance(64);
            for fault in check_page(&app, "FolderPickerPane") {
                faults.push(format!(
                    "width {width}, factor {factor}, folder size 32: {fault}"
                ));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "cut or overlapping text in the folder picker:\n{}",
        faults.join("\n")
    );
}

/// The heights Rust computes for the track rows match the height of the rows the window draws at 100,
/// 130 and 200 percent.
#[test]
fn rust_track_row_heights_match_the_drawn_rows_at_each_scale() {
    let names = invented_names();
    let mut faults: Vec<String> = Vec::new();
    for factor in FACTORS {
        let (app, _host) = fresh_window_at(WIDE_WIDTH, WINDOW_HEIGHT);
        load_names(&app, &names);
        set_text_scale(&app, factor);
        crate::ui_screen::project(&app);
        advance(64);
        let rows: Vec<ListRow> =
            crate::ui_screen::read_state(|state| return state.shown_rows.clone());
        let tops: Vec<f32> = crate::ui_lists::published_tops();
        let heights: Vec<f32> = crate::ui_lists::published_heights();
        let scroll: f32 = (-app.global::<crate::TrackLayout>().get_scroll_y()).max(0.0);
        let first: usize = row_at_px(&tops, scroll);
        let mut drawn: Vec<(f32, f32)> =
            ElementHandle::find_by_element_id(&app, "TrackListPane::item")
                .map(|element| {
                    let position = element.absolute_position();
                    return (position.y, element.size().height);
                })
                .collect();
        drawn.sort_by(|left, right| return left.0.total_cmp(&right.0));
        if drawn.len() < rows.len().min(4) {
            faults.push(format!("factor {factor}: only {} rows drawn", drawn.len()));
            continue;
        }
        for (slot, (_y, height)) in drawn.iter().take(rows.len().min(6)).enumerate() {
            let row = match rows.get(first + slot) {
                Some(row) => row,
                None => break,
            };
            let expected: f32 = heights.get(first + slot).copied().unwrap_or(0.0);
            if (height - expected).abs() > 0.6 {
                faults.push(format!(
                    "factor {factor}, row {} (kind {}, supporting {:?}): drawn {height:.2} px, Rust says {expected:.2} px",
                    first + slot, row.kind, row.supporting
                ));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "the drawn track rows and Rust disagree on their heights:\n{}",
        faults.join("\n")
    );
}

/// What:
/// `layout_preferred_heights` walks the window's visible item tree and returns each layout with qualified id
/// `id` as its window left and top edges and its own preferred height at the width the layout has.
/// Why:
/// the layout inside a track or heading row has to ask for exactly the height Rust measured for that row,
/// and only the item tree exposes the preferred height of the layout Slint placed.
fn layout_preferred_heights(
    app: &AppWindow,
    id: &str,
) -> Vec<(f32, f32, f32)> {
    let inner = WindowInner::from_pub(app.window());
    let root = ItemRc::new_root(inner.component());
    let mut found: Vec<(f32, f32, f32)> = Vec::new();
    collect_layout_preferred_heights(&root, app, id, &mut found);
    found.sort_by(|left, right| return left.1.total_cmp(&right.1));
    return found;
}

/// What:
/// `collect_layout_preferred_heights` adds every visible descendant of `item` carrying qualified id `id` to
/// `found`.
/// Why:
/// one recursive walk finds the row layouts of the active pane in window coordinates.
fn collect_layout_preferred_heights(
    item: &ItemRc,
    app: &AppWindow,
    id: &str,
    found: &mut Vec<(f32, f32, f32)>,
) {
    if !item.is_visible() {
        return;
    }
    if let Some(entries) = item.element_type_names_and_ids(0)
        && entries
            .iter()
            .any(|(_name, element_id)| return element_id.as_str() == id)
    {
        let position = item_absolute_position(item.clone());
        let width = item.geometry().size.width;
        let adapter = WindowInner::from_pub(app.window()).window_adapter();
        let borrowed = item.borrow();
        let preferred = borrowed
            .as_ref()
            .layout_info(Orientation::Vertical, width, &adapter, item)
            .preferred;
        found.push((position.x, position.y, preferred));
    }
    let mut child = item.first_child();
    while let Some(next) = child {
        collect_layout_preferred_heights(&next, app, id, found);
        child = next.next_sibling();
    }
}

/// What:
/// `layout_heights` gives the window height,
/// the names with one,
/// two and three text lines,
/// and the long title
/// and folder name the row layout test uses.
/// Why:
/// every width and text scale must lay out a one-line row,
/// a two-line row,
/// a three-line row and heading rows
/// of both two and three lines at the height Rust measured.
fn layout_heights() -> (f32, Vec<String>, String, String) {
    let window_height: f32 = 1200.0;
    let long_title: String = "Moonlight".repeat(20);
    let long_folder: String = "Nightingale".repeat(10);
    let names: Vec<String> = vec![
        "Aster Vale/Quiet Morning.flac".to_owned(),
        "Aster Vale/Still Water.flac".to_owned(),
        format!("Aster Vale/{long_title}.flac"),
        "Aster Vale/Live/First Song.flac".to_owned(),
        format!("Aster Vale/{long_folder}/Second Song.flac"),
    ];
    return (window_height, names, long_title, long_folder);
}

/// What:
/// `load_layout_cases` gives the window the rows of the layout height test with a supporting line only on
/// its two-line and three-line tracks,
/// and makes the one-line track play.
/// Why:
/// a row without a supporting line is one text line,
/// one with a short supporting line is two,
/// and one whose
/// title wraps on two lines plus its supporting line is three.
fn load_layout_cases(
    app: &AppWindow,
    names: &[String],
) {
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(
        app,
        &music_player::command::Update::Library(paths.clone().into()),
    );
    crate::ui_screen::apply_update(
        app,
        &music_player::command::Update::Queue(names.to_vec().into()),
    );
    crate::ui_screen::update_state(|state| {
        for index in [1_usize, 2] {
            state.measures.insert(
                paths[index].as_path(),
                music_player::track_measure::TrackMeasure {
                    duration_secs: Some(200.0),
                    peak_dbtp: Some(-1.0),
                    peak_exact: true,
                },
            );
        }
    });
    crate::ui_screen::apply_update(
        app,
        &music_player::command::Update::NowPlaying {
            index: Some(0),
            name: names[0].clone(),
            duration: 200.0,
        },
    );
    settle();
}

/// What:
/// `row_layout_faults` compares each visible row layout's preferred height with the height Rust stored for
/// that row at one width and text scale.
/// Why:
/// the layout inside a row must ask for the row's measured height to the pixel,
/// so a listener's row never
/// shrinks below its touch target or leaves its text out.
fn row_layout_faults(
    app: &AppWindow,
    width: f32,
    factor: f32,
) -> Vec<String> {
    let pane_left: f32 = if width >= 600.0 { width / 2.0 } else { 0.0 };
    let rows: Vec<ListRow> = crate::ui_screen::read_state(|state| return state.shown_rows.clone());
    let tops: Vec<f32> = crate::ui_lists::published_tops();
    let heights: Vec<f32> = crate::ui_lists::published_heights();
    let scroll: f32 = (-app.global::<crate::TrackLayout>().get_scroll_y()).max(0.0);
    let first: usize = row_at_px(&tops, scroll);
    let mut layouts: Vec<(bool, f32, f32)> = Vec::new();
    for (x, y, preferred) in layout_preferred_heights(app, "TrackListPane::track-content") {
        if x >= pane_left - 0.5 {
            layouts.push((false, y, preferred));
        }
    }
    for (x, y, preferred) in layout_preferred_heights(app, "TrackListPane::header-content") {
        if x >= pane_left - 0.5 {
            layouts.push((true, y, preferred));
        }
    }
    layouts.sort_by(|left, right| return left.1.total_cmp(&right.1));
    let mut faults: Vec<String> = Vec::new();
    let expected_rows: usize = rows.len().saturating_sub(first);
    if layouts.len() != expected_rows {
        faults.push(format!(
            "width {width}, factor {factor}: {} row layouts for {expected_rows} rows",
            layouts.len()
        ));
        return faults;
    }
    for (slot, (header, _y, preferred)) in layouts.iter().enumerate() {
        let row = &rows[first + slot];
        if *header != (row.kind == 1) {
            faults.push(format!(
                "width {width}, factor {factor}, row {slot}: layout kind {header} does not match row kind {}",
                row.kind
            ));
        }
        let expected: f32 = heights.get(first + slot).copied().unwrap_or(0.0);
        if (*preferred - expected).abs() > 0.5 {
            faults.push(format!(
                "width {width}, factor {factor}, row {slot} (kind {}, title {:?}, supporting {:?}): layout asks {preferred:.2} px, Rust gives {expected:.2} px",
                row.kind, row.title, row.supporting
            ));
        }
    }
    return faults;
}

/// What:
/// `the_layout_inside_each_row_asks_for_the_height_rust_gives` checks the layout inside every one,
/// two and
/// three line track and heading row at 443,
/// 850 and 1100 px and at 100,
/// 130 and 200 percent text.
/// Why:
/// Rust places each row and measures its height before it is drawn (D214),
/// so the layout inside must agree
/// with that height to a pixel;
/// before the two-line rows' least height was given to the layout,
/// two-line rows
/// at 100 percent asked for 66 px while Rust gave the 72 px touch target.
#[test]
fn the_layout_inside_each_row_asks_for_the_height_rust_gives() {
    let (window_height, names, long_title, long_folder) = layout_heights();
    let mut faults: Vec<String> = Vec::new();
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for factor in FACTORS {
            let (app, _host) = fresh_window_at(width, window_height);
            load_layout_cases(&app, &names);
            set_text_scale(&app, factor);
            crate::ui_screen::project(&app);
            advance(64);
            let rows: Vec<ListRow> =
                crate::ui_screen::read_state(|state| return state.shown_rows.clone());
            for title in ["Quiet Morning", "Still Water", "Live"] {
                if !rows.iter().any(|row| return row.title == title) {
                    faults.push(format!(
                        "width {width}, factor {factor}: test data is missing row {title:?}"
                    ));
                }
            }
            if !rows.iter().any(|row| return row.title == long_title) {
                faults.push(format!(
                    "width {width}, factor {factor}: test data is missing the long title row"
                ));
            }
            if !rows.iter().any(|row| return row.title == long_folder) {
                faults.push(format!(
                    "width {width}, factor {factor}: test data is missing the long heading row"
                ));
            }
            faults.extend(row_layout_faults(&app, width, factor));
        }
    }
    assert!(
        faults.is_empty(),
        "a row layout disagrees with the height Rust gives it:\n{}",
        faults.join("\n")
    );
}

/// What:
/// `track_rows_keep_their_targets_and_spoken_names` checks that every track row's touch target is at least
/// 48 by 48 px and that its spoken name and description match the row at every width and text scale.
/// Why:
/// the layout places the row's text but the whole row stays one touch target and one named list item for
/// assistive technology,
/// whatever the system text size.
#[test]
fn track_rows_keep_their_targets_and_spoken_names() {
    let (window_height, names, _long_title, _long_folder) = layout_heights();
    let mut faults: Vec<String> = Vec::new();
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        let pane_left: f32 = if width >= 600.0 { width / 2.0 } else { 0.0 };
        for factor in FACTORS {
            let (app, _host) = fresh_window_at(width, window_height);
            load_layout_cases(&app, &names);
            set_text_scale(&app, factor);
            crate::ui_screen::project(&app);
            advance(64);
            let rows: Vec<ListRow> =
                crate::ui_screen::read_state(|state| return state.shown_rows.clone());
            let track_rows: Vec<&ListRow> =
                rows.iter().filter(|row| return row.kind == 0).collect();
            let mut targets: Vec<ElementHandle> =
                ElementHandle::find_by_element_id(&app, "TrackListPane::row-touch")
                    .filter(|element| {
                        let position = element.absolute_position();
                        let size = element.size();
                        return size.width > 0.0
                            && size.height > 0.0
                            && position.x >= pane_left - 0.5;
                    })
                    .collect();
            targets.sort_by(|left, right| {
                return left
                    .absolute_position()
                    .y
                    .total_cmp(&right.absolute_position().y);
            });
            if targets.len() != track_rows.len() {
                faults.push(format!(
                    "width {width}, factor {factor}: {} row targets for {} track rows",
                    targets.len(),
                    track_rows.len()
                ));
                continue;
            }
            for (target, row) in targets.iter().zip(track_rows.iter()) {
                let size = target.size();
                if size.width < 48.0 || size.height < 48.0 {
                    faults.push(format!(
                        "width {width}, factor {factor}, row {:?}: target is {} by {} px",
                        row.title, size.width, size.height
                    ));
                }
                let expected_label: String = if row.supporting.is_empty() {
                    row.title.clone()
                } else {
                    format!("{}, {}", row.title, row.supporting)
                };
                let expected_description: &str = if row.current { "Current track" } else { "" };
                if target.accessible_label().as_deref() != Some(expected_label.as_str()) {
                    faults.push(format!(
                        "width {width}, factor {factor}, row {:?}: spoken label is {:?}, expected {:?}",
                        row.title,
                        target.accessible_label(),
                        expected_label
                    ));
                }
                if target.accessible_description().as_deref() != Some(expected_description) {
                    faults.push(format!(
                        "width {width}, factor {factor}, row {:?}: spoken description is {:?}, expected {:?}",
                        row.title,
                        target.accessible_description(),
                        expected_description
                    ));
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a track row lost its 48 px target or its spoken name:\n{}",
        faults.join("\n")
    );
}

/// The row at the top of the song list stays at the top when the system text scale changes while the player
/// runs.
#[test]
fn the_top_track_row_stays_at_the_top_when_the_scale_changes() {
    let names: Vec<String> = (0..40)
        .map(|number| return format!("Folder/ひかりの歌 {number:03}.mp3"))
        .collect();
    let (app, _host) = fresh_window_at(NARROW_WIDTH, WINDOW_HEIGHT);
    load_names(&app, &names);
    crate::ui_screen::project(&app);
    advance(64);
    let rows: Vec<ListRow> = crate::ui_screen::read_state(|state| return state.shown_rows.clone());
    let wanted: usize = rows
        .iter()
        .position(|row| return row.kind == 0 && row.index == 1)
        .expect("the playing track is a row of the list");
    crate::ui_screen::update_state(|state| {
        state.scroll_request = Some(crate::ui_screen_scroll::ScrollRequest::PlayingRow);
    });
    crate::ui_screen::project(&app);
    advance(64);
    let offset: f32 = crate::ui_lists::published_tops()
        .get(wanted)
        .copied()
        .unwrap_or(-1.0);
    assert!(
        (-app.global::<crate::TrackLayout>().get_scroll_y() - offset).abs() < 0.6,
        "the list starts at row {wanted} before the scale changes"
    );
    set_text_scale(&app, 2.0);
    advance(64);
    crate::ui_screen::project(&app);
    advance(64);
    let tops: Vec<f32> = crate::ui_lists::published_tops();
    let scroll: f32 = (-app.global::<crate::TrackLayout>().get_scroll_y()).max(0.0);
    assert_eq!(
        row_at_px(&tops, scroll),
        wanted,
        "the row at the top changed when the text scale grew; scroll {scroll}"
    );
    let expected: f32 = tops.get(wanted).copied().unwrap_or(-1.0);
    assert!(
        (scroll - expected).abs() < 0.6,
        "the top row starts at {scroll}, not at its new top {expected}"
    );
}

/// What:
/// `write_ppm` saves one rendered frame as a binary PPM picture.
/// Why:
/// a reader of the report can open the pictures of the three pages at 200 percent beside it.
fn write_ppm(
    folder: &std::path::Path,
    name: &str,
    frame: &crate::ui_render_support::Frame,
) {
    let mut bytes: Vec<u8> = format!("P6\n{} {}\n255\n", frame.width, frame.height).into_bytes();
    for pixel in &frame.pixels {
        bytes.extend_from_slice(&[pixel.r, pixel.g, pixel.b]);
    }
    std::fs::write(folder.join(name), bytes).expect("the picture is written");
}

/// What:
/// `write_pictures_at_width` draws the three pages at 200 percent in a window of `width` and saves each frame.
/// Why:
/// one software platform and one window exist per test thread,
/// so each width draws every page through the one
/// window it built and a reader sees each page as the listener meets it.
fn write_pictures_at_width(
    width: f32,
    width_name: &str,
) {
    let Some(folder) = std::env::var_os("MP_GROWTH_PICTURE_DIR") else {
        return;
    };
    let picture_folder = std::path::PathBuf::from(folder);
    let names = invented_names();
    let rendered = crate::ui_render_support::Rendered::new(width as usize, WINDOW_HEIGHT as usize);
    load_names(&rendered.app, &names);
    set_text_scale(&rendered.app, 2.0);
    crate::ui_screen::project(&rendered.app);
    rendered.wait(64);
    let song_frame = rendered.frame();
    write_ppm(
        &picture_folder,
        &format!("song-list-{width_name}-200.ppm"),
        &song_frame,
    );
    if width < WIDE_WIDTH {
        crate::ui_screen::update_state(|state| {
            state.picker_open = true;
        });
    }
    crate::ui_screen::project(&rendered.app);
    rendered.wait(64);
    let folder_frame = rendered.frame();
    write_ppm(
        &picture_folder,
        &format!("folder-picker-{width_name}-200.ppm"),
        &folder_frame,
    );
    crate::ui_screen::update_state(|state| {
        state.route = crate::ui_screen_view::Route::Search;
    });
    rendered
        .app
        .set_search_rows(ModelRc::new(VecModel::from(search_rows())));
    rendered.app.set_search_status_title("No matches".into());
    rendered
        .app
        .set_search_status_detail("Try a shorter word.".into());
    crate::ui_screen::project(&rendered.app);
    rendered.wait(64);
    let search_frame = rendered.frame();
    write_ppm(
        &picture_folder,
        &format!("search-{width_name}-200.ppm"),
        &search_frame,
    );
    rendered
        .app
        .set_search_rows(ModelRc::new(VecModel::from(Vec::new())));
    rendered.wait(64);
    let empty_search_frame = rendered.frame();
    write_ppm(
        &picture_folder,
        &format!("search-empty-{width_name}-200.ppm"),
        &empty_search_frame,
    );
}

/// Saves the narrow pictures of the three pages at 200 percent when `MP_GROWTH_PICTURE_DIR` names a folder.
#[test]
fn write_narrow_pictures_at_200_percent_when_asked() {
    write_pictures_at_width(NARROW_WIDTH, "narrow");
}

/// Saves the wide pictures of the three pages at 200 percent when `MP_GROWTH_PICTURE_DIR` names a folder.
#[test]
fn write_wide_pictures_at_200_percent_when_asked() {
    write_pictures_at_width(WIDE_WIDTH, "wide");
}

/// Search shows no cut text and no overlapping text in its result rows and in its status block at 100,
/// 130 and
/// 200 percent in wide and narrow windows.
#[test]
fn search_holds_every_line_at_100_130_and_200_percent() {
    let mut faults: Vec<String> = Vec::new();
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        for factor in FACTORS {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            app.set_search_rows(ModelRc::new(VecModel::from(search_rows())));
            app.set_search_status_title("No matches".into());
            app.set_search_status_detail("Try a shorter word.".into());
            crate::ui_screen::update_state(|state| {
                state.route = crate::ui_screen_view::Route::Search;
            });
            set_text_scale(&app, factor);
            crate::ui_screen::project(&app);
            advance(64);
            for fault in check_page(&app, "SearchPage") {
                faults.push(format!("width {width}, factor {factor}: {fault}"));
            }
            app.set_search_rows(ModelRc::new(VecModel::from(Vec::new())));
            advance(64);
            for fault in check_page(&app, "SearchPage") {
                faults.push(format!("width {width}, factor {factor} status: {fault}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "cut or overlapping text on Search:\n{}",
        faults.join("\n")
    );
}
