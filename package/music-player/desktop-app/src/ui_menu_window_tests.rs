//! Window tests of the song menu fitting every window and text size:
//! the card stays inside the window with an 8 px margin above and below,
//! what does not fit scrolls by wheel,
//! drag and keyboard while the song's name stays at the top,
//! no label,
//! value or shortcut is cut,
//! a row grows with its text,
//! every row is at least 48 by 48,
//! nothing crosses a fold,
//! and the keyboard and a screen reader meet the same entries in the same order.
//!
//! What:
//! each test builds the real window on the testing backend,
//! opens the track menu with real keys or a right click,
//! and reads element boxes or sends real pointer,
//! wheel and key events.
//! Why:
//! the menu's height,
//! scroll and wrapping live in the composed popup,
//! so a test of the pure model cannot see what a listener meets.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use std::path::Path;
use std::sync::Arc;

use i_slint_backend_testing::ElementHandle;
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
};

use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};

use crate::AppWindow;
use crate::TextMeasureProbe;
use crate::ui_menu_size::replace_reader;
use crate::ui_test_support::{
    advance,
    chord,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// The smallest side a row target may have.
const TARGET_SIZE: f32 = 48.0;
/// The room the card keeps above and below itself in the window.
const EDGE_MARGIN: f32 = 8.0;
/// The widest card the window allows.
const CARD_MAX_WIDTH: f32 = 360.0;
/// How far a drawn box may differ from its measured text for layout rounding.
const TOLERANCE_PX: f32 = 0.75;
/// The file size the stand-in drive answers for the File details row,
/// chosen to word as the `635.9 KB` that was cut in the review's picture.
const FILE_SIZE_BYTES: u64 = 651_161;
/// The words that file size draws in the File details row.
const FILE_SIZE_WORDS: &str = "635.9 KB";
/// The padding a row keeps at each side of the card,
/// from `ui/menu.slint`.
const ROW_SIDE_PADDING: f32 = 16.0;
/// The glyph cell's width at the row's start,
/// from `ui/menu.slint`.
const ROW_GLYPH_WIDTH: f32 = 24.0;
/// The gap between a row's glyph and its text column,
/// from `ui/menu.slint`.
const ROW_GAP: f32 = 12.0;
/// The gap between a label and a shortcut beside it:
/// three row gaps,
/// as `ui/menu.slint` sets it.
const SHORTCUT_GAP: f32 = 3.0 * ROW_GAP;
/// The room a row's paddings,
/// glyph,
/// gap and shortcut gap take from the card's width.
const ROW_FIXED_WIDTH: f32 = 2.0 * ROW_SIDE_PADDING + ROW_GLYPH_WIDTH + ROW_GAP + SHORTCUT_GAP;
/// How many pointer moves a drag makes,
/// enough for the Flickable to see a flick.
const DRAG_STEPS: u8 = 6;

/// What:
/// `opened_menu` builds a window at `width` by `height`,
/// sets the system text scale,
/// loads the invented library,
/// and opens the track menu with the keyboard.
/// Why:
/// every test needs the same open menu on the active layout.
fn opened_menu(
    width: f32,
    height: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    load_library(&app);
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    open_menu(&app);
    return app;
}

/// What:
/// `open_menu` focuses the track list and opens the menu on its ringed row with the Menu key.
/// Why:
/// the menu opens on the first row highlighted,
/// which is how a keyboard user reaches it.
fn open_menu(app: &AppWindow) {
    chord(app, &["Alt"], "2");
    settle();
    tap(app, "Home");
    settle();
    tap(app, "Menu");
    advance(64);
    assert!(app.get_menu_open(), "the Menu key opened the track menu");
}

/// What:
/// `only` gives the one element with the qualified id `id`.
/// Why:
/// most assertions name a single menu part.
fn only(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id).collect();
    assert_eq!(found.len(), 1, "exactly one {id}, found {}", found.len());
    return found.remove(0);
}

