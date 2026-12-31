//! Window tests that no drawn text of the three growing pages is cut or overlaps another when the system text
//! scale is 100,
//! 130 or 200 percent.
//!
//! What:
//! each test builds the real window,
//! loads invented track and folder names (with Japanese names whose fallback
//! font has a taller line than Inter),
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
/// Imports the window inner state so the test can walk items from the window root.
use i_slint_core::window::WindowInner;
/// Imports the item handle that walks an item's children.
use i_slint_core::item_tree::ItemRc;
/// Imports the orientation the layout question takes.
use i_slint_core::layout::Orientation;
/// Imports the two builtin text item types so the walk reads the drawn string.
use i_slint_core::items::{
    ComplexText,
    ItemRef,
    SimpleText,
};
/// Imports the absolute window position helper.
use i_slint_core::builtin_functions::item_absolute_position;
/// Imports the component handle that reaches the window's globals.
use slint::ComponentHandle;
/// Imports the model wrappers for the Search result rows.
use slint::{
    ModelRc,
    VecModel,
};

/// Imports the window under test.
use crate::AppWindow;
/// Imports the text scale entry point.
use crate::ui_text_scale::set_text_scale;
/// Imports the window builder and timer helpers shared by window tests.
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
};
/// Imports the track row type so the height test can read what the window shows.
use crate::ui_screen_rows::ListRow;
/// Imports the row geometry rules the window and the markup share.
use crate::ui_screen_scroll::{
    row_at_px,
    row_height_px,
    row_offset_px,
    row_tops_px,
};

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
    let borrowed = item.borrow();
    if let Some(text) = ItemRef::downcast_pin::<SimpleText>(borrowed) {
        return Some(text.text().to_string());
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
    if item.is_visible() {
        if let Some(words) = words_of(item)
            && !words.is_empty()
        {
            let geometry = item.geometry();
            let position = item_absolute_position(item.clone());
            let width = geometry.size.width;
            let height = geometry.size.height;
            let adapter = WindowInner::from_pub(app.window()).window_adapter();
            let borrowed = item.borrow();
            let natural = (borrowed.layout_info)(
                borrowed,
                Orientation::Vertical,
                width,
                &adapter,
                item,
            );
            texts.push(DrawnText {
                words,
                x: position.x,
                y: position.y,
                width,
                height,
                needed_height: natural.preferred,
            });
        }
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
    let mut all: Vec<DrawnText> = Vec::new();
    collect_texts(&root, app, &mut all);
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
                "{page}: {:?} is cut: box {:.1} px tall, line needs {:.1} px",
                text.words, text.height, text.needed_height
            ));
        }
    }
    for (index, first) in texts.iter().enumerate() {
        for second in texts.iter().skip(index + 1) {
            let overlap_width = (first.x + first.width).min(second.x + second.width)
                - first.x.max(second.x);
            let overlap_height = (first.y + first.height).min(second.y + second.height)
                - first.y.max(second.y);
            if overlap_width > OVERLAP_TOLERANCE_PX && overlap_height > OVERLAP_TOLERANCE_PX {
                faults.push(format!(
                    "{page}: {:?} overlaps {:?} by {:.1} by {:.1} px",
                    first.words, second.words, overlap_width, overlap_height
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
/// the fallback font of Japanese has a taller line than Inter,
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
    crate::ui_screen::apply_update(app, &music_player::command::Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &music_player::command::Update::Queue(names.to_vec().into()));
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
            title_segments: ModelRc::new(VecModel::from(vec![segment(title)])),
            parent_segments: match parent {
                Some(text) => ModelRc::new(VecModel::from(vec![segment(text)])),
                None => ModelRc::new(VecModel::from(Vec::new())),
            },
            has_parent: parent.is_some(),
            current: false,
            playing: false,
            spoken: String::new(),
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
        let rows: Vec<ListRow> = crate::ui_screen::read_state(|state| return state.shown_rows.clone());
        let tops: Vec<f32> = row_tops_px(&rows);
        let scroll: f32 = -(app.global::<crate::TrackLayout>().get_scroll_y()).max(0.0);
        let first: usize = row_at_px(&tops, scroll);
        let mut drawn: Vec<(f32, f32)> = ElementHandle::find_by_element_id(&app, "TrackListPane::item")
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
            let expected: f32 = row_height_px(row);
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

/// The row at the top of the song list stays at the top when the system text scale changes while the player
/// runs.
#[test]
fn the_top_track_row_stays_at_the_top_when_the_scale_changes() {
    let names = invented_names();
    let (app, _host) = fresh_window_at(NARROW_WIDTH, WINDOW_HEIGHT);
    load_names(&app, &names);
    crate::ui_screen::project(&app);
    advance(64);
    let rows: Vec<ListRow> = crate::ui_screen::read_state(|state| return state.shown_rows.clone());
    let wanted: usize = 3.min(rows.len().saturating_sub(1));
    let offset: f32 = row_offset_px(&rows, wanted);
    app.set_scroll_offset(offset);
    app.set_scroll_tick(app.get_scroll_tick() + 1);
    advance(64);
    set_text_scale(&app, 2.0);
    crate::ui_screen::project(&app);
    advance(64);
    let tops: Vec<f32> = row_tops_px(&rows);
    let scroll: f32 = -(app.global::<crate::TrackLayout>().get_scroll_y()).max(0.0);
    assert_eq!(
        row_at_px(&tops, scroll),
        wanted,
        "the row at the top changed when the text scale grew; scroll {scroll}"
    );
    let expected: f32 = row_offset_px(&rows, wanted);
    assert!(
        (scroll - expected).abs() < 0.6,
        "the top row starts at {scroll}, not at its new top {expected}"
    );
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
            app.set_route(crate::ui_screen_view::Route::Search.to_int());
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
