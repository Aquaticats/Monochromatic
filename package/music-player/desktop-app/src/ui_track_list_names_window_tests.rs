//! Window tests of the song list's two-line names (D207) and rows that measure their own height.
//!
//! What:
//! each test builds the real window on the testing backend,
//! loads invented tracks through the engine's own updates,
//! sets the system text scale where the case asks,
//! and reads the drawn boxes of the title,
//! the line under it,
//! the subfolder heading and their rows.
//! Why:
//! a name that takes a second line and the row that grows for it are properties of the laid-out window,
//! so only the built rows show whether the lines fit and whether a fitting name kept its pixel height.

use i_slint_backend_testing::ElementHandle;
use music_player::command::Update;
use music_player::track_measure::TrackMeasure;
use slint::Model;

use crate::AppWindow;
use crate::ui_render_support::{
    Frame,
    Rendered,
};
use crate::ui_screen::{
    apply_update,
    update_state,
};
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
};
use crate::ui_text_scale::set_text_scale;

/// What:
/// `WIDE_WINDOW` sizes the unfolded two-pane window,
/// whose right pane is 600 px wide.
/// Why:
/// the right pane holds the song list and its text box is 568 px wide,
/// so a name's line count is predictable from its drawn width.
const WIDE_WINDOW: (f32, f32) = (1200.0, 800.0);
/// What:
/// `NARROW_WINDOW` sizes the folded window,
/// where the song list fills the 443 px window.
/// Why:
/// the narrow pane is the width where long names usually need a second line.
const NARROW_WINDOW: (f32, f32) = (443.0, 900.0);
/// The default title line height in logical pixels (`TextSize.line-height` at 14 px).
const TITLE_LINE_PX: f32 = 24.0;
/// The default caption line height in logical pixels.
const SMALL_LINE_PX: f32 = 16.0;
/// The default subfolder heading line height in logical pixels.
const LABEL_LINE_PX: f32 = 20.0;
/// The least height of a track row with a second line.
const TWO_LINE_ROW_PX: f32 = 72.0;
/// The least height of a subfolder heading.
const HEADER_ROW_PX: f32 = 58.0;
/// How far a drawn box may sit from its expected edge and still match.
const BOX_SLACK_PX: f32 = 0.6;

