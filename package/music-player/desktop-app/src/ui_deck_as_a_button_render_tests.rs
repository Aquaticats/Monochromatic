//! What the software renderer draws of the round button:
//! without a graphics card the circle still clips.

/// What:
///     `ComponentHandle` gives a window its `window` and `show` methods.
/// Why:
///     The test sizes and shows the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: methods of the window object.
/// ```
use slint::ComponentHandle;
/// What:
///     `PhysicalSize` is a size in the screen's pixels.
/// Why:
///     The software window is sized in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Size = { width: number; height: number };
/// ```
use slint::PhysicalSize;

use crate::ui_screen_view::Route;

/// The closed button shows as a disc:
/// the corner of its box is the window's own background,
/// not the button's color and not the deck's,
/// because the circle clips the card under it.
#[test]
fn clips_the_closed_button_to_a_circle() {
    let surface = crate::ui_render_support::install_software_platform();
    let window =
        crate::DeckAsAButtonWindow::new().expect("the window builds on the software renderer");
    crate::ui_deck_labels::wire_deck_labels(window.global::<crate::DeckLabels>());
    let (width, height): (usize, usize) = (370, 427);
    surface.set_size(PhysicalSize::new(width as u32, height as u32));
    window.show().expect("the window shows");
    let frame = crate::ui_render_support::draw_frame(&surface, width, height);
    // The button is 56 px, 16 px from the right and bottom edges, so its box starts at (298, 355) and its disc is centred
    // on (326, 383). The corner of the box lies outside the disc and past the reach of its shadow; the point near the
    // foot lies on the disc.
    let background = frame.at(4, 4);
    let corner = frame.at(width - 71, height - 71);
    let inside = frame.at(width - 44, height - 20);
    assert_ne!(inside, background, "the disc is drawn");
    assert_eq!(corner, background, "the box's corner is clipped away");
}

/// Frames drawn in steps of 16 ms over `milliseconds`.
fn frames(
    rendered: &crate::ui_render_support::Rendered,
    milliseconds: u64,
) -> u64 {
    return (0..milliseconds / FRAME_MS)
        .filter(|_| return rendered.frame_after(FRAME_MS).is_some())
        .count() as u64;
}

/// One frame of a 60 Hz screen,
/// in whole milliseconds.
const FRAME_MS: u64 = 16;
/// Longer than the longest motion with its delay.
const SETTLED_MS: u64 = 640;
/// How long the longest motion of an opening takes:
/// the centre's travel.
const OPENING_MS: u64 = 383;

/// A closed button costs nothing:
/// no frame is drawn while time passes,
/// nor when the hidden deck's position moves.
/// The control:
/// a change the button does show draws one,
/// and an opening draws a frame for each step of its way and
/// then stops.
#[test]
fn draws_no_frame_while_closed_and_one_for_each_step_of_an_opening() {
    let rendered = crate::ui_render_support::Rendered::new(370, 427);
    let app = &rendered.app;
    assert!(app.get_deck_short(), "a short window");
    let _ = frames(&rendered, SETTLED_MS);
    assert_eq!(
        frames(&rendered, SETTLED_MS),
        0,
        "time passing draws nothing"
    );
    app.set_position(150.0);
    app.set_position_text("2:30".into());
    assert_eq!(
        frames(&rendered, SETTLED_MS),
        0,
        "the position of a hidden deck draws nothing"
    );
    app.set_playing(true);
    assert!(
        frames(&rendered, SETTLED_MS) > 0,
        "the button shows what plays"
    );
    app.set_deck_open(true);
    let opening = frames(&rendered, SETTLED_MS);
    let steps = OPENING_MS / FRAME_MS;
    assert!(
        opening >= steps && opening <= steps + 3,
        "{opening} frames for {steps} steps"
    );
    println!("frames of an opening: {opening}");
    assert_eq!(
        frames(&rendered, SETTLED_MS),
        0,
        "an open deck at rest draws nothing"
    );
}

