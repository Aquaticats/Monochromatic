//! Rendered tests of the colours of the Undo and notice pill decided by D8
//! as amended on 2026-12-04.
//!
//! What:
//! each test draws the real window on the software renderer with one feedback message showing,
//! reads the pixels inside the message's card,
//! and compares them with the theme's inverse roles,
//! once in the light scheme and once in the dark one.
//! Why:
//! D8 as amended says the pill takes the theme's inverse surface,
//! its text the inverse on-surface and its Undo action the inverse primary;
//! before this record the pill was drawn in the raised surface colour,
//! which is 1.23 to 1 against the light list and 1.28 to 1 against the dark one,
//! so its edge barely showed.
//! A test that reads the theme's properties alone cannot see which colour a component was given,
//! so these tests read the pixels the window paints.
//! Note:
//! one platform is installed per test thread,
//! so a test builds one `Rendered` and switches its scheme between reads.

use std::path::PathBuf;

/// What:
/// `use i_slint_backend_testing::ElementHandle;` imports the handle on one element of the built window.
/// Why:
/// the card's box is where the pixels to read are,
/// and the testing backend is what names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementHandle } from "i-slint-backend-testing";
/// ```
use i_slint_backend_testing::ElementHandle;
/// What:
/// `use slint::ComponentHandle;` imports the trait that gives a window component its globals.
/// Why:
/// the theme's roles and the scheme override are read through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentHandle } from "slint";
/// ```
use slint::ComponentHandle;

/// What:
/// `use crate::Theme;` imports the window's theme global,
/// which holds the roles and the scheme choice.
/// Why:
/// the pill's colours must be the roles the theme reports,
/// so the test asks the theme rather than carrying hex values of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Theme } from "./theme.slint";
/// ```
use crate::Theme;
/// What:
/// `use crate::ui_render_support::{...}` imports the software-rendered window,
/// its pixels and the element box reader.
/// Why:
/// the colours under test are properties of the drawn picture,
/// so a test needs the renderer,
/// the frame and the card's position in the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Frame, Rendered, boxOf } from "./ui_render_support";
/// ```
use crate::ui_render_support::{
    Frame,
    Rendered,
    box_of,
};
/// What:
/// `use music_player::oklch::{Srgb8, composite_over};` imports the colour value the roles are held as,
/// and the blend a translucent layer performs over an opaque surface.
/// Why:
/// the pixel a hovered layer paints is that blend,
/// so the test builds the colour it expects from the roles rather than carrying a hex value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Srgb8, compositeOver } from "music-player/oklch";
/// ```
use music_player::oklch::{
    Srgb8,
    composite_over,
};
/// What:
/// `use music_player::theme_roles::HOVER_ALPHA;` imports the coverage the hover state layer draws with,
/// 8 percent.
/// Why:
/// the action's layer is measured at that coverage,
/// and a number typed in the test could drift from what the markup draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOVER_ALPHA } from "music-player/theme_roles";
/// ```
use music_player::theme_roles::HOVER_ALPHA;

/// What:
/// `SETTLE_MS` is how long a message is given to finish its fade in before its pixels are read,
/// 300 ms,
/// longer than the 120 ms of `Theme.motion-enter`.
/// Why:
/// the card starts fully transparent,
/// and a frame read mid-fade would blend the card's colour with the list behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLE_MS = 300;
/// ```
const SETTLE_MS: u64 = 700;

/// What:
/// `WINDOW` is the size of the README gallery's narrow capture,
/// 443 by 900 logical pixels,
/// so the message floats over the track list of the folded layout.
/// Why:
/// that is the window a person sees the pill in,
/// and its width bounds the card so the card stays content width over the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW = { width: 443, height: 900 };
/// ```
const WINDOW: (usize, usize) = (443, 900);

/// What:
/// `LEAST_TEXT_PIXELS` is the fewest pixels of one colour a message's text or action label must cover,
/// 12,
/// well under what the two strings here paint and well over an antialiased fringe.
/// Why:
/// a text colour that the card never uses shows as zero pixels,
/// and a count of at least a dozen cannot come from a single antialiased edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEAST_TEXT_PIXELS = 12;
/// ```
const LEAST_TEXT_PIXELS: usize = 12;