/// What:
/// `rows` gives the six row targets in display order.
/// Why:
/// row height,
/// target size and keyboard order are read per row.
fn rows(app: &AppWindow) -> Vec<ElementHandle> {
    let found: Vec<ElementHandle> =
        ElementHandle::find_by_element_id(app, "TrackMenu::row-touch").collect();
    assert_eq!(
        found.len(),
        6,
        "the menu has six rows, found {}",
        found.len()
    );
    return found;
}

/// What:
///  gives the visible row target of the menu entry at ,
///  found by its spoken name.
/// Why:
/// a scrolling menu hides offscreen rows from the element query,
///  so a row is looked up once the keyboard has brought it into view.
fn row_of(
    app: &AppWindow,
    index: usize,
) -> ElementHandle {
    let item = app
        .get_menu_items()
        .row_data(index)
        .expect("the menu has this row");
    let expected = if item.value.is_empty() {
        item.label.to_string()
    } else {
        format!("{}, {}", item.label, item.value)
    };
    let found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, "TrackMenu::row-touch")
        .filter(|row| return row.accessible_label().as_deref() == Some(expected.as_str()))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one visible row {index} named {expected:?}, found {}",
        found.len()
    );
    return found.into_iter().next().expect("one row");
}

/// What:
///  reads the menu scroll bar's accessible value,
///  the content offset in pixels.
/// Why:
/// the scroll bar moves with the rows and is found even when the first row is scrolled out of view.
fn menu_scroll_offset(app: &AppWindow) -> f32 {
    let text = ElementHandle::find_by_element_id(app, "TrackMenu::menu-scrollbar")
        .next()
        .and_then(|bar| return bar.accessible_value())
        .unwrap_or_default()
        .to_string();
    return text.parse::<f32>().unwrap_or(0.0);
}

/// What:
/// `window_box` gives an element's box in window pixels.
/// Why:
/// a popup's elements report positions relative to the popup,
/// so the card's own corner in the window is added.
fn window_box(
    app: &AppWindow,
    element: &ElementHandle,
) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (
        app.get_menu_card_x() + position.x,
        app.get_menu_card_y() + position.y,
        size.width,
        size.height,
    );
}

/// What:
/// `wheel_at` turns the mouse wheel at a window position by `delta_y` logical pixels.
/// Why:
/// the menu scrolls by the wheel the way the lists do.
fn wheel_at(
    app: &AppWindow,
    x: f32,
    y: f32,
    delta_y: f32,
) {
    let position = LogicalPosition::new(x, y);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position,
        delta_x: 0.0,
        delta_y,
    });
    settle();
    advance(400);
}

/// What:
/// `drag_from_to` presses the left pointer button at `from`,
/// moves it to `to` in small steps,
/// and releases it.
/// Why:
/// a Flickable scrolls by a touch or a pointer drag,
/// and distinct moves are what start its flick.
fn drag_from_to(
    app: &AppWindow,
    from: LogicalPosition,
    to: LogicalPosition,
) {
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: from,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: from,
        button: PointerEventButton::Left,
    });
    // The Flickable holds a press for its 100 ms scroll-or-click delay before handing it to a row; wait that out
    // so the drag cancels the row press instead of clicking it.
    advance(120);
    for step in 1..=DRAG_STEPS {
        let share = f32::from(step) / f32::from(DRAG_STEPS);
        let position = LogicalPosition::new(
            from.x + (to.x - from.x) * share,
            from.y + (to.y - from.y) * share,
        );
        advance(16);
        app.window().dispatch_event(WindowEvent::PointerMoved {
            position,
        });
    }
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: to,
        button: PointerEventButton::Left,
    });
    settle();
    advance(500);
}