/// A Settings page that is closed leaves nothing behind that draws:
/// with the deck folded into the button,
/// changing the playing time draws no frame.
#[test]
fn a_hidden_settings_page_draws_no_frame_when_the_position_changes() {
    let rendered = crate::ui_render_support::Rendered::new(370, 427);
    let app = &rendered.app;
    app.set_playing(true);
    let _ = frames(&rendered, SETTLED_MS);
    app.set_route(Route::Settings.to_int());
    let _ = frames(&rendered, SETTLED_MS);
    app.set_route(Route::Player.to_int());
    let _ = frames(&rendered, SETTLED_MS);
    app.set_position(150.0);
    app.set_position_text("2:30".into());
    assert_eq!(
        frames(&rendered, SETTLED_MS),
        0,
        "a hidden Settings page draws nothing when the position changes"
    );
}

/// A Search page that is closed leaves nothing behind that draws:
/// with the deck folded into the button,
/// changing the playing time draws no frame.
#[test]
fn a_closed_search_draws_no_frame_when_the_position_changes() {
    let rendered = crate::ui_render_support::Rendered::new(370, 427);
    let app = &rendered.app;
    app.set_playing(true);
    let _ = frames(&rendered, SETTLED_MS);
    app.set_route(Route::Search.to_int());
    let _ = frames(&rendered, SETTLED_MS);
    app.set_route(Route::Player.to_int());
    let _ = frames(&rendered, SETTLED_MS);
    app.set_position(150.0);
    app.set_position_text("2:30".into());
    assert_eq!(
        frames(&rendered, SETTLED_MS),
        0,
        "a closed Search draws nothing when the position changes"
    );
}

/// The folder list of a narrow window that is closed leaves nothing behind that draws:
/// with the deck folded into the button,
/// changing the playing time draws no frame.
#[test]
fn the_closed_folder_list_of_a_narrow_window_draws_no_frame_when_the_position_changes() {
    let rendered = crate::ui_render_support::Rendered::new(370, 427);
    let app = &rendered.app;
    app.set_playing(true);
    let _ = frames(&rendered, SETTLED_MS);
    app.set_picker_open(true);
    let _ = frames(&rendered, SETTLED_MS);
    app.set_picker_open(false);
    let _ = frames(&rendered, SETTLED_MS);
    app.set_position(150.0);
    app.set_position_text("2:30".into());
    assert_eq!(
        frames(&rendered, SETTLED_MS),
        0,
        "the closed folder list of a narrow window draws nothing when the position changes"
    );
}

/// A tooltip of a control that went leaves with it:
/// after the pointer rested on a mode and Escape closed the deck,
/// the window differs from before the opening only where the button has its keyboard ring.
#[test]
fn leaves_no_tooltip_behind_when_escape_closes_under_a_resting_pointer() {
    let rendered = crate::ui_render_support::Rendered::new(370, 427);
    let app = &rendered.app;
    let _ = frames(&rendered, SETTLED_MS);
    let before = rendered.frame();
    app.set_deck_open(true);
    let _ = frames(&rendered, SETTLED_MS);
    // On the last of the mode control's four, where the pointer rests long enough for its tooltip.
    rendered.move_pointer_to(260.0, 390.0);
    let _ = frames(&rendered, SETTLED_MS);
    rendered.wait(TOOLTIP_WAIT_MS);
    crate::ui_test_support::tap(app, "Escape");
    let _ = frames(&rendered, SETTLED_MS);
    let after = rendered.frame();
    let (left, top, _, _) = before
        .differing_box(&after)
        .expect("the keyboard ring at least");
    assert!(
        left >= BUTTON_LEFT && top >= BUTTON_TOP,
        "something else stayed: from {left} {top}"
    );
}

/// Longer than a tooltip waits before it shows.
const TOOLTIP_WAIT_MS: u64 = 2_000;
/// Where the button's ring begins across in a window of 370 by 427:
/// the button's left edge less the ring.
const BUTTON_LEFT: usize = 370 - 16 - 56 - 4;
/// Where it begins down.
const BUTTON_TOP: usize = 427 - 16 - 56 - 4;
