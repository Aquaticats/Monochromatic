//! Rendered window tests of D207:
//! names in Search and in the folder picker take two lines at most,
//! end in an ellipsis on the second line when they need more,
//! keep the whole name for a screen reader,
//! and show a tooltip only while the name is cut.
//!
//! What:
//! each test builds the real window on Slint's software renderer,
//! types into Search through the window or opens the folder picker,
//! and reads the drawn boxes,
//! the pixels and the accessible labels.
//! Why:
//! whether a name takes a second line,
//! whether the second ends in dots,
//! and whether a tooltip appears
//! are properties of the window a listener meets,
//! not of a helper.

use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

use i_slint_backend_testing::ElementHandle;
use music_player::command::Update;
use slint::Model;

use crate::ui_render_support::{
    Frame,
    Rendered,
    box_of,
};
use crate::ui_test_support::{
    advance,
    chord,
};
use crate::ui_text_scale::set_text_scale;

/// An invented long folder name that needs two lines in a narrow Search page.
const LONG_FOLDER: &str =
    "Invented folder name that goes on and needs a second line to fit every word";
/// An invented long track title that needs two lines in a narrow Search page.
const LONG_TITLE: &str =
    "Invented long song title that goes on and needs a second line to fit every word";
/// An invented long folder name that needs more than two lines in the picker.
const LONG_PICKER_NAME: &str = "An invented folder name that keeps going across the picker and needs more than two lines to show all of its words and continues with another invented phrase so that even at the default size it needs a third line to show the rest of it";
/// An invented picker name that fits in two lines but is wider than one.
const TWO_LINE_PICKER_NAME: &str =
    "An invented folder name that is just long enough to need two lines in the picker";
/// An invented long word with no space that needs more than two lines.
const LONG_WORD: &str = "InventedNoSpaceWordThatHasToWrapAcrossTheWholePaneAndStillNeedsMoreThanTwoLinesAndEvenMoreLettersToMakeTheSingleWordLongEnoughToNeedAThirdLine";
/// An invented Japanese name that needs more than two lines.
const LONG_JAPANESE: &str = "夜明けの向こう側にある長い名前の曲を想像して作ったとても長い架空のタイトルですそして長い夜が明けて新しい朝が来るまでこの曲は静かに流れ続けるでしょう";
/// An invented Arabic name that needs more than two lines.
const LONG_ARABIC: &str = "عنوان أغنية خيالي طويل جدا يحتاج إلى أكثر من سطرين لكي تظهر كل كلماته على الشاشة وتستمر الكلمات الطويلة في السطور حتى تحتاج إلى أكثر من سطرين كاملين";
/// An invented Hebrew name that needs more than two lines.
const LONG_HEBREW: &str = "שם תיקייה מומצא ארוך מאוד שצריך יותר משתי שורות כדי להראות את כל המילים שלו וממשיך הלאה עם עוד מילים ארוכות עד שהוא צריך יותר משתי שורות מלאות";

/// How long a test waits for the Search service's answer.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;
/// How long a pointer rests before Slint shows its tooltip.
const TOOLTIP_WAIT_MS: u64 = 2000;
/// Channel difference from the background that counts as drawn ink.
const INK_DIFFERENCE: u8 = 60;

/// What:
/// `library_updates` builds the two updates for a list of display names.
/// Why:
/// Search and the folder picker show what the engine reports.
fn library_updates(names: &[String]) -> (Update, Update) {
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    return (
        Update::Library(paths.into()),
        Update::Queue(names.to_vec().into()),
    );
}

