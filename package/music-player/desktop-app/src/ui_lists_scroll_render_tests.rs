//! Rendered tests of the first frame after a move of the desktop song list.
//!
//! What:
//! each test drives the real window on Slint's software renderer through one kind of
//! scroll or jump,
//! draws the very next frame,
//! and checks that every row in view is drawn
//! at its place with its own label and ink.
//! Why:
//! the row slots follow the list's first row,
//! and a first row updated after the frame
//! would leave the first picture showing old rows or empty places.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use std::path::PathBuf;

use i_slint_backend_testing::ElementHandle;
use i_slint_core::input::TouchPhase;
use i_slint_core::lengths::LogicalPoint;
use music_player::command::Update;
use music_player::keymap::ShortcutAction;
use search_core::search_results::{
    SearchResult,
    SearchResultKind,
};
use slint::platform::{
    InternalEvent,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    LogicalSize,
};

use crate::ui_render_support::{
    Frame,
    Rendered,
};
use crate::ui_screen::{
    apply_update,
    project,
    read_state,
    update_state,
};
use crate::ui_screen_rows::ListRow;
use crate::ui_screen_scroll::row_at_px;
use crate::ui_screen_view::Route;
use crate::ui_test_shortcuts::press;
use crate::ui_test_support::{
    RecordingHost,
    tap,
};
use crate::{
    AppWindow,
    TrackLayout,
};

/// One frame of a 60 Hz screen,
/// in whole milliseconds.
const FRAME_MS: u64 = 16;
/// Width of the ordinary unfolded test window.
const WIDTH: usize = 1200;
/// Height of the ordinary unfolded test window.
const HEIGHT: usize = 800;
/// Width of a window narrow enough for the folded layout.
const FOLDED_WIDTH: usize = 443;
/// Width of the unfolded test window that folds and widens again.
const FORM_WIDTH: usize = 800;
/// Height of the window that folds and widens again.
const FORM_HEIGHT: usize = 700;

/// What:
/// `one_folder` names `count` tracks of one folder.
/// Why:
/// a folder of short titles gives rows of one 48 px height.
fn one_folder(count: usize) -> Vec<String> {
    return (0..count)
        .map(|number| return format!("Big/Track {number:05}.mp3"))
        .collect();
}

/// What:
/// `paths_of` gives the invented absolute paths of `names`.
/// Why:
/// the window updates carry the queue's names beside its shared paths.
fn paths_of(names: &[String]) -> Vec<PathBuf> {
    return names
        .iter()
        .map(|name| return PathBuf::from("/invented-library").join(name))
        .collect();
}

