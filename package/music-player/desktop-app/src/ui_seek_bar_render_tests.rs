//! Rendered tests of the desktop seek bar.
//!
//! What:
//! each test draws the real window on the software renderer and reads the pixels of the seek bar.
//! Why:
//! Material's slider hides a track piece and the end dot once that piece is no wider than half the
//! track height,
//! and rounds the ends beside the handle,
//! so whether the desktop bar does the same is a property of the drawn picture.
//! Note:
//! element boxes come from `SLINT_EMIT_DEBUG_INFO=1` ids,
//! which the repo test task sets.

use i_slint_backend_testing::ElementHandle;
use music_player::command::Update;
use slint::ComponentHandle;

use crate::AppWindow;
use crate::ui_render_support::{
    Frame,
    Rendered,
    box_of,
};
use crate::ui_test_support::settle;

/// What:
/// `rgb` turns a Slint colour into its red,
/// green and blue bytes.
/// Why:
/// `Frame::at` answers a three-byte array,
/// so the theme roles are compared in the same form.
fn rgb(color: slint::Color) -> [u8; 3] {
    return [color.red(), color.green(), color.blue()];
}

/// What:
/// `element_box` gives the window position and size of the first element with a qualified id.
/// Why:
/// the test locates the seek bar's track and handle in the drawn window through the element tree.
fn element_box(
    app: &AppWindow,
    id: &str,
) -> (f32, f32, f32, f32) {
    let element = ElementHandle::find_by_element_id(app, id)
        .next()
        .expect("the seek bar element is in the window");
    return box_of(&element);
}

/// What:
/// `assert_same_pixel` requires two colours to be equal.
/// Why:
/// a comparison that names the pixel and both colours says where the drawn bar differs.
fn assert_same_pixel(
    actual: [u8; 3],
    expected: [u8; 3],
    what: &str,
    x: usize,
    y: usize,
) {
    assert_eq!(
        actual, expected,
        "{what} at {x},{y}: drew {actual:?}, expected {expected:?}"
    );
}

/// What:
/// `assert_bar_pixels_near_end` checks that nothing of the bar is drawn between the handle's right
/// edge and the track's right edge,
/// on every row of the track.
/// Why:
/// near the end of a song the unfilled part and its end dot must be absent rather than a loose dot
/// and a square rest;
/// any bar colour there is visible to a listener.
fn assert_bar_pixels_near_end(
    frame: &Frame,
    background: [u8; 3],
    thumb: (f32, f32, f32, f32),
    track: (f32, f32, f32, f32),
    touch: (f32, f32, f32, f32),
) {
    let left = (thumb.0 + thumb.2).ceil() as usize;
    let right = (touch.0 + touch.2).floor() as usize;
    let top = track.1.ceil() as usize;
    let bottom = (track.1 + track.3).floor() as usize;
    assert!(
        left < right,
        "there is room beyond the handle: {left}..{right}"
    );
    for y in top..bottom {
        for x in left..right {
            assert_same_pixel(
                frame.at(x, y),
                background,
                "nothing of the seek bar is drawn beyond the handle near the end",
                x,
                y,
            );
        }
    }
}

/// What:
/// `assert_inner_corner_is_rounded` checks that a track piece's end beside the handle is rounded
/// rather than square.
/// Why:
/// the old square cover filled the corner pixel with the bar colour;
/// a rounded corner clips it,
/// so the corner pixel differs from a pixel of the same row farther inside the piece.
fn assert_inner_corner_is_rounded(
    frame: &Frame,
    background: [u8; 3],
    x: usize,
    y: usize,
    interior_x: usize,
    what: &str,
) {
    let corner = frame.at(x, y);
    let interior = frame.at(interior_x, y);
    assert_ne!(
        interior, background,
        "{what}: the track is drawn at {interior_x},{y}, not only {background:?}"
    );
    assert_ne!(
        corner, interior,
        "{what}: the corner at {x},{y} has the square fill of the rest of the track"
    );
}