/// What:
/// `card_fits` refuses a card whose height or place crosses the window's 8 px margin.
/// Why:
/// every viewport size of the player must show the whole card.
fn assert_card_fits(
    app: &AppWindow,
    width: f32,
    height: f32,
    context: &str,
) {
    let card_height = app.get_menu_card_height();
    let card_y = app.get_menu_card_y();
    let card_x = app.get_menu_card_x();
    let card_width = app.get_menu_card_width();
    assert!(
        card_height <= height - 2.0 * EDGE_MARGIN + 0.5,
        "{context}: the card is {card_height} px tall in a {height} px window"
    );
    assert!(
        card_y >= EDGE_MARGIN - 0.5,
        "{context}: the card starts at {card_y} px, above the {EDGE_MARGIN} px margin"
    );
    assert!(
        card_y + card_height <= height - EDGE_MARGIN + 0.5,
        "{context}: the card ends at {} px, below the {} px margin",
        card_y + card_height,
        height - EDGE_MARGIN
    );
    assert!(
        card_x >= -0.5 && card_x + card_width <= width + 0.5,
        "{context}: the card at x {card_x} width {card_width} leaves the {width} px window"
    );
}

/// The card is never taller than its window less 8 px above and below.
#[test]
fn the_menu_card_fits_the_window_with_eight_pixels_above_and_below() {
    for (width, height, scale) in [
        (443.0_f32, 900.0_f32, 1.0_f32),
        (443.0, 900.0, 2.0),
        (443.0, 600.0, 2.0),
        (850.0, 600.0, 2.0),
        (1100.0, 600.0, 2.0),
        (443.0, 360.0, 2.0),
        (850.0, 360.0, 2.0),
        (1100.0, 360.0, 2.0),
        (360.0, 360.0, 1.0),
        (360.0, 360.0, 2.0),
    ] {
        let app = opened_menu(width, height, scale);
        assert_card_fits(
            &app,
            width,
            height,
            &format!("{width} by {height} at {scale} scale"),
        );
    }
}

/// The smallest window the player allows shows the whole card at 100 percent.
#[test]
fn the_menu_fits_the_smallest_window_at_100_percent() {
    let app = opened_menu(360.0, 360.0, 1.0);
    assert_card_fits(&app, 360.0, 360.0, "the smallest window at 100 percent");
    // The whole menu fits, so the last row is already inside the card.
    for row in rows(&app) {
        let (x, y, width, height) = window_box(&app, &row);
        assert!(
            x >= 0.0 && x + width <= 360.5 && y >= 0.0 && y + height <= 360.5,
            "a row at ({x}, {y}) {width} by {height} leaves the smallest window"
        );
    }
}

/// The keyboard keeps the ringed row inside the card at 200 percent and reaches every row in order.
#[test]
fn the_keyboard_keeps_the_ringed_row_in_view_and_reaches_every_row_in_order() {
    let app = opened_menu(443.0, 360.0, 2.0);
    assert_card_fits(&app, 443.0, 360.0, "443 by 360 at 200 percent");
    let heading_before = window_box(&app, &only(&app, "TrackMenu::heading-text"));
    let card_y = app.get_menu_card_y();
    let card_height = app.get_menu_card_height();
    let check = |index: usize, context: &str| {
        let row = row_of(&app, index);
        let (x, y, width, height) = window_box(&app, &row);
        assert!(
            y >= card_y - 0.5 && y + height <= card_y + card_height + 0.5,
            "{context}: the ringed row {index} at y {y}..{} leaves the card y {card_y}..{}",
            y + height,
            card_y + card_height
        );
        assert!(
            y >= 0.0 && y + height <= 360.5,
            "{context}: the ringed row {index} at y {y}..{} leaves the window",
            y + height
        );
        assert!(
            x >= 0.0 && x + width <= 443.5,
            "{context}: the ringed row {index} leaves the window sideways"
        );
    };
    assert_eq!(
        app.get_menu_ring(),
        0,
        "the keyboard opens on the first row"
    );
    check(0, "opened");
    for index in 1..6 {
        tap(&app, "Down");
        advance(32);
        assert_eq!(
            app.get_menu_ring(),
            i32::try_from(index).unwrap_or(-1),
            "Down reaches row {index}"
        );
        check(index, &format!("after Down to {index}"));
        let heading_now = window_box(&app, &only(&app, "TrackMenu::heading-text"));
        assert!(
            (heading_now.1 - heading_before.1).abs() <= 0.5,
            "the song's name moved from y {} to {} while the rows scrolled",
            heading_before.1,
            heading_now.1
        );
    }
}