/// What:
/// `shown_rendered` builds a software-rendered window of one folder with `playing` current,
/// and draws its first frame.
/// Why:
/// the frame tests need the real window and its first drawn picture.
fn shown_rendered(
    width: usize,
    height: usize,
    names: &[String],
    playing: Option<usize>,
) -> Rendered {
    let rendered = Rendered::new(width, height);
    apply_update(&rendered.app, &Update::Library(paths_of(names).into()));
    apply_update(&rendered.app, &Update::Queue(names.to_vec().into()));
    match playing {
        Some(index) => apply_update(
            &rendered.app,
            &Update::NowPlaying {
                index: Some(index),
                name: names[index].clone(),
                duration: 200.0,
            },
        ),
        None => apply_update(
            &rendered.app,
            &Update::NowPlaying {
                index: None,
                name: String::new(),
                duration: 0.0,
            },
        ),
    }
    // Let the first restore timer finish before a test moves the list.
    rendered.wait(80);
    let _initial: Frame = rendered.frame_image_after(FRAME_MS);
    return rendered;
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
/// Why:
/// the checks place rows from the drawn pane and compare their boxes with the layout.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `pane_box` gives the box of the track list pane that is on screen.
/// Why:
/// the other form's hidden pane still exists in the tree,
/// and the side that is shown is told apart by the window's width.
fn pane_box(app: &AppWindow) -> (f32, f32, f32, f32) {
    let logical_width: f32 = app.window().size().width as f32 / app.window().scale_factor();
    let unfolded: bool = logical_width >= 600.0;
    let mut found: Vec<(f32, f32, f32, f32)> =
        ElementHandle::find_by_element_type_name(app, "TrackListPane")
            .map(|pane| return box_of(&pane))
            .filter(|(_x, _y, width, height)| return *width > 0.0 && *height > 0.0)
            .filter(|(x, _y, _width, _height)| return if unfolded { *x > 1.0 } else { *x <= 1.0 })
            .collect();
    assert_eq!(
        found.len(),
        1,
        "one track list pane is on screen at width {logical_width}, found {found:?}"
    );
    return found.remove(0);
}

/// What:
/// `label_of` gives the accessible label a track row shows for `row`.
/// Why:
/// the check compares the drawn rows' labels with the shown list's rows.
fn label_of(row: &ListRow) -> String {
    if row.supporting.is_empty() {
        return row.title.clone();
    }
    return format!("{}, {}", row.title, row.supporting);
}

/// What:
/// `assert_rows_are_drawn` checks one drawn frame against the list's geometry at its scroll offset.
/// Why:
/// a stale first row draws old labels at old places or leaves a gap,
/// while the intended rows sit at their published tops with their title ink in view.
fn assert_rows_are_drawn(
    rendered: &Rendered,
    frame: &Frame,
    context: &str,
) {
    let app: &AppWindow = &rendered.app;
    let (left, top, width, height) = pane_box(app);
    let offset: f32 = (-app.global::<TrackLayout>().get_scroll_y()).max(0.0);
    let rows: Vec<ListRow> = read_state(|state| return state.shown_rows.clone());
    let tops: Vec<f32> = crate::ui_lists::published_tops();
    let first: usize = if rows.is_empty() {
        0
    } else {
        row_at_px(&tops, offset)
    };
    let mut drawn: Vec<(String, f32, f32)> = Vec::new();
    for element in ElementHandle::find_by_element_id(app, "SongRow::row-touch") {
        let (x, y, row_width, row_height) = box_of(&element);
        if row_width <= 0.0 || row_height <= 0.0 || (x - left).abs() > 0.5 {
            continue;
        }
        if y + row_height <= top + 0.5 || y >= top + height - 0.5 {
            continue;
        }
        let label: String = element.accessible_label().unwrap_or_default().to_string();
        drawn.push((label, y, row_height));
    }
    let mut expected: Vec<usize> = Vec::new();
    let mut position: usize = first;
    while position < rows.len()
        && tops.get(position).copied().unwrap_or(f32::INFINITY) < offset + height - 0.5
    {
        expected.push(position);
        position += 1;
    }
    for &index in &expected {
        let row: &ListRow = &rows[index];
        let expected_top: f32 = top + tops[index] - offset;
        let expected_label: String = label_of(row);
        let found = drawn.iter().find(|(label, y, _height)| {
            return label == &expected_label && (y - expected_top).abs() < 1.0;
        });
        assert!(
            found.is_some(),
            "{context}: row {index} {expected_label:?} belongs at y {expected_top:.1} \
             (offset {offset:.1}, pane top {top:.1}, first row {first}); drawn rows: {drawn:?}"
        );
        let band_top: f32 = expected_top + 12.0;
        let band_bottom: f32 = expected_top + 36.0;
        if band_top >= top && band_bottom <= top + height {
            let y_middle: usize = ((band_top + band_bottom) / 2.0) as usize;
            let background_x: usize = (left + width - 20.0).max(left) as usize;
            let background: [u8; 3] = frame.at(background_x, y_middle);
            let text_left: usize = (left + 16.0) as usize;
            let text_right: usize = (left + 16.0 + 300.0).min(left + width - 20.0) as usize;
            let mut ink: usize = 0;
            for y in band_top.ceil() as usize..band_bottom.floor() as usize {
                for x in text_left..text_right {
                    let pixel = frame.pixels[y * frame.width + x];
                    let rgb_pixel = [pixel.r, pixel.g, pixel.b];
                    if rgb_pixel
                        .iter()
                        .zip(background.iter())
                        .any(|(a, b)| return a.abs_diff(*b) > 60)
                    {
                        ink += 1;
                    }
                }
            }
            assert!(
                ink > 0,
                "{context}: row {index} {expected_label:?} has no drawn title at y {expected_top:.1}"
            );
        }
    }
    for (label, y, _height) in &drawn {
        let matches = expected.iter().any(|&index| {
            return label_of(&rows[index]) == *label
                && (y - (top + tops[index] - offset)).abs() < 1.0;
        });
        assert!(
            matches,
            "{context}: drawn row {label:?} at y {y:.1} is not at its place in the list \
             (offset {offset:.1}, first row {first}); expected {expected:?}"
        );
    }
}

/// What:
/// `touch` sends one touch point event to the window.
/// Why:
/// the touch drag and fling are the real finger gestures the Flickable handles.
fn touch(
    rendered: &Rendered,
    id: i32,
    x: f32,
    y: f32,
    phase: TouchPhase,
) {
    let event = InternalEvent::Touch {
        id,
        position: LogicalPoint::new(x, y),
        phase,
        event_time: None,
        history: Default::default(),
    };
    rendered
        .app
        .window()
        .dispatch_event(WindowEvent::internal(event));
}

#[test]
fn no_first_frame_after_a_wheel_step_touch_drag_or_fling_shows_an_empty_or_wrong_row() {
    let names: Vec<String> = one_folder(300);
    let rendered = shown_rendered(WIDTH, HEIGHT, &names, None);
    let x: f32 = 900.0;
    let y: f32 = 300.0;
    let before: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    rendered
        .app
        .window()
        .dispatch_event(WindowEvent::PointerMoved {
            position: LogicalPosition::new(x, y),
        });
    rendered
        .app
        .window()
        .dispatch_event(WindowEvent::PointerScrolled {
            position: LogicalPosition::new(x, y),
            delta_x: 0.0,
            delta_y: -120.0,
        });
    let wheel_frame: Frame = rendered.frame_image_after(FRAME_MS);
    let after: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    assert!(
        after < before - 1.0,
        "the wheel moved the list from {before} to {after}"
    );
    assert_rows_are_drawn(&rendered, &wheel_frame, "first frame of a wheel step");

    rendered.wait(400);
    let before_touch: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    touch(&rendered, 1, x, y, TouchPhase::Started);
    let touch_start_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(
        &rendered,
        &touch_start_frame,
        "frame when a touch drag starts",
    );
    touch(&rendered, 1, x, y - 40.0, TouchPhase::Moved);
    let touch_move_frame: Frame = rendered.frame_image_after(FRAME_MS);
    let dragged: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    assert!(
        dragged < before_touch - 1.0,
        "the touch drag moved the list from {before_touch} to {dragged}"
    );
    assert_rows_are_drawn(
        &rendered,
        &touch_move_frame,
        "first frame of a touch drag move",
    );
    rendered.wait(FRAME_MS);
    touch(&rendered, 1, x, y - 100.0, TouchPhase::Moved);
    let touch_second_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(
        &rendered,
        &touch_second_frame,
        "first frame of a second touch drag move",
    );
    let before_release: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    touch(&rendered, 1, x, y - 100.0, TouchPhase::Ended);
    let fling_frame: Frame = rendered.frame_image_after(FRAME_MS);
    let flung: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    assert!(
        flung < before_release - 0.1,
        "the release flung the list from {before_release} to {flung}"
    );
    assert_rows_are_drawn(&rendered, &fling_frame, "first frame of a touch fling");
    rendered.wait(800);
    let settled_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(
        &rendered,
        &settled_frame,
        "settled frame after a touch fling",
    );
}

#[test]
fn after_a_wheel_step_the_row_under_a_resting_pointer_is_the_shaded_one() {
    let names: Vec<String> = one_folder(300);
    let rendered = shown_rendered(WIDTH, HEIGHT, &names, None);
    let x: f32 = 900.0;
    let y: f32 = 300.0;
    let position = LogicalPosition::new(x, y);
    let window = rendered.app.window();
    window.dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    rendered.wait(200);
    // Two and a half rows, so that the pointer rests on another row than before.
    window.dispatch_event(WindowEvent::PointerScrolled {
        position,
        delta_x: 0.0,
        delta_y: -120.0,
    });
    // The shade fades in; the pointer does not move again.
    rendered.wait(200);
    let frame: Frame = rendered.frame_image_after(FRAME_MS);
    let (_left, top, _width, height) = pane_box(&rendered.app);
    let offset: f32 = -rendered.app.global::<TrackLayout>().get_scroll_y();
    let tops: Vec<f32> = crate::ui_lists::published_tops();
    let under_pointer: usize = row_at_px(&tops, offset + y - top);
    let shaded: [u8; 3] = frame.at(x as usize, y as usize);
    let mut compared: usize = 0;
    for (index, row_top) in tops.iter().enumerate() {
        let middle: f32 = top + row_top - offset + 24.0;
        if index == under_pointer || middle < top || middle >= top + height {
            continue;
        }
        compared += 1;
        assert_ne!(
            frame.at(x as usize, middle as usize),
            shaded,
            "row {index} looks like row {under_pointer}, the one under the pointer"
        );
    }
    assert!(
        compared > 5,
        "only {compared} rows were compared with the one under the pointer"
    );
}

#[test]
fn no_first_frame_after_a_key_or_scrollbar_jump_shows_an_empty_or_wrong_row() {
    let names: Vec<String> = one_folder(3_000);
    let rendered = shown_rendered(WIDTH, HEIGHT, &names, None);
    press(&rendered.app, ShortcutAction::FocusTracks);
    rendered.wait(32);
    let _focused: Frame = rendered.frame_image_after(FRAME_MS);
    for key in ["End", "PageUp", "Home", "PageDown", "End", "Home"] {
        let before: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
        tap(&rendered.app, key);
        let key_frame: Frame = rendered.frame_image_after(FRAME_MS);
        let after: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
        assert!(
            (after - before).abs() > 1.0,
            "{key} moved the list from {before} to {after}"
        );
        assert_rows_are_drawn(&rendered, &key_frame, &format!("first frame after {key}"));
    }
    rendered.wait(160);
    let position = LogicalPosition::new(1194.0, 66.0);
    let before: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    let window = rendered.app.window();
    window.dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    window.dispatch_event(WindowEvent::PointerPressed {
        position,
        button: slint::platform::PointerEventButton::Left,
    });
    window.dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(1194.0, 420.0),
    });
    let drag_frame: Frame = rendered.frame_image_after(FRAME_MS);
    let after: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    assert!(
        after < before - 100.0,
        "the scrollbar drag moved the list from {before} to {after}"
    );
    assert_rows_are_drawn(&rendered, &drag_frame, "first frame of a scrollbar drag");
    window.dispatch_event(WindowEvent::PointerReleased {
        position: LogicalPosition::new(1194.0, 420.0),
        button: slint::platform::PointerEventButton::Left,
    });
}