/// What:
/// `load_names` gives the window a queue of the given display names,
/// with a measure on every track so every track row has its second line.
/// Why:
/// the row tests need the title and the line under it drawn,
/// and the window shows what the engine reports.
fn load_names(
    app: &AppWindow,
    names: &[String],
    playing: Option<usize>,
) {
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    apply_update(app, &Update::Library(paths.clone().into()));
    apply_update(app, &Update::Queue(names.to_vec().into()));
    for path in &paths {
        update_state(|state| {
            state.measures.insert(
                path.as_path(),
                TrackMeasure {
                    duration_secs: Some(200.0),
                    peak_dbtp: Some(-1.0),
                    peak_exact: true,
                },
            );
        });
    }
    crate::ui_screen::project(app);
    if let Some(index) = playing {
        apply_update(
            app,
            &Update::NowPlaying {
                index: Some(index),
                name: names[index].clone(),
                duration: 200.0,
            },
        );
    }
    settle();
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
/// Why:
/// every assertion compares drawn edges and heights.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `elements` lists the elements with a qualified id,
/// in tree order.
/// Why:
/// the tests read the drawn texts by their markup ids.
fn elements(
    app: &AppWindow,
    id: &str,
) -> Vec<ElementHandle> {
    return ElementHandle::find_by_element_id(app, id).collect();
}

/// What:
/// `in_pane` keeps the elements of the pane starting at `left` that are drawn.
/// Why:
/// the window builds both the folded and the unfolded list,
/// and only the one on screen has a width and sits at its pane's edge.
fn in_pane(
    app: &AppWindow,
    id: &str,
    left: f32,
) -> Vec<ElementHandle> {
    return elements(app, id)
        .into_iter()
        .filter(|element| {
            let (x, _y, width, height) = box_of(element);
            return width > 0.0 && height > 0.0 && x >= left - 0.5;
        })
        .collect();
}

/// What:
/// `row_around` finds the drawn row that holds the middle of the given element.
/// Why:
/// a text sits inside its row and the row is what must measure its own height.
fn row_around(
    app: &AppWindow,
    element: &ElementHandle,
    pane_left: f32,
) -> ElementHandle {
    let (element_x, element_y, _element_w, element_h) = box_of(element);
    let element_center_y = element_y + element_h / 2.0;
    let mut rows: Vec<ElementHandle> = elements(app, "TrackListPane::item")
        .into_iter()
        .filter(|row| {
            let (x, y, w, h) = box_of(row);
            return w > 0.0
                && h > 0.0
                && x >= pane_left - 0.5
                && (x..=x + w).contains(&element_x)
                && y <= element_center_y
                && element_center_y <= y + h;
        })
        .collect();
    rows.sort_by(|left, right| return box_of(left).1.total_cmp(&box_of(right).1));
    return rows
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no row holds the element at ({element_x}, {element_y})"));
}

/// What:
/// `long_word` is an invented 80-letter word with no space,
/// drawn 832 px wide at 14 px and so two lines in the 568 px pane.
/// Why:
/// the longest word wins the first line's width check and wraps inside the word.
fn long_word() -> String {
    return "Moonlight".repeat(9);
}

/// A title that fits on one line keeps that line and its row keeps the 48 px target.
#[test]
fn a_title_that_fits_keeps_one_line_and_its_row_height() {
    let names = vec![
        "Aster Vale/Moonrise.flac".to_owned(),
        "Aster Vale/Still Water.flac".to_owned(),
    ];
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    load_names(&app, &names, None);
    advance(64);
    let titles = in_pane(&app, "TrackListPane::title-text", 600.0);
    assert_eq!(titles.len(), 2, "both rows draw a title");
    for title in &titles {
        let (_x, _y, _w, height) = box_of(title);
        assert!(
            (height - TITLE_LINE_PX).abs() <= BOX_SLACK_PX,
            "a fitting title stays one {TITLE_LINE_PX} px line, drawn {height} px tall"
        );
        let row = row_around(&app, title, 600.0);
        let (_rx, _ry, _rw, row_height) = box_of(&row);
        assert!(
            (row_height - TWO_LINE_ROW_PX).abs() <= BOX_SLACK_PX,
            "the row of a fitting title with a caption stays {TWO_LINE_ROW_PX} px tall, drawn {row_height} px"
        );
    }
}

/// A title that needs two lines takes a second one and its row grows to hold it.
#[test]
fn a_title_that_needs_two_lines_takes_a_second_line_and_its_row_grows() {
    let long_title = long_word();
    let names = vec![
        format!("Aster Vale/{long_title}.flac"),
        "Aster Vale/Still Water.flac".to_owned(),
    ];
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    load_names(&app, &names, None);
    advance(64);
    let titles = in_pane(&app, "TrackListPane::title-text", 600.0);
    let title = titles
        .iter()
        .min_by(|left, right| return box_of(left).1.total_cmp(&box_of(right).1))
        .expect("the first row's title");
    let (_x, _y, _w, height) = box_of(title);
    assert!(
        (height - 2.0 * TITLE_LINE_PX).abs() <= BOX_SLACK_PX,
        "a title needing two lines is two lines tall, drawn {height} px"
    );
    let row = row_around(&app, title, 600.0);
    let (_rx, _ry, _rw, row_height) = box_of(&row);
    let with_two_line_title = 12.0 + 2.0 * TITLE_LINE_PX + 2.0 + SMALL_LINE_PX + 12.0;
    assert!(
        (row_height - with_two_line_title).abs() <= BOX_SLACK_PX,
        "the row grows to {with_two_line_title} px for a two-line title and its caption, drawn {row_height} px"
    );
}

/// Both the title and the line under it take a second line,
/// and the row holds both.
#[test]
fn a_title_and_the_line_under_it_both_wrap_and_the_row_holds_both() {
    let long_title = long_word();
    let names = vec![
        format!("Aster Vale/{long_title}.flac"),
        "Aster Vale/Still Water.flac".to_owned(),
    ];
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    update_state(|state| {
        state.track_rows_template = Some("$mi(path)$".to_owned());
    });
    load_names(&app, &names, None);
    advance(64);
    let title = in_pane(&app, "TrackListPane::title-text", 600.0)
        .into_iter()
        .min_by(|left, right| return box_of(left).1.total_cmp(&box_of(right).1))
        .expect("the first row's title");
    let (_tx, _ty, _tw, title_height) = box_of(&title);
    assert!(
        (title_height - 2.0 * TITLE_LINE_PX).abs() <= BOX_SLACK_PX,
        "the title takes two lines, drawn {title_height} px tall"
    );
    let supporting = in_pane(&app, "TrackListPane::supporting-text", 600.0)
        .into_iter()
        .find(|element| return box_of(element).1 <= 56.0 + 2.0 * TITLE_LINE_PX + 40.0)
        .expect("the first row's supporting line");
    let (_sx, _sy, _sw, supporting_height) = box_of(&supporting);
    assert!(
        supporting_height > SMALL_LINE_PX + BOX_SLACK_PX,
        "the supporting line needs more than one line, drawn {supporting_height} px tall"
    );
    assert!(
        (supporting_height - 2.0 * SMALL_LINE_PX).abs() <= BOX_SLACK_PX,
        "the supporting line takes no more than two lines, drawn {supporting_height} px"
    );
    let row = row_around(&app, &title, 600.0);
    let (_rx, _ry, _rw, row_height) = box_of(&row);
    let expected = 12.0 + 2.0 * TITLE_LINE_PX + 2.0 + 2.0 * SMALL_LINE_PX + 12.0;
    assert!(
        (row_height - expected).abs() <= BOX_SLACK_PX,
        "the row measures {expected} px for both two-line texts, drawn {row_height} px"
    );
}

/// A subfolder heading whose name needs two lines takes them and its row grows.
#[test]
fn a_subfolder_heading_takes_a_second_line_and_its_row_grows() {
    let folder = long_word();
    let names = vec![
        format!("Aster Vale/{folder}/Still Water.flac"),
        "Aster Vale/Moonrise.flac".to_owned(),
    ];
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    load_names(&app, &names, None);
    advance(64);
    let headers = in_pane(&app, "TrackListPane::header-text", 600.0);
    assert_eq!(headers.len(), 1, "one subfolder heading in the pane");
    let header = &headers[0];
    let (_x, _y, _w, header_height) = box_of(header);
    assert!(
        (header_height - 2.0 * LABEL_LINE_PX).abs() <= BOX_SLACK_PX,
        "the heading's name takes two lines, drawn {header_height} px tall"
    );
    let row = row_around(&app, header, 600.0);
    let (_rx, _ry, _rw, row_height) = box_of(&row);
    let expected = 16.0 + 2.0 * LABEL_LINE_PX + 2.0 + SMALL_LINE_PX + 4.0;
    assert!(
        (row_height - expected).abs() <= BOX_SLACK_PX,
        "the heading's row grows to {expected} px, drawn {row_height} px"
    );
    assert!(
        row_height > HEADER_ROW_PX + BOX_SLACK_PX,
        "the heading's row is taller than the one-line {HEADER_ROW_PX} px heading"
    );
}

/// Japanese,
/// Arabic,
/// Hebrew and a long word without a space take a second line at 100,
/// 130 and 200 percent.
#[test]
fn long_names_in_every_script_take_two_lines_at_each_scale() {
    let names: Vec<String> = vec![
        format!("Aster Vale/{}.flac", "夜の川を渡って長い名前の歌".repeat(4)),
        format!("Aster Vale/{}.flac", "أغنية طويلة الاسم كثيرا".repeat(4)),
        format!("Aster Vale/{}.flac", "שיר עם שם ארוך מאוד".repeat(4)),
        format!("Aster Vale/{}.flac", "Moonlight".repeat(9)),
    ];
    for factor in [1.0_f32, 1.3, 2.0] {
        let (app, _host) = fresh_window_at(NARROW_WINDOW.0, NARROW_WINDOW.1);
        load_names(&app, &names, None);
        set_text_scale(&app, factor);
        crate::ui_screen::project(&app);
        advance(64);
        let titles = in_pane(&app, "TrackListPane::title-text", 0.0);
        assert!(
            titles.len() >= names.len(),
            "every long name's title is drawn at factor {factor}"
        );
        let table = music_player::text_scale::table_for_factor(factor);
        let title_size = music_player::text_scale::scaled_px(14.0, &table);
        let line = (title_size * 1.3).max(24.0);
        for title in titles.iter().take(names.len()) {
            let (_x, _y, _w, height) = box_of(title);
            assert!(
                height > line + BOX_SLACK_PX,
                "at factor {factor} a long name takes a second line: one line is {line} px, drawn {height} px"
            );
            assert!(
                height <= 2.0 * line + BOX_SLACK_PX,
                "at factor {factor} a long name stops at two lines: two lines are {} px, drawn {height} px",
                2.0 * line
            );
        }
    }
}

/// Only a name that is cut at two lines asks for the full-name tooltip,
/// while the row's accessible label always has the whole name.
#[test]
fn only_a_cut_name_offers_the_full_name_tooltip() {
    let long = format!("Aster Vale/{}.flac", long_word().repeat(2));
    let names = vec![long.clone(), "Aster Vale/Still Water.flac".to_owned()];
    let (app, _host) = fresh_window_at(WIDE_WINDOW.0, WIDE_WINDOW.1);
    load_names(&app, &names, None);
    advance(64);
    let rows: Vec<crate::TrackListRow> = app.get_track_rows().iter().collect();
    assert_eq!(rows.len(), 2, "two rows were built into the window model");
    assert!(
        rows[0].title_wrapped && rows[0].title_cut,
        "the long word wraps past two lines and is cut, so its tooltip shows the full title"
    );
    assert!(
        !rows[1].title_wrapped && !rows[1].title_cut,
        "the fitting title stays one line and needs no tooltip"
    );
    let touchers: Vec<ElementHandle> = in_pane(&app, "TrackListPane::row-touch", 600.0);
    let labels: Vec<String> = touchers
        .iter()
        .filter_map(|touch| return touch.accessible_label())
        .map(|label| return label.to_string())
        .collect();
    assert!(
        labels
            .iter()
            .any(|label| return label.starts_with("Moonlight")),
        "the cut row still says its whole title to a screen reader: {labels:?}"
    );
}

/// A track row that starts playing keeps its height and its line break,
/// with no room kept for a bold copy.
#[test]
#[ignore = "needs Roboto Flex's grade (D218), so the bold title wraps today"]
fn a_track_row_keeps_its_height_and_its_line_break_when_its_song_starts() {
    // The title is 411 px wide at the regular weight, fitting the 411 px text box, and 425 px wide at weight 700,
    // where it would need a second line; Roboto Flex's grade keeps one width for both (D218).
    let title = "Silver river carries every lantern home again and again tonight";
    let names = vec![
        format!("Aster Vale/{title}.flac"),
        "Aster Vale/Still Water.flac".to_owned(),
    ];
    let (app, _host) = fresh_window_at(NARROW_WINDOW.0, NARROW_WINDOW.1);
    load_names(&app, &names, None);
    advance(64);
    let before_title = in_pane(&app, "TrackListPane::title-text", 0.0)
        .into_iter()
        .min_by(|left, right| return box_of(left).1.total_cmp(&box_of(right).1))
        .expect("the first row's title");
    let before_row = row_around(&app, &before_title, 0.0);
    let (_, _, _, before_title_height) = box_of(&before_title);
    let (_, _, _, before_row_height) = box_of(&before_row);
    assert!(
        (before_title_height - TITLE_LINE_PX).abs() <= BOX_SLACK_PX,
        "the title fits one line while it is not playing: {before_title_height} px"
    );
    apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(0),
            name: names[0].clone(),
            duration: 200.0,
        },
    );
    advance(64);
    let after_title = in_pane(&app, "TrackListPane::title-text", 0.0)
        .into_iter()
        .min_by(|left, right| return box_of(left).1.total_cmp(&box_of(right).1))
        .expect("the first row's title");
    let after_row = row_around(&app, &after_title, 0.0);
    let (_, _, _, after_title_height) = box_of(&after_title);
    let (_, _, _, after_row_height) = box_of(&after_row);
    assert!(
        (after_title_height - before_title_height).abs() <= BOX_SLACK_PX,
        "starting the song keeps the title's line break and height: {} px, then {} px",
        before_title_height,
        after_title_height
    );
    assert!(
        (after_row_height - before_row_height).abs() <= BOX_SLACK_PX,
        "starting the song keeps the row's height: {} px, then {} px",
        before_row_height,
        after_row_height
    );
}