/// The wheel and a pointer drag scroll the rows while the song's name stays at the top.
#[test]
fn the_wheel_and_a_drag_scroll_the_rows_while_the_title_stays_at_the_top() {
    let app = opened_menu(443.0, 360.0, 2.0);
    assert_card_fits(&app, 443.0, 360.0, "443 by 360 at 200 percent");
    let card_height = app.get_menu_card_height();
    let centre_x = app.get_menu_card_x() + app.get_menu_card_width() / 2.0;
    let centre_y = app.get_menu_card_y() + card_height / 2.0;
    let heading_before = window_box(&app, &only(&app, "TrackMenu::heading-text"));
    let offset_before = menu_scroll_offset(&app);
    let first_before = window_box(&app, &row_of(&app, 0));

    wheel_at(&app, centre_x, centre_y, -240.0);
    let offset_wheeled = menu_scroll_offset(&app);
    let first_wheeled = window_box(&app, &row_of(&app, 0));
    assert!(
        offset_wheeled > offset_before + 1.0 && first_wheeled.1 < first_before.1 - 1.0,
        "the wheel scrolled the rows up from offset {offset_before} to {offset_wheeled} and first row y {} to {}",
        first_before.1,
        first_wheeled.1
    );
    let heading_wheeled = window_box(&app, &only(&app, "TrackMenu::heading-text"));
    assert!(
        (heading_wheeled.1 - heading_before.1).abs() <= 0.5,
        "the song's name moved from y {} to {} after the wheel",
        heading_before.1,
        heading_wheeled.1
    );
    assert!(app.get_menu_open(), "the wheel leaves the menu open");

    wheel_at(&app, centre_x, centre_y, 2_000.0);
    let offset_reset = menu_scroll_offset(&app);
    let first_reset = window_box(&app, &row_of(&app, 0));
    assert!(
        offset_reset.abs() <= 1.0 && (first_reset.1 - first_before.1).abs() <= 1.0,
        "scrolling back up returns offset {offset_reset} and the first row to {}, not {}",
        first_reset.1,
        first_before.1
    );

    let drag_distance = card_height / 4.0;
    let from = LogicalPosition::new(centre_x, centre_y + drag_distance / 2.0);
    let to = LogicalPosition::new(centre_x, centre_y - drag_distance / 2.0);
    drag_from_to(&app, from, to);
    assert!(app.get_menu_open(), "a drag leaves the menu open");
    let offset_dragged = menu_scroll_offset(&app);
    let first_dragged = window_box(&app, &row_of(&app, 0));
    assert!(
        offset_dragged > 1.0 && first_dragged.1 < first_reset.1 - 1.0,
        "a drag scrolled offset {offset_dragged} and the rows from {} to {}",
        first_reset.1,
        first_dragged.1
    );
    let heading_dragged = window_box(&app, &only(&app, "TrackMenu::heading-text"));
    assert!(
        (heading_dragged.1 - heading_before.1).abs() <= 0.5,
        "the song's name moved from y {} to {} after the drag",
        heading_before.1,
        heading_dragged.1
    );
}

/// What:
/// `menu_scrollbar_thumb_height` gives the height of the menu's scrollbar thumb in window pixels,
/// or zero when no thumb is drawn.
/// Why:
/// the bar is drawn from its thumb's height,
/// so a zero height is no scroll bar showing.
fn menu_scrollbar_thumb_height(app: &AppWindow) -> f32 {
    let Some(bar) = ElementHandle::find_by_element_id(app, "TrackMenu::menu-scrollbar").next()
    else {
        return 0.0;
    };
    return bar
        .query_descendants()
        .match_id("Scrollbar::thumb")
        .find_first()
        .map_or(0.0, |thumb| return thumb.size().height);
}