/// What:
/// `UNDO_TEXT` is the message a Move to trash shows,
/// with the action label D8 asks for.
/// Why:
/// the Undo message is the one kind that draws an action,
/// so it is the only one whose action colour can be measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNDO_TEXT = "Moved 04 Quo Vadis.wav to the trash";
/// ```
const UNDO_TEXT: &str = "Moved 04 Quo Vadis.wav to the trash";

/// What:
/// `NOTICE_TEXT` is the text of the Copy filename message the gallery captures,
/// about 45 characters long,
/// so it fits one line of the narrowest window.
/// Why:
/// the notice is the other kind the pill draws,
/// and its card has no action,
/// so this test measures only its fill and its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTICE_TEXT = "Copied 04 Quo Vadis.wav to the clipboard";
/// ```
const NOTICE_TEXT: &str = "Copied 04 Quo Vadis.wav to the clipboard";

/// What:
/// `channel_color(color)` gives a Slint colour as `[red, green, blue]`,
/// dropping its alpha.
/// Why:
/// the frame's pixels are three channels,
/// and the roles are opaque,
/// so the two compare directly as arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function channelColor(color: Color): [number, number, number] {
///   return [color.red(), color.green(), color.blue()];
/// }
/// ```
fn channel_color(color: slint::Color) -> [u8; 3] {
    // What:     `return [red, green, blue]` builds the three-item array from the colour's channel readings.
    // Why:      a frame pixel and a role then compare with one `==`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [color.red(), color.green(), color.blue()];
    // ```
    return [color.red(), color.green(), color.blue()];
}

/// What:
/// `hex(color)` writes `[red, green, blue]` as `#RRGGBB` for the failure messages and for the printed evidence.
/// Why:
/// a reader compares a hex value with the role table at a glance,
/// and a list of three numbers takes a second look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hex(pixel: [number, number, number]): string {
///   return "#" + pixel.map((c) => c.toString(16).padStart(2, "0")).join("");
/// }
/// ```
fn hex(color: [u8; 3]) -> String {
    // What:     `format!` builds the string from the three channels in upper-case hex, two digits each.
    // Why:      every colour printed by this test then reads the way the decisions record writes them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `#${hex2(pixel[0])}${hex2(pixel[1])}${hex2(pixel[2])}`;
    // ```
    return format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
}

/// What:
/// `pill_card(app)` gives the box of the one message card on screen,
/// as `(x, y, width, height)` in logical pixels.
/// Why:
/// the card is the drawn pill,
/// and its box is the area whose pixels are the pill's fill,
/// text and action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pillCard(app: AppWindow): [number, number, number, number] {
///   return boxOf(findByElementId(app, "FeedbackOverlay::card").next().value);
/// }
/// ```
fn pill_card(app: &crate::AppWindow) -> (f32, f32, f32, f32) {
    // What:     `find_by_element_id` answers an iterator over the elements with the markup's qualified id;
    //           `next()` takes the first, and `expect(...)` stops the test with that message when there is none.
    // Why:      a test that measured no card would pass on nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const card = ElementHandle.findByElementId(app, "FeedbackOverlay::card").next();
    // if (card == null) throw new Error("a feedback message should be showing");
    // ```
    let card: ElementHandle = ElementHandle::find_by_element_id(app, "FeedbackOverlay::card")
        .next()
        .expect("a feedback message should be showing");
    // What:     `box_of(&card)` reads that element's window position and size; `&card` lends it read-only.
    // Why:      the pixel reads below are placed inside that box.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return boxOf(card);
    // ```
    return box_of(&card);
}

