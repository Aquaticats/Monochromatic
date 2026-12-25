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

/// The closed button shows as a disc:
/// the corner of its box is the window's own background,
/// not the button's color and not the deck's,
/// because the circle clips the card under it.
#[test]
fn clips_the_closed_button_to_a_circle() {
    let surface = crate::ui_render_support::install_software_platform();
    let window = crate::DeckAsAButtonWindow::new().expect("the window builds on the software renderer");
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
