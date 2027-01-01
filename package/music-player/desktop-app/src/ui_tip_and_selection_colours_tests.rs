//! Rendered tests of the colours of every tip and of selected text in Search and the template editor.
//!
//! What:
//! each test draws the real window on the software renderer,
//! shows a tip by resting the pointer on a control or a shortened name,
//! or selects text in one of the two fields with the keyboard,
//! reads the pixels the window paints in the light and the dark scheme,
//! and compares them with the theme's own roles.
//! Why:
//! Slint's default tooltip and selection colours follow its own palette,
//! not the player's accent-derived roles,
//! and a test that reads the theme's properties alone cannot see which colour a component was given,
//! so these tests read the pixels the window paints.

/// Import the owned path type used to build the test library's file path.
/// Siblings:
/// `&Path` borrows a path and `PathBuf` owns one.
/// Why:
/// the update that loads the test library needs paths that outlive the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are plain strings; there is nothing to import.
/// ```
use std::path::PathBuf;

/// Import the handle on one element of the built window.
/// Why:
/// the tests find the control to hover,
/// the active tip and the fields by their markup ids,
/// and read their boxes from the element tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementHandle } from "i-slint-backend-testing";
/// ```
use i_slint_backend_testing::ElementHandle;
/// Import the update type that loads the test library through the engine's own messages.
/// Why:
/// the full-name tip is shown only for a name wider than its pane,
/// so the test needs a track whose title is long enough to end in an ellipsis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Update } from "music-player/command";
/// ```
use music_player::command::Update;
/// Import the action names of the shortcut table.
/// Why:
/// the tests open Search and Settings with the same chord a person presses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShortcutAction } from "music-player/keymap";
/// ```
use music_player::keymap::ShortcutAction;
/// Import the pointer event types the click helper dispatches.
/// Why:
/// a click on a field or a settings row is sent to the window as the pointer events a person's hand produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowEvent = { kind: "pointerMoved"; position: Point } | { kind: "pointerPressed"; position: Point; button: "Left" } | { kind: "pointerReleased"; position: Point; button: "Left" };
/// ```
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
/// Import the component trait and the logical position type.
/// Why:
/// the window is reached through the trait,
/// and pointer positions are logical pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the window object and plain `{ x, y }` point objects; nothing to import.
/// ```
use slint::{
    ComponentHandle,
    LogicalPosition,
};

/// Import the software-rendered window,
/// its pixels and the element box reader.
/// Why:
/// the colours under test are properties of the drawn picture,
/// so a test needs the renderer,
/// the frame and the element geometry together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Frame, Rendered, boxOf } from "./ui_render_support";
/// ```
use crate::ui_render_support::{
    Frame,
    Rendered,
    box_of,
};
/// Import the shortcut pressing helper.
/// Why:
/// Search and Settings open through their real keyboard chords.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { press } from "./ui_test_shortcuts";
/// ```
use crate::ui_test_shortcuts::press;
/// Import the key helpers that select text in a field.
/// Why:
/// selecting all the text with Ctrl+A is what a person does before replacing a query or template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chord, settle, tap } from "./ui_test_support";
/// ```
use crate::ui_test_support::{
    chord,
    settle,
    tap,
};

/// What:
/// `WINDOW` is the README gallery's narrow capture size,
/// 443 by 900 logical pixels,
/// where Search and the template editor fill the window.
/// Why:
/// that is the window a person sees those pages in,
/// and its width bounds the panes so a long track title is cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW = { width: 443, height: 900 };
/// ```
const WINDOW: (usize, usize) = (443, 900);

/// What:
/// `SETTLE_MS` is how long a page fade or a scheme change is given before its pixels are read,
/// 700 ms,
/// longer than the 150 ms of the page fade and of `Theme.motion-enter`.
/// Why:
/// a frame read mid-fade would blend the page or the tip with what is behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLE_MS = 700;
/// ```
const SETTLE_MS: u64 = 700;