#[test]
fn no_first_frame_after_reveal_or_a_search_result_shows_an_empty_or_wrong_row() {
    let names: Vec<String> = one_folder(3_000);
    let rendered = shown_rendered(WIDTH, HEIGHT, &names, Some(0));
    press(&rendered.app, ShortcutAction::Reveal);
    let reveal_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(&rendered, &reveal_frame, "first frame after reveal playing");
    let reveal_scroll: f32 = (-rendered.app.global::<TrackLayout>().get_scroll_y()).max(0.0);
    assert!(
        reveal_scroll <= 1.0,
        "row 0 is at the top after reveal playing, scroll is {reveal_scroll}"
    );

    // A Search result for a far song in the same folder is selected and leaves the list where it is.
    update_state(|state| {
        state.route = Route::Search;
        state.search_ui.results = vec![SearchResult {
            kind: SearchResultKind::Track,
            name: "Track 02500".to_owned(),
            parent_context: None,
            index_in_library: Some(2_500),
            name_in_library: names[2_500].clone(),
            folder_name: "Big".to_owned(),
            tier: 0,
            name_highlights: Vec::new(),
            parent_highlights: Vec::new(),
        }];
    });
    let host = RecordingHost::default();
    let before: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    crate::ui_search::activate_result(&rendered.app, &host, 0);
    apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: Some(2_500),
            name: names[2_500].clone(),
            duration: 200.0,
        },
    );
    let search_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(
        &rendered,
        &search_frame,
        "first frame after opening a Search result",
    );
    assert_eq!(
        rendered.app.global::<TrackLayout>().get_scroll_y(),
        before,
        "opening a Search result selects the song without moving the song list"
    );
}