/// No scroll bar shows when the whole menu fits and one shows when the rows scroll.
#[test]
fn no_scrollbar_shows_when_the_menu_fits_and_one_shows_when_the_rows_scroll() {
    let fits = opened_menu(443.0, 900.0, 1.0);
    assert_eq!(
        menu_scrollbar_thumb_height(&fits),
        0.0,
        "a menu whose rows fit shows no scroll bar"
    );
    let scrolls = opened_menu(443.0, 360.0, 2.0);
    assert!(
        menu_scrollbar_thumb_height(&scrolls) >= TARGET_SIZE,
        "a scrolling menu shows a scroll bar at least 48 px long, it is {} px",
        menu_scrollbar_thumb_height(&scrolls)
    );
}

/// Every row target is at least 48 by 48 at every width and text size.
#[test]
fn every_menu_row_is_at_least_48_by_48_at_every_width_and_text_size() {
    for (width, height) in [
        (360.0_f32, 900.0_f32),
        (443.0, 900.0),
        (850.0, 900.0),
        (1100.0, 900.0),
    ] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = opened_menu(width, height, scale);
            for (index, row) in rows(&app).into_iter().enumerate() {
                let (_x, _y, row_width, row_height) = window_box(&app, &row);
                assert!(
                    row_width >= TARGET_SIZE && row_height >= TARGET_SIZE,
                    "at {width} px and {scale} scale row {index} is {row_width} by {row_height} px"
                );
            }
        }
    }
}

/// A row whose text grows taller grows the card with it,
/// and no row shrinks at 200 percent.
#[test]
fn the_rows_and_card_grow_with_the_text() {
    for width in [443.0_f32, 850.0, 1100.0] {
        let small = opened_menu(width, 2000.0, 1.0);
        let large = opened_menu(width, 2000.0, 2.0);
        let small_rows: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&small, "TrackMenu::row-card").collect();
        let large_rows: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&large, "TrackMenu::row-card").collect();
        assert_eq!(small_rows.len(), 6, "six row cards at 100 percent");
        assert_eq!(large_rows.len(), 6, "six row cards at 200 percent");
        let mut grew = false;
        for (index, (small_row, large_row)) in small_rows.iter().zip(large_rows.iter()).enumerate()
        {
            let small_height = small_row.size().height;
            let large_height = large_row.size().height;
            assert!(
                large_height + 0.5 >= small_height,
                "at {width} px row {index} shrinks from {small_height} px at 100 percent to {large_height} px at 200 percent"
            );
            grew |= large_height > small_height + 1.0;
        }
        assert!(grew, "at {width} px no row grows with the text");
        assert!(
            large.get_menu_card_height() > small.get_menu_card_height() + 1.0,
            "at {width} px the card is {} px at 100 percent and {} px at 200 percent",
            small.get_menu_card_height(),
            large.get_menu_card_height()
        );
    }
}

/// What:
/// `MeasureRequest` asks the probe thread for one text's natural and wrapped sizes.
/// Why:
/// the probe window runs on a thread of its own.
struct MeasureRequest {
    text: String,
    font_px: f32,
    width: f32,
}

/// What:
/// `MeasureResult` is what the probe measured for one request.
/// Why:
/// the test compares these lengths with the drawn boxes.
struct MeasureResult {
    natural_height: f32,
    natural_width: f32,
    wrapped_height: f32,
}

/// What:
/// `measure_texts` measures every request with one probe window on a fresh thread.
/// Why:
/// the rendered window holds this thread's testing window,
/// and a Slint window is one per thread.
fn measure_texts(requests: Vec<MeasureRequest>) -> Vec<MeasureResult> {
    return std::thread::spawn(move || {
        crate::ui_test_support::init_platform();
        let probe = TextMeasureProbe::new().expect("the text probe builds");
        let mut results: Vec<MeasureResult> = Vec::with_capacity(requests.len());
        for request in requests {
            probe.set_content(request.text.as_str().into());
            probe.set_font_size(request.font_px);
            probe.set_font_weight(400);
            probe.set_wrap_lines(false);
            probe.set_text_width(100_000.0);
            let natural_height = probe.get_needed_height();
            let natural_width = probe.get_needed_width();
            probe.set_wrap_lines(true);
            probe.set_text_width(request.width);
            let wrapped_height = probe.get_needed_height();
            results.push(MeasureResult {
                natural_height,
                natural_width,
                wrapped_height,
            });
        }
        return results;
    })
    .join()
    .expect("the text probe thread answers");
}