/// What:
/// `TOOLTIP_WAIT_MS` is how long the pointer rests before the tip is read,
/// 2000 ms,
/// longer than the 500 ms a tooltip waits before it shows.
/// Why:
/// the tip is not painted until its delay has passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLTIP_WAIT_MS = 2000;
/// ```
const TOOLTIP_WAIT_MS: u64 = 2000;

/// What:
/// `TOOLTIP_OFFSET_PX` is how far below the pointer Slint places a tooltip popup,
/// 8 px,
/// the default `offset` of Slint's synthesized `TooltipArea` (Slint 1.19.1 `builtin_elements.rs`).
/// Why:
/// a tooltip is its own popup tree,
/// whose elements report positions relative to the popup,
/// so the popup's origin in the window must be added before the drawn pixels are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLTIP_OFFSET_PX = 8;
/// ```
const TOOLTIP_OFFSET_PX: f32 = 8.0;

/// What:
/// `LEAST_TEXT_PIXELS` is the fewest pixels of one colour a tip's text or a selection's text must cover,
/// 12,
/// well under what the strings here paint and well over an antialiased fringe.
/// Why:
/// a text colour that the drawn surface never uses shows as zero pixels,
/// and a count of at least a dozen cannot come from one antialiased edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEAST_TEXT_PIXELS = 12;
/// ```
const LEAST_TEXT_PIXELS: usize = 12;

/// What:
/// `LEAST_SELECTION_FILL_PIXELS` is the fewest pixels of the selection background a selected field must cover,
/// 48,
/// a few glyph widths of the selected strings.
/// Why:
/// a field with no visible selection paints none of the accent fill,
/// while an eight-letter selection paints hundreds of pixels of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEAST_SELECTION_FILL_PIXELS = 48;
/// ```
const LEAST_SELECTION_FILL_PIXELS: usize = 48;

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
    // Return the three channels of an opaque role.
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
    // Format the three channels as two hex digits each.
    return format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
}

/// What:
/// `only_element(app, id)` gives the one visible element carrying a qualified markup id.
/// Why:
/// a test that found no element would otherwise pass on nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onlyElement(app: AppWindow, id: string): ElementHandle {
///   const found = findByElementId(app, id).filter((element) => element.size().width > 0);
///   if (found.length === 0) throw new Error(`no visible element ${id}`);
///   return found[0];
/// }
/// ```
fn only_element(
    app: &crate::AppWindow,
    id: &str,
) -> ElementHandle {
    // Collect the visible elements of that id; the hidden layout copy is skipped.
    let found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id)
        .filter(|element| return element.size().width > 0.0 && element.size().height > 0.0)
        .collect();
    return found
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no visible element has the id {id}"));
}

/// What:
/// `click_center(app, element)` presses and releases the left pointer button at the middle of an element.
/// Why:
/// a field takes the keyboard and a settings row opens its page through a real pointer click.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clickCenter(app: AppWindow, element: ElementHandle): void {
///   const [x, y, width, height] = boxOf(element);
///   const position = { x: x + width / 2, y: y + height / 2 };
///   app.window().dispatchEvent({ kind: "pointerMoved", position });
///   app.window().dispatchEvent({ kind: "pointerPressed", position, button: "Left" });
///   app.window().dispatchEvent({ kind: "pointerReleased", position, button: "Left" });
///   settle();
/// }
/// ```
fn click_center(
    app: &crate::AppWindow,
    element: &ElementHandle,
) {
    // The rounded centre keeps the pointer on a whole logical pixel.
    let (x, y, width, height) = box_of(element);
    let position = LogicalPosition::new((x + width / 2.0).round(), (y + height / 2.0).round());
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    settle();
}