/// What:
/// `pump_search` applies the Search service's waiting answers until the window has rows.
/// Why:
/// the software renderer runs no event loop,
/// so the test delivers the answers itself.
fn pump_search_until(
    rendered: &Rendered,
    inbox: &Arc<Mutex<Vec<music_player::search_service::SearchAnswer>>>,
    done: impl Fn(&crate::AppWindow) -> bool,
) {
    let deadline: Instant = Instant::now() + PATIENCE;
    loop {
        let waiting: Vec<music_player::search_service::SearchAnswer> = match inbox.lock() {
            Ok(mut held) => std::mem::take(&mut *held),
            Err(_) => Vec::new(),
        };
        for answer in waiting {
            crate::ui_search_apply::apply_answer(&rendered.app, answer);
        }
        if done(&rendered.app) {
            rendered.wait(200);
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the Search service never reached the expected state"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
/// `pump_search` applies waiting answers until the window has rows.
/// Why:
/// a first query starts on an empty rows model.
fn pump_search(
    rendered: &Rendered,
    inbox: &Arc<Mutex<Vec<music_player::search_service::SearchAnswer>>>,
) {
    pump_search_until(rendered, inbox, |app| {
        return app.get_search_rows().row_count() > 0;
    });
}

/// What:
/// `search_rendered` builds a window,
/// loads the names,
/// installs the Search service and shows `query`.
/// Why:
/// every case starts from the real Search page with what a typed query shows.
fn search_rendered(
    width: usize,
    names: &[String],
    query: &str,
    scale: f32,
) -> (
    Rendered,
    Arc<Mutex<Vec<music_player::search_service::SearchAnswer>>>,
) {
    let rendered = Rendered::new(width, 900);
    let inbox: Arc<Mutex<Vec<music_player::search_service::SearchAnswer>>> =
        Arc::new(Mutex::new(Vec::new()));
    let sink: Arc<Mutex<Vec<music_player::search_service::SearchAnswer>>> = Arc::clone(&inbox);
    crate::ui_search::install(&rendered.app, move |answer| {
        if let Ok(mut held) = sink.lock() {
            held.push(answer);
        }
    });
    let (library, queue) = library_updates(names);
    crate::ui_screen::apply_update(&rendered.app, &library);
    crate::ui_screen::apply_update(&rendered.app, &queue);
    advance(64);
    set_text_scale(&rendered.app, scale);
    rendered.app.invoke_open_search();
    chord(&rendered.app, &["Ctrl"], "f");
    rendered.app.invoke_search_query_edited(query.into());
    pump_search(&rendered, &inbox);
    return (rendered, inbox);
}

/// What:
/// `visible_boxes` gives the boxes of visible elements with `id`.
/// Why:
/// a hidden copy in the other layout has zero width and is skipped.
fn visible_boxes(
    rendered: &Rendered,
    id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_id(&rendered.app, id)
        .map(|element| return box_of(&element))
        .filter(|(_x, _y, width, height)| return *width > 0.0 && *height > 0.0)
        .collect();
}

/// What:
/// `row_box_with_label_prefix` gives the box of the Search row whose accessible label starts with `prefix`.
/// Why:
/// the ranking order decides which row is first,
/// so a case finds its row by its spoken name.
fn row_box_with_label_prefix(
    rendered: &Rendered,
    prefix: &str,
) -> (f32, f32, f32, f32) {
    for element in ElementHandle::find_by_element_id(&rendered.app, "SearchPage::row-touch") {
        let Some(label) = element.accessible_label() else {
            continue;
        };
        if label.starts_with(prefix) && box_of(&element).2 > 0.0 {
            return box_of(&element);
        }
    }
    panic!("no Search row is spoken starting with {prefix:?}");
}

/// What:
/// `lines_in_row` gives the distinct top edges of the visible text boxes of one id inside a row.
/// Why:
/// a name that takes two lines draws its pieces at two different heights.
fn lines_in_row(
    rendered: &Rendered,
    ids: &[&str],
    row: (f32, f32, f32, f32),
) -> Vec<f32> {
    let mut tops: Vec<f32> = ids
        .iter()
        .flat_map(|id| return visible_boxes(rendered, id))
        .filter(|(_x, y, _width, height)| {
            return *y >= row.1 - 1.0 && *y + *height <= row.1 + row.3 + 1.0;
        })
        .map(|(_x, y, _width, _height)| return y)
        .collect();
    tops.sort_by(|left, right| return left.total_cmp(right));
    tops.dedup_by(|left, right| return (*left - *right).abs() < 2.0);
    return tops;
}

/// What:
/// `ink_bands` groups the rows of a box that hold ink into consecutive vertical bands.
/// Why:
/// one text line is one band and two text lines are two bands with a blank gap between them.
fn dominant_color(
    frame: &Frame,
    box_: (f32, f32, f32, f32),
) -> [u8; 3] {
    let left: usize = box_.0.max(0.0).ceil() as usize;
    let right: usize = (box_.0 + box_.2).max(0.0).floor() as usize;
    let top: usize = box_.1.max(0.0).ceil() as usize;
    let bottom: usize = (box_.1 + box_.3).max(0.0).floor() as usize;
    let mut counts: Vec<([u8; 3], usize)> = Vec::new();
    for y in top..bottom {
        for x in left..right {
            let pixel: [u8; 3] = frame.at(x, y);
            if let Some(entry) = counts.iter_mut().find(|entry| return entry.0 == pixel) {
                entry.1 += 1;
            } else {
                counts.push((pixel, 1));
            }
        }
    }
    counts.sort_by_key(|entry| return std::cmp::Reverse(entry.1));
    return counts
        .first()
        .map(|entry| return entry.0)
        .unwrap_or([0, 0, 0]);
}

fn ink_bands(
    frame: &Frame,
    box_: (f32, f32, f32, f32),
) -> Vec<(usize, usize)> {
    let left: usize = box_.0.max(0.0).ceil() as usize;
    let right: usize = (box_.0 + box_.2).max(0.0).floor() as usize;
    let top: usize = box_.1.max(0.0).ceil() as usize;
    let bottom: usize = (box_.1 + box_.3).max(0.0).floor() as usize;
    let background: [u8; 3] = dominant_color(frame, box_);
    let mut bands: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<(usize, usize)> = None;
    for y in top..bottom {
        let inked: bool = (left..right).any(|x| {
            let pixel: [u8; 3] = frame.at(x, y);
            return pixel
                .iter()
                .zip(background.iter())
                .any(|(a, b)| return a.abs_diff(*b) > INK_DIFFERENCE);
        });
        match (inked, open) {
            (true, Some((start, _end))) => open = Some((start, y)),
            (true, None) => open = Some((y, y)),
            (false, Some((start, end))) => {
                bands.push((start, end));
                open = None;
            }
            (false, None) => {}
        }
    }
    if let Some(band) = open {
        bands.push(band);
    }
    return bands;
}

/// What:
/// `ends_in_dots` tells whether the ink of a box ends in the few rows of an ellipsis rather than a whole letter.
/// Why:
/// capital letters fill the height of a line,
/// while the dots of an ellipsis fill only its baseline rows.
fn ends_in_dots(
    frame: &Frame,
    box_: (f32, f32, f32, f32),
) -> bool {
    let left: usize = box_.0.max(0.0).ceil() as usize;
    let right: usize = (box_.0 + box_.2).max(0.0).floor() as usize;
    let top: usize = box_.1.max(0.0).ceil() as usize;
    let bottom: usize = (box_.1 + box_.3).max(0.0).floor() as usize;
    let background: [u8; 3] = dominant_color(frame, box_);
    let ink_at = |x: usize, y: usize| {
        let pixel: [u8; 3] = frame.at(x, y);
        return pixel
            .iter()
            .zip(background.iter())
            .any(|(a, b)| return a.abs_diff(*b) > INK_DIFFERENCE);
    };
    let leftmost: Option<usize> = (left..right).find(|x| {
        return (top..bottom).any(|y| return ink_at(*x, y));
    });
    let rightmost: Option<usize> = (left..right).rev().find(|x| {
        return (top..bottom).any(|y| return ink_at(*x, y));
    });
    let dots_at_edge = |edge_start: usize, edge_end: usize| {
        let dot_rows: usize = (top..bottom)
            .filter(|y| return (edge_start..=edge_end).any(|x| return ink_at(x, *y)))
            .count();
        return dot_rows <= 4;
    };
    if let Some(end) = rightmost
        && dots_at_edge(end.saturating_sub(9).max(left), end)
    {
        return true;
    }
    if let Some(start) = leftmost
        && dots_at_edge(start, (start + 9).min(right - 1))
    {
        return true;
    }
    return false;
}

/// What:
/// `dots_report` describes the ink columns of a box for a failing ellipsis check.
/// Why:
/// a failed pixel check needs the ink edges and their row counts to tell a letter from dots.
fn dots_report(
    frame: &Frame,
    box_: (f32, f32, f32, f32),
) -> String {
    let left: usize = box_.0.max(0.0).ceil() as usize;
    let right: usize = (box_.0 + box_.2).max(0.0).floor() as usize;
    let top: usize = box_.1.max(0.0).ceil() as usize;
    let bottom: usize = (box_.1 + box_.3).max(0.0).floor() as usize;
    let background: [u8; 3] = dominant_color(frame, box_);
    let ink_at = |x: usize, y: usize| {
        let pixel: [u8; 3] = frame.at(x, y);
        return pixel
            .iter()
            .zip(background.iter())
            .any(|(a, b)| return a.abs_diff(*b) > INK_DIFFERENCE);
    };
    let columns: Vec<usize> = (left..right)
        .filter(|x| return (top..bottom).any(|y| return ink_at(*x, y)))
        .collect();
    let Some(&first) = columns.first() else {
        return "no ink".to_owned();
    };
    let Some(&last) = columns.last() else {
        return "no ink".to_owned();
    };
    let rows_of = |start: usize, end: usize| -> usize {
        return (top..bottom)
            .filter(|y| return (start..=end).any(|x| return ink_at(x, *y)))
            .count();
    };
    return format!(
        "ink columns {first}..{last}, left rows {}, right rows {}",
        rows_of(first, (first + 9).min(right - 1)),
        rows_of(last.saturating_sub(9).max(left), last)
    );
}

/// What:
/// `tip_showing` tells whether the player's tip surface is drawn on screen.
/// Why:
/// a tooltip is a popup the testing window still reports in its element tree.
fn tip_showing(rendered: &Rendered) -> bool {
    return ElementHandle::find_by_element_type_name(&rendered.app, "Tip")
        .any(|tip| return tip.size().width > 1.0 && tip.size().height > 1.0);
}

#[test]
fn a_search_result_name_and_folder_take_a_second_line_at_each_scale() {
    let names: Vec<String> = vec![
        format!("{LONG_FOLDER}/{LONG_TITLE}.mp3"),
        "Fits/Invented short.mp3".to_owned(),
    ];
    let (rendered, inbox) = search_rendered(443, &names, "invented", 1.0);
    let spoken_long: String = format!("{LONG_TITLE}, Track, {LONG_FOLDER}");
    for factor in [1.0_f32, 1.3, 2.0] {
        set_text_scale(&rendered.app, factor);
        rendered.app.invoke_search_query_edited("invented".into());
        pump_search(&rendered, &inbox);
        let row = row_box_with_label_prefix(&rendered, LONG_TITLE);
        assert!(
            row.3 > 72.0,
            "at {factor} the row with a two-line name is taller than 72 px, is {}",
            row.3
        );
        let title_lines = lines_in_row(
            &rendered,
            &["SearchPage::title-text", "SearchPage::title-second-text"],
            row,
        );
        assert!(
            title_lines.len() >= 2,
            "at {factor} the long name draws on two lines, tops {title_lines:?} in row {:?}",
            row
        );
        let parent_lines = lines_in_row(
            &rendered,
            &["SearchPage::parent-text", "SearchPage::parent-second-text"],
            row,
        );
        assert!(
            parent_lines.len() >= 2,
            "at {factor} the long folder draws on two lines, tops {parent_lines:?} in row {:?}",
            row
        );
        for id in ["SearchPage::title-text", "SearchPage::title-second-text"] {
            for (x, _y, width, _height) in visible_boxes(&rendered, id) {
                assert!(
                    x + width <= 443.0 + 0.5,
                    "at {factor} a title piece ends inside the page, at {}",
                    x + width
                );
            }
        }
        let labels: Vec<String> =
            ElementHandle::find_by_element_id(&rendered.app, "SearchPage::row-touch")
                .filter_map(|element| {
                    return element
                        .accessible_label()
                        .map(|label| return label.to_string());
                })
                .collect();
        assert!(
            labels.contains(&spoken_long),
            "at {factor} a screen reader hears the whole name and folder: {labels:?}"
        );
    }
}

#[test]
fn a_long_word_japanese_arabic_and_hebrew_names_take_two_lines_and_end_in_dots() {
    let names: Vec<String> = vec![
        format!("Folder/{LONG_WORD}.mp3"),
        format!("Folder/{LONG_JAPANESE}.mp3"),
        format!("Folder/{LONG_ARABIC}.mp3"),
        format!("Folder/{LONG_HEBREW}.mp3"),
    ];
    let (rendered, inbox) = search_rendered(443, &names, "Invented", 1.0);
    for (query, full_name) in [
        ("Invented", LONG_WORD),
        ("夜明け", LONG_JAPANESE),
        ("عنوان", LONG_ARABIC),
        ("שם", LONG_HEBREW),
    ] {
        rendered.app.invoke_search_query_edited(query.into());
        pump_search_until(&rendered, &inbox, |app| {
            let rows = app.get_search_rows();
            return (0..rows.row_count()).any(|position| {
                return rows
                    .row_data(position)
                    .is_some_and(|row| return row.title_full.starts_with(full_name));
            });
        });
        let row = row_box_with_label_prefix(&rendered, full_name);
        let title_lines = lines_in_row(
            &rendered,
            &["SearchPage::title-text", "SearchPage::title-second-text"],
            row,
        );
        assert!(
            title_lines.len() >= 2,
            "{query}: the long name draws on two lines, tops {title_lines:?} in row {:?}",
            row
        );
        let mut boxes: Vec<(f32, f32, f32, f32)> =
            ["SearchPage::title-text", "SearchPage::title-second-text"]
                .iter()
                .flat_map(|id| return visible_boxes(&rendered, id))
                .collect();
        boxes.retain(|(_x, y, _width, height)| {
            return *y >= row.1 - 1.0 && *y + *height <= row.1 + row.3 + 1.0;
        });
        let second_top: f32 = *title_lines
            .last()
            .expect("the long name has a second line top");
        let second_box = boxes
            .iter()
            .filter(|(_x, y, _width, _height)| return (*y - second_top).abs() < 2.0)
            .max_by(|left, right| return (left.0 + left.2).total_cmp(&(right.0 + right.2)))
            .copied()
            .expect("a piece is drawn on the second line");
        let frame = rendered.frame();
        assert!(
            ends_in_dots(&frame, second_box),
            "{query}: the second line ends in an ellipsis, box {second_box:?}: {}",
            dots_report(&frame, second_box)
        );
        let spoken: String = format!("{full_name}, Track, Folder");
        let labels: Vec<String> =
            ElementHandle::find_by_element_id(&rendered.app, "SearchPage::row-touch")
                .filter_map(|element| {
                    return element
                        .accessible_label()
                        .map(|label| return label.to_string());
                })
                .collect();
        assert!(
            labels.contains(&spoken),
            "{query}: a screen reader hears the whole name: {labels:?}"
        );
    }
}

#[test]
fn a_search_tooltip_shows_only_while_a_name_is_cut() {
    let long_cut_title: String = format!("Invented {LONG_WORD}");
    let names: Vec<String> = vec![
        format!("Folder/{long_cut_title}.mp3"),
        "Folder/Invented short.mp3".to_owned(),
    ];
    let (rendered, _inbox) = search_rendered(443, &names, "Invented", 1.0);
    let cut_row = row_box_with_label_prefix(&rendered, long_cut_title.as_str());
    rendered.move_pointer_to(cut_row.0 + cut_row.2 / 2.0, cut_row.1 + cut_row.3 / 2.0);
    rendered.wait(TOOLTIP_WAIT_MS);
    assert!(
        tip_showing(&rendered),
        "a cut Search name shows the full-name tooltip"
    );
    let short_row = row_box_with_label_prefix(&rendered, "Invented short");
    rendered.move_pointer_to(
        short_row.0 + short_row.2 / 2.0,
        short_row.1 + short_row.3 / 2.0,
    );
    rendered.wait(TOOLTIP_WAIT_MS);
    assert!(
        !tip_showing(&rendered),
        "a Search name that fits shows no tooltip"
    );
}

#[test]
fn the_playing_songs_title_keeps_its_height_and_line_break_when_it_starts() {
    let long: String = format!("{LONG_TITLE}.mp3");
    let names: Vec<String> = vec![format!("Folder/{long}")];
    let (rendered, inbox) = search_rendered(443, &names, "invented", 1.0);
    let before = row_box_with_label_prefix(&rendered, LONG_TITLE);
    let before_lines = lines_in_row(
        &rendered,
        &["SearchPage::title-text", "SearchPage::title-second-text"],
        before,
    );
    assert!(
        before_lines.len() >= 2,
        "the long title takes two lines before it plays: {before_lines:?}"
    );
    let (library, queue) = library_updates(&names);
    crate::ui_screen::apply_update(&rendered.app, &library);
    crate::ui_screen::apply_update(&rendered.app, &queue);
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: Some(0),
            name: long,
            duration: 200.0,
        },
    );
    rendered.app.invoke_search_query_edited("invented".into());
    pump_search_until(&rendered, &inbox, |app| {
        let rows = app.get_search_rows();
        return (0..rows.row_count()).any(|position| {
            return rows
                .row_data(position)
                .is_some_and(|row| return row.current);
        });
    });
    rendered.wait(100);
    let after = row_box_with_label_prefix(&rendered, LONG_TITLE);
    let after_lines = lines_in_row(
        &rendered,
        &["SearchPage::title-text", "SearchPage::title-second-text"],
        after,
    );
    assert!(
        (after.3 - before.3).abs() < 0.6,
        "the row keeps its height when its song starts: before {}, after {}",
        before.3,
        after.3
    );
    assert_eq!(
        after_lines, before_lines,
        "the row keeps its line break when its song starts"
    );
}

#[test]
fn a_folder_picker_name_takes_a_second_line_and_a_taller_row_at_a_larger_text() {
    let names: Vec<String> = vec![
        format!("{LONG_PICKER_NAME}/01 Song.mp3"),
        format!("{TWO_LINE_PICKER_NAME}/01 Song.mp3"),
        "Fits/01 Song.mp3".to_owned(),
    ];
    let rendered = Rendered::new(443, 900);
    let (library, queue) = library_updates(&names);
    crate::ui_screen::apply_update(&rendered.app, &library);
    crate::ui_screen::apply_update(&rendered.app, &queue);
    advance(64);
    rendered.app.invoke_toggle_picker(false);
    advance(300);
    let long_row = picker_row_box(&rendered, LONG_PICKER_NAME);
    let short_row = picker_row_box(&rendered, "Fits");
    assert!(
        (long_row.3 - 48.0).abs() < 0.6,
        "at 100 percent two lines fit the 48 px target, is {}",
        long_row.3
    );
    let frame = rendered.frame();
    let bands = ink_bands(
        &frame,
        (long_row.0 + 4.0, long_row.1, long_row.2 - 8.0, long_row.3),
    );
    assert!(
        bands.len() >= 2,
        "the long folder name draws on two lines, bands {bands:?}"
    );
    let last_band = *bands.last().expect("the long name has ink");
    let second_line_box = (
        long_row.0 + 4.0,
        last_band.0 as f32,
        long_row.2 - 8.0,
        (last_band.1 - last_band.0 + 1) as f32,
    );
    assert!(
        ends_in_dots(&frame, second_line_box),
        "the second line of the folder name ends in an ellipsis, box {second_line_box:?}, bands {bands:?}, row {long_row:?}, report {}",
        dots_report(&frame, second_line_box)
    );
    rendered.move_pointer_to(long_row.0 + long_row.2 / 2.0, long_row.1 + long_row.3 / 2.0);
    rendered.wait(TOOLTIP_WAIT_MS);
    assert!(
        tip_showing(&rendered),
        "a cut folder name shows the full-name tooltip"
    );
    let two_line_row = picker_row_box(&rendered, TWO_LINE_PICKER_NAME);
    rendered.move_pointer_to(
        two_line_row.0 + two_line_row.2 / 2.0,
        two_line_row.1 + two_line_row.3 / 2.0,
    );
    rendered.wait(TOOLTIP_WAIT_MS);
    assert!(
        !tip_showing(&rendered),
        "a folder name that fits in two lines shows no tooltip"
    );
    rendered.move_pointer_to(
        short_row.0 + short_row.2 / 2.0,
        short_row.1 + short_row.3 / 2.0,
    );
    rendered.wait(TOOLTIP_WAIT_MS);
    assert!(
        !tip_showing(&rendered),
        "a folder name that fits one line shows no tooltip"
    );
    for factor in [1.3_f32, 2.0] {
        set_text_scale(&rendered.app, factor);
        crate::ui_screen::project(&rendered.app);
        advance(64);
        let grown = picker_row_box(&rendered, LONG_PICKER_NAME);
        assert!(
            grown.3 > 48.0 + 0.5,
            "at {factor} a two-line folder name has a taller row than 48 px, is {}",
            grown.3
        );
        let short = picker_row_box(&rendered, "Fits");
        assert!(
            grown.3 > short.3,
            "at {factor} the two-line name is taller than the one-line name: {} against {}",
            grown.3,
            short.3
        );
        // The bar under the chosen folder lies on the row's lower edge and not across the second line.
        rendered.app.set_current_folder(LONG_PICKER_NAME.into());
        advance(64);
        let chosen = picker_row_box(&rendered, LONG_PICKER_NAME);
        let bars: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&rendered.app, "FolderPickerPane::selection-bar")
                .collect();
        assert_eq!(bars.len(), 1, "one folder is chosen at {factor}");
        let bar_end = bars[0].absolute_position().y + bars[0].size().height;
        assert!(
            (bar_end - (chosen.1 + chosen.3)).abs() < 0.6,
            "at {factor} the bar ends at {bar_end} and its row at {}",
            chosen.1 + chosen.3
        );
    }
}

/// What:
/// `picker_row_box` gives the box of the picker row whose accessible label starts with `prefix`.
/// Why:
/// the flow's placements move with the text scale,
/// so a test finds its row by its full spoken name.
fn picker_row_box(
    rendered: &Rendered,
    prefix: &str,
) -> (f32, f32, f32, f32) {
    for element in ElementHandle::find_by_element_id(&rendered.app, "FolderPickerPane::name-touch")
    {
        let Some(label) = element.accessible_label() else {
            continue;
        };
        if label.starts_with(prefix) && box_of(&element).2 > 0.0 {
            return box_of(&element);
        }
    }
    panic!("no picker row is spoken starting with {prefix:?}");
}