/// What:
/// `pixels_inside(frame, card)` lists every pixel of a frame that lies inside the card's box,
/// row by row.
/// Why:
/// the fill,
/// the text and the label are three colours in one box,
/// so the box is counted rather than sampled at one point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pixelsInside(frame: Frame, card: Box): [number, number, number][] {
///   const pixels = [];
///   for (let y = Math.ceil(card.y); y < Math.floor(card.y + card.height); y++) {
///     for (let x = Math.ceil(card.x); x < Math.floor(card.x + card.width); x++) pixels.push(frame.at(x, y));
///   }
///   return pixels;
/// }
/// ```
fn pixels_inside(
    frame: &Frame,
    card: (f32, f32, f32, f32),
) -> Vec<[u8; 3]> {
    // What:     `Vec::new()` makes an empty growable list to push the pixels into; its siblings are `&[T]`, a borrowed
    //           view, and `[T; N]`, a fixed length.
    // Why:      the count of pixels in a card is known only once the layout ran, so the list grows as it is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pixels: [number, number, number][] = [];
    // ```
    let mut pixels: Vec<[u8; 3]> = Vec::new();
    // What:     `as usize` converts the f32 row and column bounds to whole pixel indexes; `f32` is a 32-bit float.
    // Why:      the frame is indexed in whole pixels, while a layout box may end in a fraction.
    // Gotcha:   `as` on a negative float saturates to 0 rather than throwing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = Math.ceil(card[1]);
    // ```
    let top: usize = card.1.ceil().max(0.0) as usize;
    let left: usize = card.0.ceil().max(0.0) as usize;
    let bottom: usize = (card.1 + card.3).floor().max(0.0) as usize;
    let right: usize = (card.0 + card.2).floor().max(0.0) as usize;
    for y in top..bottom.min(frame.height) {
        for x in left..right.min(frame.width) {
            pixels.push(frame.at(x, y));
        }
    }
    // What:     `return pixels;` hands the collected pixels to the caller.
    // Why:      the caller counts them per colour.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pixels;
    // ```
    return pixels;
}

/// What:
/// `count_of(pixels, color)` counts how many of a card's pixels are exactly a colour.
/// Why:
/// a text or label colour the card never paints counts zero,
/// which is what the old raised-surface mapping gave for every inverse role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countOf(pixels: Pixel[], color: Pixel): number {
///   return pixels.filter((pixel) => pixel === color).length;
/// }
/// ```
fn count_of(
    pixels: &[[u8; 3]],
    color: [u8; 3],
) -> usize {
    // What:     `iter().filter(...).count()` walks every pixel, keeps those equal to the colour and counts them;
    //           `|pixel| ...` is a closure, and `*pixel` reads the value it points at.
    // Why:      the count is the evidence that a colour is drawn at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pixels.filter((pixel) => pixel[0] === color[0] && pixel[1] === color[1] && pixel[2] === color[2]).length;
    // ```
    return pixels
        .iter()
        .filter(|pixel| return **pixel == color)
        .count();
}

/// What:
/// `most_common(pixels)` gives the colour that covers the most of a card and how many pixels it covers.
/// Why:
/// the card's own fill is what its background paints,
/// and it must be the inverse surface rather than any other role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mostCommon(pixels: Pixel[]): [Pixel, number] {
///   const counts = new Map<Pixel, number>();
///   for (const pixel of pixels) counts.set(pixel, (counts.get(pixel) ?? 0) + 1);
///   return [...counts.entries()].sort((a, b) => b[1] - a[1])[0];
/// }
/// ```
fn most_common(pixels: &[[u8; 3]]) -> ([u8; 3], usize) {
    // What:     `Vec<([u8; 3], usize)>` is a list of colour-and-count pairs.
    // Why:      the fill is found by counting colours, not by guessing where the text is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counts: [Pixel, number][] = [];
    // ```
    let mut counts: Vec<([u8; 3], usize)> = Vec::new();
    for pixel in pixels {
        // What:     `iter_mut().find(...)` looks for the pair already holding this colour;
        //           `|entry| entry.0 == *pixel` is the closure that compares it.
        // Why:      one pair per colour keeps the list short.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seen = counts.find(([color]) => color === pixel);
        // ```
        let seen: Option<&mut ([u8; 3], usize)> =
            counts.iter_mut().find(|entry| return entry.0 == *pixel);
        // What:     `match seen { Some(entry) => ..., None => ... }` takes the optional pair apart:
        //           the colour was already counted, or it is new.
        // Why:      the count of a repeated colour rises and a new colour starts at one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (seen) seen[1] += 1; else counts.push([pixel, 1]);
        // ```
        match seen {
            // What:     `Some(entry)` is the present case; `entry.1 += 1` raises that colour's count.
            // Why:      the pixel repeats a colour already in the list.
            Some(entry) => entry.1 += 1,
            // What:     `None` is the absent case, so the colour is pushed as a new pair counting one.
            // Why:      every colour of the card gets one pair.
            None => counts.push((*pixel, 1)),
        };
    }
    // What:     `sort_by_key` orders the pairs by count; `|entry| std::cmp::Reverse(entry.1)` sorts them downward,
    //           and `counts[0]` reads the first pair, or `([0, 0, 0], 0)` for an empty list through `unwrap_or`.
    // Why:      the fill is the pair with the highest count, whatever else the card paints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // counts.sort((a, b) => b[1] - a[1]);
    // return counts[0] ?? [[0, 0, 0], 0];
    // ```
    counts.sort_by_key(|entry| return std::cmp::Reverse(entry.1));
    return counts.first().copied().unwrap_or(([0, 0, 0], 0));
}