/// What:
/// `ink_gaps_of_row` measures in the drawn picture how many blank rows lie above the first ink and below the last ink of one row.
/// Why:
/// the padding below the text is what a listener sees as the gap to the next song,
/// and no element reports the blank pixels.
fn ink_gaps_of_row(
    frame: &Frame,
    row: (f32, f32, f32, f32),
) -> (f32, f32) {
    let left: usize = row.0.ceil() as usize;
    let right: usize = (row.0 + row.2).floor() as usize;
    let top: usize = row.1.ceil() as usize;
    let bottom: usize = (row.1 + row.3).floor() as usize;
    let background: [u8; 3] = frame.at(left + 4, top + 2);
    let x_start: usize = left + 16;
    let x_end: usize = right - 16;
    let mut first_ink: Option<usize> = None;
    let mut last_ink: Option<usize> = None;
    for y in top..bottom {
        let inked: bool = (x_start..x_end).any(|x| {
            let pixel: [u8; 3] = frame.at(x, y);
            return pixel
                .iter()
                .zip(background.iter())
                .any(|(channel, behind)| return channel.abs_diff(*behind) > 60);
        });
        if inked {
            if first_ink.is_none() {
                first_ink = Some(y);
            }
            last_ink = Some(y);
        }
    }
    let first: usize = first_ink.expect("the row draws text ink");
    let last: usize = last_ink.expect("the row draws text ink");
    return (first as f32 - row.1, row.1 + row.3 - (last as f32 + 1.0));
}