/// No label,
/// value or shortcut is cut at 100 or 200 percent,
/// and a shortcut that does not fit beside its label in the widest card stands under the label.
#[test]
fn no_label_value_or_shortcut_is_cut_and_a_shortcut_that_does_not_fit_stands_under_the_label() {
    for scale in [1.0_f32, 2.0_f32] {
        let (app, _host) = fresh_window_at(443.0, 900.0);
        load_library(&app);
        replace_reader(
            Arc::new(|_path: &Path| return Some(FILE_SIZE_BYTES)),
            std::time::Duration::from_secs(20),
        );
        crate::ui_text_scale::set_text_scale(&app, scale);
        settle();
        advance(200);
        open_menu(&app);
        assert_eq!(
            crate::ui_menu_model::human_size(FILE_SIZE_BYTES),
            FILE_SIZE_WORDS,
            "the stand-in size words as the reviewed file size"
        );
        let theme = app.global::<crate::Theme>();
        let label_font = theme.get_label_large();
        let shortcut_font = theme.get_body_small();
        let items = app.get_menu_items();
        let label_handles: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&app, "TrackMenu::row-label").collect();
        let value_handles: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&app, "TrackMenu::row-value").collect();
        let shortcut_handles: Vec<ElementHandle> =
            ElementHandle::find_by_element_id(&app, "TrackMenu::row-shortcut").collect();
        assert_eq!(label_handles.len(), 6, "six labels at {scale} scale");
        let mut value_at = 0_usize;
        let mut shortcut_at = 0_usize;
        for (index, label_handle) in label_handles.iter().enumerate() {
            let item = items.row_data(index).expect("the menu has this row");
            let label_text = item.label.to_string();
            let value_text = if item.value.is_empty() {
                String::new()
            } else {
                format!(" · {}", item.value)
            };
            let shortcut_text = item.shortcut.to_string();
            let label_box = window_box(&app, label_handle);
            let value_box = if item.value.is_empty() {
                None
            } else {
                let handle = &value_handles[value_at];
                value_at += 1;
                Some(window_box(&app, handle))
            };
            let shortcut_box = if item.shortcut.is_empty() {
                None
            } else {
                let handle = &shortcut_handles[shortcut_at];
                shortcut_at += 1;
                Some(window_box(&app, handle))
            };
            let mut requests: Vec<MeasureRequest> = vec![MeasureRequest {
                text: label_text.clone(),
                font_px: label_font,
                width: label_box.2,
            }];
            if !value_text.is_empty() {
                requests.push(MeasureRequest {
                    text: value_text.clone(),
                    font_px: label_font,
                    width: value_box.map_or(1.0, |b| return b.2),
                });
            }
            if !shortcut_text.is_empty() {
                requests.push(MeasureRequest {
                    text: shortcut_text.clone(),
                    font_px: shortcut_font,
                    width: shortcut_box.map_or(1.0, |b| return b.2),
                });
            }
            let measured = measure_texts(requests);
            let label_measure = &measured[0];
            assert!(
                label_box.3 + TOLERANCE_PX >= label_measure.wrapped_height,
                "at {scale} scale row {index} label {:?} is cut: box height {} px, wrapped text {} px",
                label_text,
                label_box.3,
                label_measure.wrapped_height
            );
            if label_measure.wrapped_height <= label_measure.natural_height + TOLERANCE_PX {
                assert!(
                    label_box.2 + TOLERANCE_PX >= label_measure.natural_width,
                    "at {scale} scale row {index} label {:?} is cut at its right: box width {} px, text {} px",
                    label_text,
                    label_box.2,
                    label_measure.natural_width
                );
            }
            let mut next = 1_usize;
            let value_natural = if value_text.is_empty() {
                0.0
            } else {
                let measure = &measured[next];
                next += 1;
                let box_of_value = value_box.expect("the value box exists");
                assert!(
                    box_of_value.2 + TOLERANCE_PX >= measure.natural_width,
                    "at {scale} scale row {index} value {:?} is cut at its right: box width {} px, text {} px",
                    value_text,
                    box_of_value.2,
                    measure.natural_width
                );
                assert!(
                    box_of_value.3 + TOLERANCE_PX >= measure.natural_height,
                    "at {scale} scale row {index} value {:?} is cut at its top or bottom",
                    value_text
                );
                measure.natural_width
            };
            let shortcut_natural = if shortcut_text.is_empty() {
                0.0
            } else {
                let measure = &measured[next];
                let box_of_shortcut = shortcut_box.expect("the shortcut box exists");
                assert!(
                    box_of_shortcut.2 + TOLERANCE_PX >= measure.natural_width,
                    "at {scale} scale row {index} shortcut {:?} is cut at its right: box width {} px, text {} px",
                    shortcut_text,
                    box_of_shortcut.2,
                    measure.natural_width
                );
                assert!(
                    box_of_shortcut.3 + TOLERANCE_PX >= measure.natural_height,
                    "at {scale} scale row {index} shortcut {:?} is cut at its top or bottom",
                    shortcut_text
                );
                measure.natural_width
            };
            if let Some(box_of_shortcut) = shortcut_box {
                let needs_below = ROW_FIXED_WIDTH
                    + label_measure.natural_width
                    + value_natural
                    + shortcut_natural
                    > CARD_MAX_WIDTH + 0.5;
                if needs_below {
                    assert!(
                        box_of_shortcut.1 >= label_box.1 + label_box.3 - TOLERANCE_PX,
                        "at {scale} scale row {index} shortcut {:?} stands beside its label at y {} though together they need {} px, more than the {CARD_MAX_WIDTH} px card: label y {}..{} shortcut y {}..{}",
                        shortcut_text,
                        box_of_shortcut.1,
                        ROW_FIXED_WIDTH
                            + label_measure.natural_width
                            + value_natural
                            + shortcut_natural,
                        label_box.1,
                        label_box.1 + label_box.3,
                        box_of_shortcut.1,
                        box_of_shortcut.1 + box_of_shortcut.3
                    );
                    assert!(
                        (box_of_shortcut.0 - label_box.0).abs() <= 1.0,
                        "at {scale} scale row {index} shortcut starts at x {}, not under the label at x {}",
                        box_of_shortcut.0,
                        label_box.0
                    );
                } else {
                    assert!(
                        box_of_shortcut.0 + box_of_shortcut.2
                            <= app.get_menu_card_x() + app.get_menu_card_width() - ROW_SIDE_PADDING
                                + TOLERANCE_PX,
                        "at {scale} scale row {index} shortcut ends at x {}, past the card's 16 px end padding",
                        box_of_shortcut.0 + box_of_shortcut.2
                    );
                }
            }
        }
    }
}