/// What:
/// `hover_until_tip(rendered, element)` rests the pointer on an element's centre and waits for its tip,
/// returning the pointer's window position.
/// Why:
/// a tooltip shows only while the pointer is on its owner and after its delay,
/// and its popup is placed at the pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function hoverUntilTip(rendered: Rendered, element: ElementHandle): Promise<[number, number]> {
///   const [x, y, width, height] = boxOf(element);
///   const point: [number, number] = [Math.round(x + width / 2), Math.round(y + height / 2)];
///   rendered.movePointerTo(...point);
///   await rendered.wait(2000);
///   return point;
/// }
/// ```
fn hover_until_tip(
    rendered: &Rendered,
    element: &ElementHandle,
) -> (f32, f32) {
    // The rounded centre keeps the popup on whole pixels so its edge rows can be read.
    let (x, y, width, height) = box_of(element);
    let pointer: (f32, f32) = ((x + width / 2.0).round(), (y + height / 2.0).round());
    hover_pointer_until_tip(rendered, pointer);
    return pointer;
}

/// What:
/// `hover_pointer_until_tip(rendered, pointer)` rests the pointer on a window point and waits for its tip.
/// Why:
/// a full-name tip near the widest tip width needs a pointer close to the window's left edge to stay inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hoverPointerUntilTip(rendered: Rendered, pointer: [number, number]): void {
///   rendered.movePointerTo(...pointer);
///   await rendered.wait(2000);
/// }
/// ```
fn hover_pointer_until_tip(
    rendered: &Rendered,
    pointer: (f32, f32),
) {
    rendered.move_pointer_to(pointer.0, pointer.1);
    rendered.wait(TOOLTIP_WAIT_MS);
}

/// What:
/// `active_tip(app, pointer)` gives the box of the one tip surface on screen,
/// as `(x, y, width, height)` in window logical pixels.
/// Why:
/// the player's own tip component paints the surface,
/// so its box is the area whose pixels are judged;
/// a tooltip popup reports element positions from its own top-left corner,
/// which Slint places at the pointer and 8 px below it,
/// so the pointer position names the popup's origin in the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function activeTip(app: AppWindow, pointer: [number, number]): [number, number, number, number] {
///   for (const type of ["Tip", "FullNameTip", "ToolTipImpl"]) {
///     const tip = findByElementTypeName(app, type).find((element) => element.size().width > 0);
///     if (tip) {
///       const [x, y, width, height] = boxOf(tip);
///       return [pointer[0] + x, pointer[1] + 8 + y, width, height];
///     }
///   }
///   throw new Error("no tip is showing");
/// }
/// ```
fn active_tip(
    app: &crate::AppWindow,
    pointer: (f32, f32),
) -> (f32, f32, f32, f32) {
    // Prefer the player's tip surface, then the old full-name surface, then Slint's wrapper.
    for type_name in ["Tip", "FullNameTip", "ToolTipImpl"] {
        for element in ElementHandle::find_by_element_type_name(app, type_name) {
            if element.size().width > 0.0 && element.size().height > 0.0 {
                let local: (f32, f32, f32, f32) = box_of(&element);
                return (
                    pointer.0 + local.0,
                    pointer.1 + TOOLTIP_OFFSET_PX + local.1,
                    local.2,
                    local.3,
                );
            }
        }
    }
    panic!("a tip should be showing");
}

/// What:
/// `pixels_inside(frame, area)` lists every pixel of a frame that lies inside a box,
/// row by row.
/// Why:
/// the fill,
/// the edge and the text are three colours in one box,
/// so the box is counted rather than sampled at one point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pixelsInside(frame: Frame, area: [number, number, number, number]): Pixel[] {
///   const pixels = [];
///   for (let y = Math.ceil(area[1]); y < Math.floor(area[1] + area[3]); y++) {
///     for (let x = Math.ceil(area[0]); x < Math.floor(area[0] + area[2]); x++) pixels.push(frame.at(x, y));
///   }
///   return pixels;
/// }
/// ```
fn pixels_inside(
    frame: &Frame,
    area: (f32, f32, f32, f32),
) -> Vec<[u8; 3]> {
    // Start with an empty growable list of pixels.
    let mut pixels: Vec<[u8; 3]> = Vec::new();
    // Whole-pixel bounds inside the layout box.
    let top: usize = area.1.ceil().max(0.0) as usize;
    let left: usize = area.0.ceil().max(0.0) as usize;
    let bottom: usize = (area.1 + area.3).floor().max(0.0) as usize;
    let right: usize = (area.0 + area.2).floor().max(0.0) as usize;
    for y in top..bottom.min(frame.height) {
        for x in left..right.min(frame.width) {
            pixels.push(frame.at(x, y));
        }
    }
    return pixels;
}