#[test]
fn no_first_frame_after_the_window_changes_form_shows_an_empty_or_wrong_row() {
    let names: Vec<String> = one_folder(300);
    let rendered = shown_rendered(FORM_WIDTH, FORM_HEIGHT, &names, Some(120));
    press(&rendered.app, ShortcutAction::Reveal);
    let wide_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(
        &rendered,
        &wide_frame,
        "first frame after reveal before folding",
    );
    let wide_scroll: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    assert!(
        wide_scroll < -120.0 * 48.0 + 1.0,
        "the revealed row is near the top, scroll is {wide_scroll}"
    );
    rendered
        .app
        .window()
        .set_size(LogicalSize::new(FOLDED_WIDTH as f32, FORM_HEIGHT as f32));
    let folded_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(&rendered, &folded_frame, "first frame after folding");
    let folded_scroll: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    assert!(
        (folded_scroll - wide_scroll).abs() < 1.0,
        "the folded list keeps the place {wide_scroll}, scroll is {folded_scroll}"
    );
    let timer_frame: Frame = rendered.frame_image_after(80);
    assert_rows_are_drawn(&rendered, &timer_frame, "frame after the restore timer");
    rendered
        .app
        .window()
        .set_size(LogicalSize::new(FORM_WIDTH as f32, FORM_HEIGHT as f32));
    let unfolded_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(
        &rendered,
        &unfolded_frame,
        "first frame after unfolding again",
    );
    let restored_scroll: f32 = rendered.app.global::<TrackLayout>().get_scroll_y();
    assert!(
        (restored_scroll - wide_scroll).abs() < 1.0,
        "the unfolded list keeps the place {wide_scroll}, scroll is {restored_scroll}"
    );
}