/// What:
/// `assert_pill_colours(app, frame, scheme_name)` checks one scheme's pill against the theme's inverse roles.
/// Why:
/// the fill,
/// the text and the action are three separate claims,
/// and a failure must name which of them and which measured colour missed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertPillColours(app: AppWindow, frame: Frame, scheme: string, withAction: boolean): void { ... }
/// ```
fn assert_pill_colours(
    app: &crate::AppWindow,
    frame: &Frame,
    scheme_name: &str,
    with_action: bool,
) {
    // What:     `app.global::<Theme>()` reaches the theme global the markup declares.
    // Why:      the expected colours are the roles the window reports, never literals of the test's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theme = app.global("Theme");
    // ```
    let theme = app.global::<Theme>();
    // Fill the pill must paint.
    let fill: [u8; 3] = channel_color(theme.get_inverse_surface());
    // Colour the message text and the glyphs must paint.
    let content: [u8; 3] = channel_color(theme.get_inverse_on_surface());
    // Colour the action label must paint.
    let action: [u8; 3] = channel_color(theme.get_inverse_primary());
    // The card's box in the frame.
    let card: (f32, f32, f32, f32) = pill_card(app);
    // Every pixel inside the card.
    let pixels: Vec<[u8; 3]> = pixels_inside(frame, card);
    // The colour covering most of the card, and how many pixels it covers.
    let (dominant, dominant_count) = most_common(&pixels);
    // What:     `println!` writes the measured colours into the run's output, which is the evidence a reader checks.
    // Why:      the report quotes these numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`${scheme}: fill ${hex(fill)}, content ${hex(content)}, action ${hex(action)}; card paints ${hex(dominant)} x${dominantCount}`);
    // ```
    println!(
        "{scheme_name}: fill {}, content {}, action {}; card paints {} over {dominant_count} of {} pixels",
        hex(fill),
        hex(content),
        hex(action),
        hex(dominant),
        pixels.len()
    );
    // What:     `assert_eq!` compares the card's dominant colour with the inverse surface and prints both when they differ.
    // Why:      the pill's fill is the whole point of D8's amendment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (dominant !== fill) throw new Error(`${scheme} pill fill is ${hex(dominant)}, not the inverse surface ${hex(fill)}`);
    // ```
    assert_eq!(
        dominant, fill,
        "{scheme_name}: the pill's fill must be the inverse surface"
    );
    // What:     `assert!(...)` checks that the fill covers most of the card.
    // Why:      a card painted mostly in some other colour would still pass the comparison above if that colour were the
    //           inverse surface, so the count says the fill is the card's background.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (dominantCount < pixels.length / 2) throw new Error("the fill is not what the card mostly paints");
    // ```
    assert!(
        dominant_count > pixels.len() / 2,
        "{scheme_name}: the inverse surface covers only {dominant_count} of {} pixels",
        pixels.len()
    );
    // Pixels painted in the content colour.
    let content_count: usize = count_of(&pixels, content);
    // What:     `assert!` checks that the text colour is drawn at least `LEAST_TEXT_PIXELS` times.
    // Why:      the message text and the dismiss glyph are the content colour, and zero would mean the mapping is wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (contentCount < LEAST_TEXT_PIXELS) throw new Error("the text is not the inverse on-surface");
    // ```
    assert!(
        content_count >= LEAST_TEXT_PIXELS,
        "{scheme_name}: the inverse on-surface {} paints only {content_count} pixels of the card",
        hex(content)
    );
    if !with_action {
        return;
    }
    // Pixels painted in the action colour.
    let action_count: usize = count_of(&pixels, action);
    // What:     `assert!` checks that the action label's colour is drawn at least `LEAST_TEXT_PIXELS` times.
    // Why:      the Undo label is the only place the inverse primary shows, so its count is that claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (actionCount < LEAST_TEXT_PIXELS) throw new Error("the Undo label is not the inverse primary");
    // ```
    assert!(
        action_count >= LEAST_TEXT_PIXELS,
        "{scheme_name}: the inverse primary {} paints only {action_count} pixels of the card",
        hex(action)
    );
}