/// What:
/// `count_of(pixels, color)` counts how many of a surface's pixels are exactly a colour.
/// Why:
/// a text or fill colour the surface never paints counts zero,
/// which is what Slint's default colours give for the player's roles.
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
    // Keep equals and count them.
    return pixels
        .iter()
        .filter(|pixel| return **pixel == color)
        .count();
}

/// What:
/// `most_common(pixels)` gives the colour that covers the most of a surface and how many pixels it covers.
/// Why:
/// a tip's own fill is what its background paints,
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
    // One colour-and-count pair per distinct colour seen.
    let mut counts: Vec<([u8; 3], usize)> = Vec::new();
    for pixel in pixels {
        // Find the pair already holding this colour, if any.
        let seen: Option<&mut ([u8; 3], usize)> =
            counts.iter_mut().find(|entry| return entry.0 == *pixel);
        match seen {
            // Raise the count of a colour already seen.
            Some(entry) => entry.1 += 1,
            // Start a new pair for a colour seen for the first time.
            None => counts.push((*pixel, 1)),
        };
    }
    // Sort by count, highest first, and take the first pair.
    counts.sort_by_key(|entry| return std::cmp::Reverse(entry.1));
    return counts.first().copied().unwrap_or(([0, 0, 0], 0));
}

/// What:
/// `assert_tip_colours(rendered, pointer, scheme_name)` checks the showing tip's fill,
/// its text and its edge against the theme's inverse roles.
/// Why:
/// the fill and the text are two separate claims,
/// and a tip that kept Slint's border or its own corner must fail too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertTipColours(rendered: Rendered, pointer: [number, number], scheme: string): void {
///   const theme = rendered.app.global("Theme");
///   const fill = channelColor(theme.inverseSurface);
///   const content = channelColor(theme.inverseOnSurface);
///   const box = activeTip(rendered.app, pointer);
///   const frame = rendered.frame();
///   const pixels = pixelsInside(frame, box);
///   const [dominant, dominantCount] = mostCommon(pixels);
///   assert(dominant === fill, `${scheme}: tip fill is ${hex(dominant)}, expected ${hex(fill)}`);
///   assert(countOf(pixels, content) >= LEAST_TEXT_PIXELS, `${scheme}: tip text is not ${hex(content)}`);
///   assert(frame.at(centerX, top) === fill, `${scheme}: tip has an edge`);
///   assert(frame.at(left, top) !== fill, `${scheme}: tip corner is not rounded`);
/// }
/// ```
fn assert_tip_colours(
    rendered: &Rendered,
    pointer: (f32, f32),
    scheme_name: &str,
) {
    // Expected fill and content roles of the current scheme.
    let theme = rendered.app.global::<crate::Theme>();
    let fill: [u8; 3] = channel_color(theme.get_inverse_surface());
    let content: [u8; 3] = channel_color(theme.get_inverse_on_surface());
    // The tip's box and the drawn picture.
    let tip: (f32, f32, f32, f32) = active_tip(&rendered.app, pointer);
    let frame: Frame = rendered.frame();
    let pixels: Vec<[u8; 3]> = pixels_inside(&frame, tip);
    let (dominant, dominant_count) = most_common(&pixels);
    println!(
        "{scheme_name}: tip fill {}, content {}; paints {} over {dominant_count} of {} pixels",
        hex(fill),
        hex(content),
        hex(dominant),
        pixels.len()
    );
    assert_eq!(
        dominant, fill,
        "{scheme_name}: the tip's fill must be the inverse surface"
    );
    assert!(
        dominant_count > pixels.len() / 2,
        "{scheme_name}: the inverse surface covers only {dominant_count} of {} pixels",
        pixels.len()
    );
    let content_count: usize = count_of(&pixels, content);
    assert!(
        content_count >= LEAST_TEXT_PIXELS,
        "{scheme_name}: the inverse on-surface {} paints only {content_count} pixels of the tip",
        hex(content)
    );
    // Whole-pixel edges of the tip's box.
    let left: usize = tip.0.ceil().max(0.0) as usize;
    let top: usize = tip.1.ceil().max(0.0) as usize;
    let right: usize = (tip.0 + tip.2).floor().max(0.0) as usize;
    let bottom: usize = (tip.1 + tip.3).floor().max(0.0) as usize;
    let center_x: usize = (left + right) / 2;
    let center_y: usize = (top + bottom) / 2;
    // No edge means the first row and column inside the box are the fill itself.
    assert_eq!(
        frame.at(center_x, top),
        fill,
        "{scheme_name}: the tip draws no edge along its top"
    );
    assert_eq!(
        frame.at(left, center_y),
        fill,
        "{scheme_name}: the tip draws no edge along its left side"
    );
    // A 4 px rounded corner leaves the box's top-left pixel outside the fill.
    assert_ne!(
        frame.at(left, top),
        fill,
        "{scheme_name}: the tip's corner is square instead of rounded"
    );
}