/// A made-up lying fold across the whole window width at `centre_y`.
fn lying_fold(
    centre_y: f32,
    height: f32,
    width: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: 0.0,
            top: centre_y - height / 2.0,
            right: width,
            bottom: centre_y + height / 2.0,
        },
        orientation: FoldOrientation::Lying,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// A made-up upright fold of `width` logical pixels centred at `centre_x`,
/// running the whole window height.
fn upright_fold(
    centre_x: f32,
    width: f32,
    height: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: centre_x - width / 2.0,
            top: 0.0,
            right: centre_x + width / 2.0,
            bottom: height,
        },
        orientation: FoldOrientation::Upright,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// What:
/// `menu_text_boxes` gives every drawn menu text's box in window pixels.
/// Why:
/// a fold keeps every piece of text off its band.
fn menu_text_boxes(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    let menu = ElementHandle::find_by_element_type_name(app, "TrackMenu")
        .next()
        .expect("the track menu is drawn");
    return menu
        .query_descendants()
        .match_inherits("Text")
        .find_all()
        .into_iter()
        .filter_map(|element| {
            let size = element.size();
            if size.width <= 0.0 || size.height <= 0.0 || element.computed_opacity() <= 0.05 {
                return None;
            }
            return Some(window_box(app, &element));
        })
        .collect();
}