/// What:
/// `read_both_schemes(rendered, with_action)` draws the pill in the light scheme and in the dark one and checks each.
/// Why:
/// D8's amendment names both schemes,
/// where the pill is dark in light mode and light in dark mode,
/// and one scheme alone would not show the inversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBothSchemes(rendered: Rendered, withAction: boolean): void {
///   for (const [scheme, name] of [[1, "light"], [2, "dark"]]) {
///     rendered.app.global("Theme").set_scheme_override(scheme);
///     rendered.wait(SETTLE_MS);
///     assertPillColours(rendered.app, rendered.frame(), name, withAction);
///   }
/// }
/// ```
fn read_both_schemes(
    rendered: &Rendered,
    with_action: bool,
) {
    for (scheme, scheme_name) in [(1, "light"), (2, "dark")] {
        // What:     `set_scheme_override(scheme)` forces one scheme, 1 for light and 2 for dark.
        // Why:      the appearance the roles are read in must be the appearance the frame is drawn in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rendered.app.global("Theme").set_scheme_override(scheme);
        // ```
        rendered.app.global::<Theme>().set_scheme_override(scheme);
        // What:     `wait(SETTLE_MS)` moves the test clock forward frame by frame, so a fade has finished.
        // Why:      the card starts transparent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(SETTLE_MS);
        // ```
        rendered.wait(SETTLE_MS);
        assert_pill_colours(&rendered.app, &rendered.frame(), scheme_name, with_action);
    }
}

#[test]
fn the_undo_pill_takes_the_inverse_roles_in_both_schemes() {
    // What:     `Rendered::new(width, height)` builds the real window on the software renderer, in the light scheme,
    //           with the test library loaded.
    // Why:      the pixels under test only exist in a drawn window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rendered = Rendered.create(WINDOW[0], WINDOW[1]);
    // ```
    let rendered = Rendered::new(WINDOW.0, WINDOW.1);
    // What:     `show_undo(app, text, path)` adds the Undo message with its action label; `PathBuf::from(...)` builds the
    //           path it would restore, which this test never presses.
    // Why:      the Undo message is the one kind that draws an action label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showUndo(rendered.app, UNDO_TEXT, "/nonexistent-undo-target");
    // ```
    crate::ui_overlays::show_undo(
        &rendered.app,
        UNDO_TEXT,
        PathBuf::from("/nonexistent-undo-target"),
    );
    rendered.wait(SETTLE_MS);
    read_both_schemes(&rendered, true);
}

#[test]
fn the_notice_pill_takes_the_inverse_roles_in_both_schemes() {
    // What:     `Rendered::new(...)` builds the drawn window as above.
    // Why:      the notice's card is the same pill without an action.
    let rendered = Rendered::new(WINDOW.0, WINDOW.1);
    // What:     `show_notice(app, text)` adds a message with no action label.
    // Why:      D8's amendment covers the notice as well as the Undo message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showNotice(rendered.app, NOTICE_TEXT);
    // ```
    crate::ui_overlays::show_notice(&rendered.app, NOTICE_TEXT);
    rendered.wait(SETTLE_MS);
    read_both_schemes(&rendered, false);
}

/// What:
/// `action_target(app)` gives the box of the Undo message's action button,
/// the 48 px target its hover and pressed layer fills,
/// as `(x, y, width, height)` in logical pixels.
/// Why:
/// the layer under test is drawn inside that target,
/// so the pointer has to be moved onto it and its pixels read there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function actionTarget(app: AppWindow): [number, number, number, number] {
///   return boxOf(findByElementId(app, "FeedbackOverlay::action-target").next().value);
/// }
/// ```
fn action_target(app: &crate::AppWindow) -> (f32, f32, f32, f32) {
    // What:     `ElementHandle::find_by_element_id(app, "FeedbackOverlay::action-target")` answers an iterator over the
    //           elements with that id; `next()` takes the first and `expect(...)` stops the test when there is none.
    // Why:      a test that measured no action target would pass on nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = ElementHandle.findByElementId(app, "FeedbackOverlay::action-target").next();
    // ```
    let target: ElementHandle =
        ElementHandle::find_by_element_id(app, "FeedbackOverlay::action-target")
            .next()
            .expect("the Undo message should show its action");
    // What:     `box_of(&target)` reads that element's window position and size.
    // Why:      the pointer position and the pixel read are both placed inside that box.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return boxOf(target);
    // ```
    return box_of(&target);
}