/// What:
/// `assert_selection_colours(rendered, field, scheme_name)` checks a selected field's highlight and text colours.
/// Why:
/// a field that keeps Slint's selection colours paints neither the player's primary fill nor its on-primary text;
/// the text colour is counted inside the selection fill's own box,
/// because in the light scheme on-primary is white and the field's canvas is white too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertSelectionColours(rendered: Rendered, field: ElementHandle, scheme: string): void {
///   const theme = rendered.app.global("Theme");
///   const fill = channelColor(theme.primary);
///   const content = channelColor(theme.onPrimary);
///   const frame = rendered.frame();
///   const area = boxOf(field);
///   // Find the pixels equal to the selection fill and their bounding box.
///   let fillCount = 0, left = infinity, top = infinity, right = -1, bottom = -1;
///   for (let y = ceil(area.y); y < floor(area.y + area.height); y++)
///     for (let x = ceil(area.x); x < floor(area.x + area.width); x++)
///       if (frame.at(x, y) === fill) { fillCount++; left = min(left, x); top = min(top, y); right = max(right, x); bottom = max(bottom, y); }
///   assert(fillCount >= LEAST_SELECTION_FILL_PIXELS);
///   let contentCount = 0;
///   for (let y = top; y <= bottom; y++)
///     for (let x = left; x <= right; x++) if (frame.at(x, y) === content) contentCount++;
///   assert(contentCount >= LEAST_TEXT_PIXELS);
/// }
/// ```
fn assert_selection_colours(
    rendered: &Rendered,
    field: &ElementHandle,
    scheme_name: &str,
) {
    // Expected selection fill and content roles of the current scheme.
    let theme = rendered.app.global::<crate::Theme>();
    let fill: [u8; 3] = channel_color(theme.get_primary());
    let content: [u8; 3] = channel_color(theme.get_on_primary());
    let frame: Frame = rendered.frame();
    let area: (f32, f32, f32, f32) = box_of(field);
    let top: usize = area.1.ceil().max(0.0) as usize;
    let left: usize = area.0.ceil().max(0.0) as usize;
    let bottom: usize = (area.1 + area.3).floor().max(0.0) as usize;
    let right: usize = (area.0 + area.2).floor().max(0.0) as usize;
    // Bounding box of the selection fill pixels inside the field.
    let mut fill_count: usize = 0;
    let mut fill_left: usize = usize::MAX;
    let mut fill_top: usize = usize::MAX;
    let mut fill_right: usize = 0;
    let mut fill_bottom: usize = 0;
    for y in top..bottom.min(frame.height) {
        for x in left..right.min(frame.width) {
            if frame.at(x, y) == fill {
                fill_count += 1;
                fill_left = fill_left.min(x);
                fill_top = fill_top.min(y);
                fill_right = fill_right.max(x);
                fill_bottom = fill_bottom.max(y);
            }
        }
    }
    assert!(
        fill_count >= LEAST_SELECTION_FILL_PIXELS,
        "{scheme_name}: the selected text's fill must be primary {}, which paints only {fill_count} pixels",
        hex(fill)
    );
    // Count the selection's letter colour inside the fill's own box.
    let mut content_count: usize = 0;
    for y in fill_top..=fill_bottom {
        for x in fill_left..=fill_right {
            if frame.at(x, y) == content {
                content_count += 1;
            }
        }
    }
    println!(
        "{scheme_name}: selection fill {}, content {}; field paints the fill {fill_count} times and the content {content_count} times inside the selection",
        hex(fill),
        hex(content)
    );
    assert!(
        content_count >= LEAST_TEXT_PIXELS,
        "{scheme_name}: the selected text must be on-primary {}, which paints only {content_count} pixels inside the selection",
        hex(content)
    );
}