/// A track row gives its text 12 px above and below at 100 and 200 percent,
/// in rows with and without a supporting line,
/// and only the rows whose text needs it grow past the 48 px and 72 px least heights.
#[test]
fn track_rows_keep_twelve_px_above_and_below_their_text_at_100_and_200_percent() {
    let long_title = long_word();
    let names = vec![
        "Aster Vale/Quiet Morning.flac".to_owned(),
        "Aster Vale/Still Water.flac".to_owned(),
        format!("Aster Vale/{long_title}.flac"),
        format!("Aster Vale/{long_title} Nocturne.flac"),
    ];
    let rendered = Rendered::new(1100, 760);
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    apply_update(&rendered.app, &Update::Library(paths.clone().into()));
    apply_update(&rendered.app, &Update::Queue(names.clone().into()));
    update_state(|state| {
        for index in [1_usize, 2] {
            state.measures.insert(
                paths[index].as_path(),
                TrackMeasure {
                    duration_secs: Some(200.0),
                    peak_dbtp: Some(-1.0),
                    peak_exact: true,
                },
            );
        }
    });
    apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: None,
            name: String::new(),
            duration: 0.0,
        },
    );
    for factor in [1.0_f32, 2.0] {
        set_text_scale(&rendered.app, factor);
        crate::ui_screen::project(&rendered.app);
        rendered.wait(64);
        let frame: Frame = rendered.frame();
        let table = music_player::text_scale::table_for_factor(factor);
        let title_line = (music_player::text_scale::scaled_px(14.0, &table) * 1.3).max(24.0);
        let small_line = music_player::text_scale::scaled_px(12.0, &table) * 4.0 / 3.0;
        let title_one = title_line.ceil();
        let title_two = (2.0 * title_line).ceil();
        let support_one = small_line.ceil();
        let expected_heights = [
            (12.0 + title_one + 12.0).max(48.0),
            (12.0 + title_one + 2.0 + support_one + 12.0).max(72.0),
            (12.0 + title_two + 2.0 + support_one + 12.0).max(72.0),
            (12.0 + title_two + 12.0).max(48.0),
        ];
        let mut rows: Vec<(f32, f32, f32, f32)> =
            ElementHandle::find_by_element_id(&rendered.app, "TrackListPane::item")
                .map(|element| return box_of(&element))
                .filter(|(x, _y, width, height)| {
                    return *x >= 549.0 && *width > 0.0 && *height > 0.0;
                })
                .collect();
        rows.sort_by(|left, right| return left.1.total_cmp(&right.1));
        assert_eq!(
            rows.len(),
            names.len(),
            "four track rows are drawn at {factor}"
        );
        for (index, row) in rows.iter().enumerate() {
            let expected_height: f32 = expected_heights[index];
            let (above, below) = ink_gaps_of_row(&frame, *row);
            assert!(
                (row.3 - expected_height).abs() <= BOX_SLACK_PX,
                "at {factor} row {index} is {expected_height} px tall, drawn {} px",
                row.3
            );
            assert!(
                (above - 12.0).abs() <= 7.0,
                "at {factor} row {index} leaves {above} px above its ink, expected about 12 px"
            );
            assert!(
                below >= 10.0,
                "at {factor} row {index} leaves {below} px below its ink, expected 12 px of padding and the font's own leading"
            );
            let min_height: f32 = if index == 0 || index == 3 { 48.0 } else { 72.0 };
            if expected_height > min_height {
                assert!(
                    (above - below).abs() <= 6.0,
                    "at {factor} row {index} has {above} px above and {below} px below its ink"
                );
            }
        }
    }
}