/// What:
/// `layer_under(pixel, expected)` says how far a pixel is from the colour a hovered layer should paint,
/// the largest difference of its three channels.
/// Why:
/// the renderer rounds each channel of the blend,
/// so a drawn layer can sit a unit away from the arithmetic without being another colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layerUnder = (pixel: Pixel, expected: Pixel): number =>
///   Math.max(...pixel.map((channel, index) => Math.abs(channel - expected[index])));
/// ```
fn layer_under(
    pixel: [u8; 3],
    expected: [u8; 3],
) -> i32 {
    // What:     `zip` pairs the pixel's channels with the expected ones, `map` takes each difference and `max`
    //           keeps the largest; `i32::from(*left)` widens a `u8` so the subtraction can go negative.
    // Why:      one number says whether the pixel is the blend at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(...pixel.map((channel, index) => Math.abs(channel - expected[index])));
    // ```
    return pixel
        .iter()
        .zip(expected.iter())
        .map(|(left, right)| return (i32::from(*left) - i32::from(*right)).abs())
        .max()
        .unwrap_or(0);
}

/// What:
/// `hovered_layer(tint, fill)` is the colour an 8 percent layer of `tint` paints over the pill's `fill`.
/// Why:
/// the action's layer is drawn in the action's own colour,
/// which is what this test checks against the drawn pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hoveredLayer = (tint: Srgb8, fill: Srgb8): Srgb8 => compositeOver(tint, HOVER_ALPHA, fill);
/// ```
fn hovered_layer(
    tint: [u8; 3],
    fill: [u8; 3],
) -> [u8; 3] {
    // What:     `Srgb8 { red, green, blue }` builds an opaque colour from three channel values;
    //           `composite_over(tint_value, HOVER_ALPHA, fill_value)` blends the layer over the fill.
    // Why:      the renderer performs that same blend when it paints a translucent fill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blended = compositeOver(tintValue, HOVER_ALPHA, fillValue);
    // ```
    let tint_value = Srgb8 {
        red: tint[0],
        green: tint[1],
        blue: tint[2],
    };
    let fill_value = Srgb8 {
        red: fill[0],
        green: fill[1],
        blue: fill[2],
    };
    let blended: Srgb8 = composite_over(tint_value, HOVER_ALPHA, fill_value);
    // What:     `[blended.red, blended.green, blended.blue]` hands the three channels back as the array the frame
    //           pixels are read as.
    // Why:      the comparison below is between two arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [blended.red, blended.green, blended.blue];
    // ```
    return [blended.red, blended.green, blended.blue];
}