/// What:
/// `open_search(rendered)` opens Search with its chord and waits for its fade to end.
/// Why:
/// the query field exists only after a person opens the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openSearch(rendered: Rendered): void {
///   press(rendered.app, ShortcutAction.Search);
///   rendered.wait(300);
///   assert(rendered.app.getRoute() === 1);
/// }
/// ```
fn open_search(rendered: &Rendered) {
    press(&rendered.app, ShortcutAction::Search);
    rendered.wait(300);
    assert_eq!(
        rendered.app.get_route(),
        1,
        "the Search chord opened Search"
    );
}

/// What:
/// `open_template_editor(rendered)` opens Settings,
/// clicks the first template row,
/// and waits for the editor page.
/// Why:
/// the template field exists only after those two user actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTemplateEditor(rendered: Rendered): void {
///   press(rendered.app, ShortcutAction.Settings);
///   rendered.wait(300);
///   clickCenter(rendered.app, onlyElement(rendered.app, "SettingsPage::row-touch"));
///   rendered.wait(300);
///   assert(rendered.app.getRoute() === 3);
/// }
/// ```
fn open_template_editor(rendered: &Rendered) {
    press(&rendered.app, ShortcutAction::Settings);
    rendered.wait(300);
    assert_eq!(
        rendered.app.get_route(),
        2,
        "the Settings chord opened Settings"
    );
    let row: ElementHandle = only_element(&rendered.app, "SettingsPage::row-touch");
    click_center(&rendered.app, &row);
    rendered.wait(300);
    assert_eq!(
        rendered.app.get_route(),
        3,
        "a click on the first template row opened its editor"
    );
}

/// What:
/// `show_long_name_window()` builds a drawn window with one track whose title is far wider than the pane.
/// Why:
/// a full-name tip exists only while its name is cut with an ellipsis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showLongNameWindow(): Rendered {
///   const rendered = Rendered.create(WINDOW[0], WINDOW[1]);
///   const name = "Invented Folder/An invented track title that is far wider than two lines of the pane can hold on any layout whatever the listener does with the window or with the size of its letters on this screen.flac";
///   applyUpdate(rendered.app, { Library: [name] });
///   applyUpdate(rendered.app, { Queue: [name] });
///   applyUpdate(rendered.app, { NowPlaying: { index: 0, name, duration: 200 } });
///   rendered.wait(SETTLE_MS);
///   return rendered;
/// }
/// ```
fn show_long_name_window() -> Rendered {
    let rendered = Rendered::new(WINDOW.0, WINDOW.1);
    // This invented name needs more than the two lines a title may take in the folded pane, so it is drawn cut.
    let name = "Invented Folder/An invented track title that is far wider than two lines of the pane can hold on any layout whatever the listener does with the window or with the size of its letters on this screen.flac";
    let paths: Vec<PathBuf> = vec![PathBuf::from("/nonexistent-library").join(name)];
    crate::ui_screen::apply_update(&rendered.app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(&rendered.app, &Update::Queue(vec![name.to_owned()].into()));
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::NowPlaying {
            index: Some(0),
            name: name.to_owned(),
            duration: 200.0,
        },
    );
    rendered.wait(SETTLE_MS);
    return rendered;
}