/// A lying fold moves every menu row whose text it crosses clear of its band.
#[test]
fn a_lying_fold_moves_the_menu_text_off_its_band_at_every_text_size() {
    for scale in [1.0_f32, 2.0_f32] {
        let app = opened_menu(443.0, 900.0, scale);
        let before = menu_text_boxes(&app);
        let crossed = before
            .iter()
            .find(|(_x, y, _width, _height)| return *y > app.get_menu_card_y() + 40.0)
            .copied()
            .expect("a menu text below the heading is drawn");
        let centre = crossed.1 + crossed.3 / 2.0;
        let fold = lying_fold(centre, 40.0, 443.0);
        let band = music_player::fold::lying_band(&fold, 443.0, 900.0)
            .expect("the lying fold crosses the window");
        crate::ui_fold::apply_answer(&app, &fold);
        settle();
        advance(200);
        let after = menu_text_boxes(&app);
        for (x, y, text_width, text_height) in &after {
            let top = *y;
            let bottom = *y + *text_height;
            let touches = bottom > band.0 + 0.5 && top < band.1 - 0.5;
            assert!(
                !touches,
                "at {scale} scale a menu text box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
            );
        }
        assert!(
            after
                .iter()
                .any(|(_x, y, _width, _height)| return *y >= band.1 - 0.5),
            "at {scale} scale the crossed menu row moved below the band {band:?}"
        );
    }
}

/// An upright fold keeps every menu text clear of its band in the right pane.
#[test]
fn an_upright_fold_keeps_the_menu_text_clear_of_its_band() {
    for width in [850.0_f32, 1100.0_f32] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, 900.0);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = fresh_window_at(width, 900.0);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            load_library(&app);
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            open_menu(&app);
            for (x, y, text_width, text_height) in menu_text_boxes(&app) {
                assert!(
                    x >= split_x + clearance - 0.5,
                    "at {width} px and {scale} scale a menu text box at x {x}, y {y}..{} (width {text_width}, height {text_height}) starts left of the fold clearance {}",
                    y + text_height,
                    split_x + clearance
                );
            }
            for row in rows(&app) {
                let (x, _y, _width, _height) = window_box(&app, &row);
                assert!(
                    x >= split_x + clearance - 0.5,
                    "at {width} px and {scale} scale a menu row starts at x {x}, left of the fold clearance {}",
                    split_x + clearance
                );
            }
        }
    }
}

/// A screen reader hears the same entries in the same order at every width and text size.
#[test]
fn a_screen_reader_hears_the_same_menu_entries_at_every_width_and_text_size() {
    for width in [443.0_f32, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = opened_menu(width, 900.0, scale);
            let items = app.get_menu_items();
            let rows = rows(&app);
            let mut seen: Vec<(String, String)> = Vec::new();
            for (index, row) in rows.iter().enumerate() {
                let item = items.row_data(index).expect("the menu has this row");
                let expected = if item.value.is_empty() {
                    item.label.to_string()
                } else {
                    format!("{}, {}", item.label, item.value)
                };
                seen.push((
                    row.accessible_label().unwrap_or_default().to_string(),
                    row.accessible_description().unwrap_or_default().to_string(),
                ));
                assert_eq!(
                    row.accessible_role(),
                    Some(i_slint_backend_testing::AccessibleRole::Button),
                    "at {width} px and {scale} scale row {index} is a button"
                );
                assert_eq!(
                    seen[index].0, expected,
                    "at {width} px and {scale} scale row {index} is named as before"
                );
                assert_eq!(
                    seen[index].1,
                    item.shortcut.to_string(),
                    "at {width} px and {scale} scale row {index} keeps its shortcut description"
                );
            }
        }
    }
}