#[test]
fn the_undo_action_layer_takes_the_action_colour() {
    // What:     `Rendered::new(...)` builds the drawn window with the Undo message's action showing.
    // Why:      the layer exists only while the pointer is over the action.
    let rendered = Rendered::new(WINDOW.0, WINDOW.1);
    // What:     `crate::ui_overlays::show_undo(...)` adds the Undo message with its action label and the path it would
    //           restore; `PathBuf::from("...")` builds that path, which this test never presses.
    // Why:      the action's layer is drawn only for a message that offers an action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showUndo(rendered.app, UNDO_TEXT, "/nonexistent-undo-target");
    // ```
    crate::ui_overlays::show_undo(
        &rendered.app,
        UNDO_TEXT,
        PathBuf::from("/nonexistent-undo-target"),
    );
    // What:     `rendered.wait(SETTLE_MS)` moves the test clock past the card's fade-in.
    // Why:      a frame read mid-fade would blend the card with the list behind it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rendered.wait(SETTLE_MS);
    // ```
    rendered.wait(SETTLE_MS);
    // What:     `for (scheme, scheme_name) in [(1, "light"), (2, "dark")]` walks a pair of values per turn: the scheme
    //           override the theme takes and the name the failure message prints.
    // Why:      D8's amendment names both schemes, and the pill's action colour is the other scheme's primary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [scheme, schemeName] of [[1, "light"], [2, "dark"]]) { ... }
    // ```
    for (scheme, scheme_name) in [(1, "light"), (2, "dark")] {
        // What:     `set_scheme_override(1 | 2)` forces one scheme, then `wait` lets the window redraw in it.
        // Why:      the roles are read in the scheme the frame is drawn in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rendered.app.global("Theme").setSchemeOverride(scheme);
        // await rendered.wait(SETTLE_MS);
        // ```
        rendered.app.global::<Theme>().set_scheme_override(scheme);
        rendered.wait(SETTLE_MS);
        // What:     `rendered.app.global::<Theme>()` reads the window's theme global, whose getters answer the roles.
        // Why:      the expected colours are the roles the window reports, never literals of the test's own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const theme = rendered.app.global("Theme");
        // ```
        let theme = rendered.app.global::<Theme>();
        // What:     `channel_color(...)` turns a role into the `[red, green, blue]` array the frame pixels are read as.
        // Why:      the pill's fill, its action colour and its content colour are the three corners of the comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fill = channelColor(theme.inverseSurface);
        // const action = channelColor(theme.inversePrimary);
        // const content = channelColor(theme.inverseOnSurface);
        // ```
        let fill: [u8; 3] = channel_color(theme.get_inverse_surface());
        let action: [u8; 3] = channel_color(theme.get_inverse_primary());
        let content: [u8; 3] = channel_color(theme.get_inverse_on_surface());
        // What:     `let (x, y, width, _height) = action_target(...)` takes the target's box apart; `_height` is a
        //           deliberately unused field, marked by its leading underscore.
        // Why:      the pointer and the pixel read both sit inside that box.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [x, y, width] = actionTarget(rendered.app);
        // ```
        let (x, y, width, _height) = action_target(&rendered.app);
        // What:     `rendered.move_pointer_to(x + width / 2.0, y + 6.0)` puts the pointer in the middle of the target,
        //           six pixels below its top edge, which is inside the layer and above the label's glyphs.
        // Why:      a point on a glyph would read the label's colour rather than the layer's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rendered.movePointerTo(x + width / 2, y + 6);
        // ```
        rendered.move_pointer_to(x + width / 2.0, y + 6.0);
        // What:     `rendered.frame()` draws the window and gives its pixels once the hover fade has ended.
        // Why:      the hovered layer is what that frame holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frame = rendered.frame();
        // ```
        let frame: Frame = rendered.frame();
        // What:     `as usize` converts the float column and row to whole pixel indexes; `f32` is a 32-bit float and
        //           `usize` is the unsigned integer that indexes memory (siblings: `u32`, `u64`, `i32`).
        // Why:      the frame is indexed in whole pixels while a layout box may end in a fraction.
        // Gotcha:   `as` on a negative float saturates to 0 rather than throwing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const px = Math.round(x + width / 2);
        // const py = Math.round(y + 6);
        // ```
        let px: usize = (x + width / 2.0).round().max(0.0) as usize;
        let py: usize = (y + 6.0).round().max(0.0) as usize;
        // What:     `frame.at(px, py)` reads the three channels of that pixel.
        // Why:      it is the drawn layer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pixel = frame.at(px, py);
        // ```
        let pixel: [u8; 3] = frame.at(px, py);
        // What:     `hovered_layer(action, fill)` is the colour an 8 percent layer of the action colour paints there.
        // Why:      that is what the pill's action draws, so it is the expected pixel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = hoveredLayer(action, fill);
        // ```
        let expected: [u8; 3] = hovered_layer(action, fill);
        // What:     `hovered_layer(content, fill)` is the layer tinted with the pill's content colour.
        // Why:      the branch drew that layer before this change, so the failure message names it as the other candidate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const contentLayer = hoveredLayer(content, fill);
        // ```
        let content_layer: [u8; 3] = hovered_layer(content, fill);
        // What:     `println!` writes the roles, the pixel and both candidate layers into the run's output.
        // Why:      the report quotes these numbers, which is what makes the claim checkable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(`${schemeName}: action ${hex(action)} ... pixel ${hex(pixel)}`);
        // ```
        println!(
            "{scheme_name}: action {}, content {}, fill {}; pixel {px},{py} is {}; the action's layer {} , the content's layer {}",
            hex(action),
            hex(content),
            hex(fill),
            hex(pixel),
            hex(expected),
            hex(content_layer)
        );
        assert!(
            layer_under(pixel, expected) <= 2,
            "{scheme_name}: the hovered action layer at {px},{py} is {}, not the action's own colour over the pill {} (the content's layer would be {})",
            hex(pixel),
            hex(expected),
            hex(content_layer)
        );
    }
}