/// A control's tooltip takes the theme's inverse surface and inverse on-surface in both schemes,
/// with 4 px rounded corners and no edge.
#[test]
fn a_control_tip_wears_the_inverse_roles_in_both_schemes() {
    let rendered = Rendered::new(WINDOW.0, WINDOW.1);
    press(&rendered.app, ShortcutAction::Settings);
    rendered.wait(300);
    let back: ElementHandle = only_element(&rendered.app, "SettingsPageHeader::back-touch");
    for (scheme, scheme_name) in [(1, "light"), (2, "dark")] {
        rendered
            .app
            .global::<crate::Theme>()
            .set_scheme_override(scheme);
        rendered.wait(SETTLE_MS);
        // Leave the control first so the tip opens fresh in this scheme.
        rendered.move_pointer_to(1.0, 1.0);
        rendered.wait(100);
        let pointer: (f32, f32) = hover_until_tip(&rendered, &back);
        assert_tip_colours(&rendered, pointer, scheme_name);
    }
}

/// A full-name tip of a shortened track title wears the same inverse roles,
/// 4 px rounded corners and no edge as every other tip,
/// in both schemes.
#[test]
fn a_full_name_tip_wears_the_inverse_roles_in_both_schemes() {
    let rendered = show_long_name_window();
    let title: ElementHandle = only_element(&rendered.app, "TrackListPane::title-text");
    for (scheme, scheme_name) in [(1, "light"), (2, "dark")] {
        rendered
            .app
            .global::<crate::Theme>()
            .set_scheme_override(scheme);
        rendered.wait(SETTLE_MS);
        rendered.move_pointer_to(1.0, 1.0);
        rendered.wait(100);
        // Near the title's left edge, so the widest full-name tip still fits inside the 443 px window and Slint does
        // not slide the popup left.
        let (x, y, _, height) = box_of(&title);
        let pointer: (f32, f32) = ((x + 2.0).round(), (y + height / 2.0).round());
        hover_pointer_until_tip(&rendered, pointer);
        assert_tip_colours(&rendered, pointer, scheme_name);
    }
}

/// Selected text in Search stands on the player's primary colour with on-primary letters in both schemes.
#[test]
fn selected_text_in_search_wears_primary_and_on_primary_in_both_schemes() {
    let rendered = Rendered::new(WINDOW.0, WINDOW.1);
    open_search(&rendered);
    let field: ElementHandle = only_element(&rendered.app, "SearchPage::field-area");
    click_center(&rendered.app, &field);
    for character in "camellia".chars() {
        tap(&rendered.app, &character.to_string());
    }
    chord(&rendered.app, &["Ctrl"], "a");
    rendered.wait(50);
    for (scheme, scheme_name) in [(1, "light"), (2, "dark")] {
        rendered
            .app
            .global::<crate::Theme>()
            .set_scheme_override(scheme);
        rendered.wait(SETTLE_MS);
        assert_selection_colours(&rendered, &field, scheme_name);
    }
}

/// Selected text in the template editor stands on the player's primary colour with on-primary letters in both schemes.
#[test]
fn selected_text_in_the_template_editor_wears_primary_and_on_primary_in_both_schemes() {
    let rendered = Rendered::new(WINDOW.0, WINDOW.1);
    open_template_editor(&rendered);
    let field: ElementHandle = only_element(&rendered.app, "TemplateEditor::field-input");
    click_center(&rendered.app, &field);
    chord(&rendered.app, &["Ctrl"], "a");
    rendered.wait(50);
    for (scheme, scheme_name) in [(1, "light"), (2, "dark")] {
        rendered
            .app
            .global::<crate::Theme>()
            .set_scheme_override(scheme);
        rendered.wait(SETTLE_MS);
        assert_selection_colours(&rendered, &field, scheme_name);
    }
}