#[test]
fn a_song_of_unknown_length_shows_only_its_place_and_an_empty_total_until_the_length_arrives() {
    let rendered = Rendered::new(443, 900);
    let app = &rendered.app;
    crate::ui_screen::apply_update(
        app,
        &Update::NowPlaying {
            index: Some(0),
            name: "Dune/008.flac".into(),
            duration: 0.0,
        },
    );
    crate::ui_screen::apply_update(app, &Update::Position(36.0));
    settle();
    rendered.wait(200);
    let background = rgb(app.global::<crate::Theme>().get_deck());
    let elapsed = element_box(app, "SeekRow::elapsed-text");
    let total = element_box(app, "SeekRow::total-text");
    let touch = element_box(app, "SeekRow::seek-touch");
    let ink = |frame: &Frame, (x, y, width, height): (f32, f32, f32, f32)| -> usize {
        let left = x.ceil() as usize;
        let right = (x + width).floor() as usize;
        let top = y.ceil() as usize;
        let bottom = (y + height).floor() as usize;
        let mut painted = 0usize;
        for row in top..bottom {
            for column in left..right {
                if frame.at(column, row) != background {
                    painted += 1;
                }
            }
        }
        return painted;
    };
    let unknown = rendered.frame();
    assert!(
        ink(&unknown, elapsed) > 0,
        "the elapsed clock 0:36 is drawn while the length is unknown"
    );
    assert_eq!(
        ink(&unknown, total),
        0,
        "the total clock place is empty while the length is unknown"
    );
    let unknown_thumb = element_box(app, "SeekRow::seek-thumb");
    assert!(
        (unknown_thumb.0 - touch.0).abs() <= 1.0,
        "the handle stands at the start while the length is unknown: {unknown_thumb:?} in {touch:?}"
    );
    crate::ui_screen::apply_update(app, &Update::Duration(90.0));
    settle();
    rendered.wait(200);
    let known = rendered.frame();
    assert!(
        ink(&known, total) > 0,
        "the total clock 1:30 is drawn once the length is known"
    );
    let known_thumb = element_box(app, "SeekRow::seek-thumb");
    let fraction = 36.0_f32 / 90.0_f32;
    let expected_center = touch.0 + known_thumb.2 / 2.0 + (touch.2 - known_thumb.2) * fraction;
    let center = known_thumb.0 + known_thumb.2 / 2.0;
    assert!(
        (center - expected_center).abs() <= 1.0,
        "the handle stands at the saved place once both numbers are known: {center} vs {expected_center}"
    );
}

#[test]
fn the_drawn_seek_bar_near_its_end_has_no_loose_dot_or_square_rest_and_rounds_the_ends_by_the_handle()
 {
    let rendered = Rendered::new(443, 900);
    let app = &rendered.app;
    let theme = app.global::<crate::Theme>();
    let background = rgb(theme.get_deck());

    // At the middle of the song both parts of the track are wide, which measures the layout and
    // gives the frame for the inner corner check.
    let middle = rendered.frame();
    let filled = element_box(app, "SeekRow::seek-filled");
    let unfilled = element_box(app, "SeekRow::seek-unfilled");
    let thumb = element_box(app, "SeekRow::seek-thumb");
    let touch = element_box(app, "SeekRow::seek-touch");

    let track_height = filled.3;
    let threshold = track_height / 2.0;
    let thumb_width = thumb.2;
    let gap = unfilled.0 - (thumb.0 + thumb_width);
    let slider_start = touch.0;
    let slider_width = touch.2;
    let slider_end = slider_start + slider_width;

    // Pick a position whose unfilled part is half the hide threshold wide: wider than zero so the
    // old bar drew both the dot and the unfilled rest, and no wider than half the track height so
    // Material hides both.
    let narrow_unfilled = threshold / 2.0;
    let target_unfilled_x = slider_end - narrow_unfilled;
    let target_thumb_center = target_unfilled_x - gap - thumb_width / 2.0;
    let fraction =
        (target_thumb_center - (slider_start + thumb_width / 2.0)) / (slider_width - thumb_width);
    let position = f64::from(fraction * 200.0);
    crate::ui_screen::apply_update(app, &Update::Position(position));
    settle();
    let near_end = rendered.frame();
    let near_end_thumb = element_box(app, "SeekRow::seek-thumb");
    let near_end_filled = element_box(app, "SeekRow::seek-filled");
    // The unfilled piece runs from the filled piece's right edge across the handle and its two
    // gaps to the track's end, so its width follows from their drawn boxes even when it is hidden.
    let gap_and_half_thumb = gap + thumb_width / 2.0;
    let remaining = slider_end - (near_end_filled.0 + near_end_filled.2) - 2.0 * gap_and_half_thumb;
    assert!(
        remaining > 0.5 && remaining <= threshold,
        "the chosen position leaves {remaining:.2} px unfilled, inside the hidden width up to {threshold}"
    );
    assert_bar_pixels_near_end(
        &near_end,
        background,
        near_end_thumb,
        near_end_filled,
        touch,
    );

    // At the middle of the track the ends beside the handle keep a 2 px corner, where the old
    // square covers filled the corner with the bar colour.
    let track_row = filled.1.ceil() as usize;
    let filled_right = (filled.0 + filled.2).floor() as usize;
    let filled_corner_x = filled_right.saturating_sub(1);
    let filled_interior_x = filled_corner_x.saturating_sub(6);
    assert_inner_corner_is_rounded(
        &middle,
        background,
        filled_corner_x,
        track_row,
        filled_interior_x,
        "the filled track's end beside the handle",
    );
    let unfilled_left = unfilled.0.ceil() as usize;
    let unfilled_corner_x = unfilled_left;
    let unfilled_interior_x = unfilled_corner_x + 6;
    assert_inner_corner_is_rounded(
        &middle,
        background,
        unfilled_corner_x,
        track_row,
        unfilled_interior_x,
        "the unfilled track's end beside the handle",
    );
}