#[test]
fn no_first_frame_after_a_shorter_list_or_taller_rows_shows_an_empty_or_wrong_row() {
    let names: Vec<String> = one_folder(300);
    let rendered = shown_rendered(WIDTH, HEIGHT, &names, Some(120));
    press(&rendered.app, ShortcutAction::Reveal);
    let reveal_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(&rendered, &reveal_frame, "first frame after reveal");

    crate::ui_text_scale::set_text_scale(&rendered.app, 2.0);
    project(&rendered.app);
    let tall_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(
        &rendered,
        &tall_frame,
        "first frame after the rows grew taller",
    );

    let few: Vec<String> = one_folder(5);
    apply_update(&rendered.app, &Update::Library(paths_of(&few).into()));
    apply_update(&rendered.app, &Update::Queue(few.into()));
    project(&rendered.app);
    let short_frame: Frame = rendered.frame_image_after(FRAME_MS);
    assert_rows_are_drawn(
        &rendered,
        &short_frame,
        "first frame after the list got shorter",
    );
}

/// Every list of the markup leaves its scrollbar to the one the pages share.
///
/// The Licenses page once showed two bars side by side:
/// the shared one and the one `ListView` draws by itself.
#[test]
fn no_list_draws_a_scrollbar_beside_the_shared_one() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut lists_found = 0;
    for entry in std::fs::read_dir(&folder).expect("the ui folder is there") {
        let path = entry.expect("a folder entry").path();
        if path
            .extension()
            .and_then(|extension| return extension.to_str())
            != Some("slint")
        {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a markup file is text");
        for list in text.split(":= ListView {").skip(1) {
            lists_found += 1;
            // The list's own properties stand before the rows it repeats.
            let properties = list.split(" for ").next().unwrap_or(list);
            assert!(
                properties.contains("vertical-scrollbar-policy: ScrollBarPolicy.always-off;"),
                "a list in {path:?} draws a scrollbar of its own beside the shared one"
            );
        }
    }
    assert!(
        lists_found > 0,
        "the markup in {folder:?} has lists to look at"
    );
}
