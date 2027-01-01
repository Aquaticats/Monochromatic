//! Window tests of where a feedback message floats,
//! and of what a message must leave alone.
//! D29 puts a message's bottom edge one owner separation above whatever owns the bottom edge of the pane it floats over,
//! and D83 forbids the message to resize the folder browser,
//!
//! What:
//! each test builds the composed window on the testing backend,
//! shows a message through `ui_overlays`,
//! and reads the boxes of the message,
//! the transport deck,
//! the track list and the folder browser.
//! Why:
//! D29 puts a message's bottom edge 16dp above whatever owns the bottom edge of the pane it floats over,
//! and that owner is the transport deck on the folded layout and the track pane itself on the unfolded one;
//! the deck takes its content height,
//! so only the built window says where the messages end.
//! D83 then forbids a message to resize the folder browser,
//! the track viewport or the deck,
//! which is a relation between those boxes before,
//! during and after a message.
//! Note:
//! element lookup by type name needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

/// What:
/// `ElementHandle` is the testing backend's handle on one element of the built window:
/// it answers the element's window position and size,
/// which is all these tests read.
/// Why:
/// the placement is a relation between two elements' boxes,
/// so a test needs a handle on each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementHandle } from "i-slint-backend-testing";
/// ```
use i_slint_backend_testing::ElementHandle;
/// What:
/// `ComponentHandle` is the trait that gives a window component its built window,
/// its properties and its global singletons,
/// and `Model` is the trait a list of messages answers its count to.
/// Why:
/// the tests read the window's feedback model and the theme's separation token through the component handle,
/// and `row_count` on the message list comes from `Model`,
/// both of which need the trait in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentHandle, Model } from "slint";
/// ```
use slint::{
    ComponentHandle,
    Model,
};

/// What:
/// `AppWindow` is the composed window under test:
/// both player layouts,
/// the pages,
/// the feedback overlay and the track menu.
/// Why:
/// the placement is written in that window's markup,
/// so the window is what a test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow } from "./app_window.slint";
/// ```
use crate::AppWindow;
/// What:
/// `advance` moves the testing backend's clock forward in frames,
/// running the timers and animations after each frame;
/// `fresh_window_at` builds a window of a size with the host callbacks wired to a recording host,
/// `load_library` loads the test library through the engine's own updates,
/// and `settle` runs Slint's pending handlers.
/// Why:
/// a message fades in over `Theme.motion-enter`,
/// so a test must move the clock before it reads the window,
/// and the library is what gives the track list rows and the deck its content height.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { advance, freshWindowAt, loadLibrary, settle } from "./ui_test_support";
/// ```
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    load_library,
    settle,
};

/// What:
/// `NOTICE_TEXT` is the text of the Copy filename message the gallery captures,
/// about 45 characters long,
/// so it fits one line of the narrowest window.
/// Why:
/// the same text as a real message keeps the card the width and height a person sees,
/// which is what the placement must hold for.
const NOTICE_TEXT: &str = "Copied 04 Quo Vadis.wav to the clipboard";

/// What:
/// `FOLDED_WINDOW` is the size of the README gallery's narrow capture,
/// 443 by 900 logical pixels,
/// below the 600 px unfold width.
/// Why:
/// that is the window the defect was measured on,
/// so the test holds the same case a person can look at.
const FOLDED_WINDOW: (f32, f32) = (443.0, 900.0);

/// What:
/// `UNFOLDED_WINDOW` is 1000 by 800 logical pixels,
/// above the 600 px unfold width,
/// so the window draws the two-pane layout.
/// Why:
/// the unfolded layout gives the messages another owner,
/// the track pane,
/// which the folded window cannot show.
const UNFOLDED_WINDOW: (f32, f32) = (1000.0, 800.0);

/// What:
/// `SETTLE_MS` is how long a message is given to finish its fade in before a box is read,
/// longer than the 120 ms of `Theme.motion-enter`.
/// Why:
/// the card starts transparent,
/// and a test that reads it mid-fade would measure a half-drawn message.
const SETTLE_MS: u64 = 300;

/// What:
/// `PLACEMENT_TOLERANCE_PX` is how far two edges may differ and still count as the same distance.
/// Why:
/// Slint lays text out in fractions of a pixel,
/// so the deck's content height and the card's height need not come out whole;
/// a whole pixel of slack is smaller than any difference a reader could see,
/// and the placement's own gap is 16 px.
const PLACEMENT_TOLERANCE_PX: f32 = 1.0;

/// What:
/// `BOX` is one element's window position and size:
/// `(x, y, width, height)` in logical pixels.
/// Why:
/// a tuple compares and prints without a record type,
/// and every relation these tests hold is arithmetic on those four numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Box = [number, number, number, number];
/// ```
type Box = (f32, f32, f32, f32);

/// What:
/// `element_of_type` finds the one visible element of a component type in the window.
/// Why:
/// the interior of `TransportDeck`,
/// `TrackListPane` and `FeedbackOverlay` has no id at the call site,
/// and the type name is what the debug info carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementOfType(app: AppWindow, typeName: string): ElementHandle {
///   const found = [...findByElementTypeName(app, typeName)];
///   if (found.length !== 1) throw new Error(`${found.length} elements are ${typeName}`);
///   return found[0];
/// }
/// ```
fn element_of_type(
    app: &AppWindow,
    type_name: &str,
) -> ElementHandle {
    // What:
    // `find_by_element_type_name` answers an iterator over the elements of that type,
    // and `collect` drains it into a growable `Vec` (its sibling `&[T]` is a borrowed view of one).
    // Why:
    // the count is checked before the box is read,
    // so a missing or duplicated element fails by name instead of measuring another element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: ElementHandle[] = [...findByElementTypeName(app, typeName)];
    // ```
    let mut found: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, type_name).collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one element is {type_name}, found {}",
        found.len()
    );
    // What:
    // `remove(0)` takes the first element out of the vector and hands it over,
    // so the value is owned here rather than borrowed.
    // Why:
    // the caller keeps the handle and reads its box.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found.shift();
    // ```
    return found.remove(0);
}

/// What:
/// `box_of` gives an element's position and size as a `Box`.
/// Why:
/// the window reports the element's absolute position,
/// which is the frame every relation here is measured in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxOf(element: ElementHandle): Box {
///   return [element.absolutePosition.x, element.absolutePosition.y, element.size.width, element.size.height];
/// }
/// ```
fn box_of(element: &ElementHandle) -> Box {
    // What:
    // `absolute_position()` is the element's top-left corner in window coordinates,
    // and `size()` its width and height;
    // both are values that can be copied freely.
    // Why:
    // the deck's top edge and the card's bottom edge are read in that one frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const position = element.absolutePosition;
    // const size = element.size;
    // ```
    let position = element.absolute_position();
    let size = element.size();
    // What:
    // the tuple of the four numbers is the function's tail expression, so it is the return value.
    // Why:
    // every assertion below compares or subtracts these numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [position.x, position.y, size.width, size.height];
    // ```
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `notice_card` is the box of the first message card on screen.
/// Why:
/// the card is the drawn pill,
/// whose bottom edge is the edge D29 measures;
/// the overlay element around it is transparent and takes no size of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeCard(app: AppWindow): Box {
///   const card = findByElementId(app, "FeedbackOverlay::card")[0];
///   if (card === undefined) throw new Error("no message is showing");
///   return boxOf(card);
/// }
/// ```
fn notice_card(app: &AppWindow) -> Box {
    // What:
    // `find_by_element_id` answers an iterator over the elements with the markup's qualified id,
    // and `next()` takes the first one, or `None` when the message is not drawn.
    // Why:
    // a test that read no card would be comparing nothing,
    // so the absent case is a failure with its own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const card = findByElementId(app, "FeedbackOverlay::card").next().value;
    // ```
    let card: ElementHandle = ElementHandle::find_by_element_id(app, "FeedbackOverlay::card")
        .next()
        .expect("a feedback message should be showing");
    return box_of(&card);
}

/// What:
/// `near` compares two lengths to `PLACEMENT_TOLERANCE_PX`.
/// Why:
/// a fractional layout step is not a difference a reader could see,
/// and an exact comparison would fail on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function near(left: number, right: number): boolean {
///   return Math.abs(left - right) < 1;
/// }
/// ```
fn near(
    left: f32,
    right: f32,
) -> bool {
    return (left - right).abs() < PLACEMENT_TOLERANCE_PX;
}

/// What:
/// `layout_boxes` lists the boxes of the elements D83 protects,
/// each with the type name that identifies it:
/// the track list,
/// the transport deck and,
/// on the unfolded layout,
/// the folder browser.
/// Why:
/// D83 says a message appearing,
/// expiring or being dismissed must not resize them,
/// so a test compares the same list of boxes at three moments,
/// and the name in each entry says which element moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layoutBoxes(app: AppWindow): [string, Box][] {
///   const boxes: [string, Box][] = [];
///   for (const typeName of ["TrackListPane", "TransportDeck", "FolderPickerPane"]) {
///     for (const element of findByElementTypeName(app, typeName)) boxes.push([typeName, boxOf(element)]);
///   }
///   return boxes;
/// }
/// ```
fn layout_boxes(app: &AppWindow) -> Vec<(&'static str, Box)> {
    // What:
    // `Vec::new()` makes an empty growable list to push one entry per element into.
    // Why:
    // the number of matching elements depends on the layout,
    // so the list is built rather than sized up front.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boxes: [string, Box][] = [];
    // ```
    let mut boxes: Vec<(&'static str, Box)> = Vec::new();
    // What:
    // the three type names are the markup's component names,
    // and each is paired with every matching element,
    // because a layout may draw one such element and the folded layout's picker is absent while it is closed.
    // Why:
    // naming the types once keeps the three moments of the test comparable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const typeName of ["TrackListPane", "TransportDeck", "FolderPickerPane"]) { ... }
    // ```
    for type_name in ["TrackListPane", "TransportDeck", "FolderPickerPane"] {
        for element in ElementHandle::find_by_element_type_name(app, type_name) {
            boxes.push((type_name, box_of(&element)));
        }
    }
    return boxes;
}

/// What:
/// `folded_window` builds the narrow window with the test library loaded,
/// its first folder on screen,
/// and a notice showing.
/// Why:
/// both the placement test and the settling test need that state,
/// and the library is what gives the track list rows and the deck its content height.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldedWindowWithNotice(): AppWindow {
///   const [app] = freshWindowAt(443, 900);
///   loadLibrary(app);
///   showNotice(app, NOTICE_TEXT);
///   advance(300);
///   return app;
/// }
/// ```
fn folded_window_with_notice() -> AppWindow {
    // What:
    // `fresh_window_at` answers the window and the recording host;
    // the `_host` binding is unused here because a message needs no host call.
    // Why:
    // the placement is read from the window alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [app] = freshWindowAt(FOLDED_WINDOW[0], FOLDED_WINDOW[1]);
    // ```
    let (app, _host) = fresh_window_at(FOLDED_WINDOW.0, FOLDED_WINDOW.1);
    load_library(&app);
    crate::ui_overlays::show_notice(&app, NOTICE_TEXT);
    advance(SETTLE_MS);
    return app;
}

/// What:
/// `unfolded_window_with_notice` builds the two-pane window with the same library and a notice showing.
/// Why:
/// the unfolded layout's messages float over the track pane,
/// whose bottom edge the track list owns,
/// which the folded window has no equivalent of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unfoldedWindowWithNotice(): AppWindow {
///   const [app] = freshWindowAt(1000, 800);
///   loadLibrary(app);
///   showNotice(app, NOTICE_TEXT);
///   advance(300);
///   return app;
/// }
/// ```
fn unfolded_window_with_notice() -> AppWindow {
    let (app, _host) = fresh_window_at(UNFOLDED_WINDOW.0, UNFOLDED_WINDOW.1);
    load_library(&app);
    crate::ui_overlays::show_notice(&app, NOTICE_TEXT);
    advance(SETTLE_MS);
    return app;
}

/// What:
/// `theme_separation` reads D29's owner separation from the theme token the markup places the messages with.
/// Why:
/// the test and the window must ask one value,
/// so a change of the token moves both and the test cannot pass on a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function themeSeparation(app: AppWindow): number {
///   return app.global("Theme").feedbackOwnerSeparation;
/// }
/// ```
fn theme_separation(app: &AppWindow) -> f32 {
    return app.global::<crate::Theme>().get_feedback_owner_separation();
}

/// D29:
/// on the folded layout the transport deck owns the window's bottom edge,
/// so a message's bottom edge sits the owner separation above the deck's top edge.
#[test]
fn a_notice_on_the_folded_layout_clears_the_deck() {
    let app = folded_window_with_notice();
    let separation = theme_separation(&app);
    let deck = box_of(&element_of_type(&app, "TransportDeck"));
    let card = notice_card(&app);
    let deck_top = deck.1;
    let card_bottom = card.1 + card.3;
    assert!(
        card_bottom <= deck_top,
        "the message ends at {card_bottom} px and the deck starts at {deck_top} px, so the message is {} px inside the deck and covers the mode control",
        card_bottom - deck_top
    );
    let gap = deck_top - card_bottom;
    assert!(
        near(gap, separation),
        "the message ends {gap} px above the deck, and D29 asks for {separation} px"
    );
}

/// D29:
/// on the unfolded layout the track list owns the track pane's bottom edge,
/// so a message's bottom edge sits the owner separation above that edge,
/// and stays over the track pane.
#[test]
fn a_notice_on_the_unfolded_layout_clears_the_track_pane_bottom() {
    let app = unfolded_window_with_notice();
    let separation = theme_separation(&app);
    let list = box_of(&element_of_type(&app, "TrackListPane"));
    let card = notice_card(&app);
    let list_bottom = list.1 + list.3;
    let card_bottom = card.1 + card.3;
    assert!(
        card_bottom <= list_bottom,
        "the message ends at {card_bottom} px and the track pane ends at {list_bottom} px"
    );
    let gap = list_bottom - card_bottom;
    assert!(
        near(gap, separation),
        "the message ends {gap} px above the track pane's bottom edge, and D29 asks for {separation} px"
    );
    assert!(
        card.0 >= list.0,
        "the message starts at {} px and the track pane at {} px, so it stays over the pane",
        card.0,
        list.0
    );
}

/// D83:
/// a message appearing,
/// expiring and being dismissed resizes neither the folder browser,
/// the track viewport nor the deck.
/// The message leaves by the state the expiry and the dismiss control both project:
/// an empty message list.
#[test]
fn a_message_moves_neither_the_list_nor_the_deck() {
    for window in [FOLDED_WINDOW, UNFOLDED_WINDOW] {
        let (app, _host) = fresh_window_at(window.0, window.1);
        load_library(&app);
        settle();
        let before = layout_boxes(&app);
        assert!(
            !before.is_empty(),
            "{} by {} draws a list and a deck",
            window.0,
            window.1
        );
        crate::ui_overlays::show_notice(&app, NOTICE_TEXT);
        advance(SETTLE_MS);
        let during = layout_boxes(&app);
        assert_eq!(
            during, before,
            "{} by {}: a message on screen moved a box",
            window.0, window.1
        );
        // What:
        // an empty `Model` taken from `Default` is the message list the window projects once the queue holds no visible
        // message, which is the state the expiry and the dismiss control both leave behind.
        // Why:
        // the expiry is timed on the wall clock (see `ui_overlays::first_message_expires_in_ms`), so a window test cannot
        // move it with the mock clock; the layout it leaves is the same, and this reads that layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // app.feedbackItems = [];
        // ```
        app.set_feedback_items(Default::default());
        advance(SETTLE_MS);
        assert_eq!(
            app.get_feedback_items().row_count(),
            0,
            "{} by {}: the message left",
            window.0,
            window.1
        );
        let after = layout_boxes(&app);
        assert_eq!(
            after, before,
            "{} by {}: a message that came and went moved a box",
            window.0, window.1
        );
    }
}

/// What:
/// a one-line message's text box is centred on the same line as the dismiss control beside it.
/// Why:
/// the text box is two lines tall and the controls are 48 px targets,
/// so a text box placed at the top of the card's row draws a one-line message above the middle of its controls,
/// which the README's notice screenshots showed about 6.5 px high.
#[test]
fn a_message_text_is_centred_beside_its_dismiss_control() {
    let app = unfolded_window_with_notice();
    let text: ElementHandle =
        ElementHandle::find_by_element_id(&app, "FeedbackOverlay::message-text")
            .next()
            .expect("the message should draw its text");
    let dismiss: ElementHandle =
        ElementHandle::find_by_element_id(&app, "FeedbackOverlay::dismiss-target")
            .next()
            .expect("the message should draw its dismiss control");
    let text_box = box_of(&text);
    let dismiss_box = box_of(&dismiss);
    let text_centre = text_box.1 + text_box.3 / 2.0;
    let dismiss_centre = dismiss_box.1 + dismiss_box.3 / 2.0;
    assert!(
        near(text_centre, dismiss_centre),
        "the message text is centred at {text_centre} px and its dismiss control at {dismiss_centre} px, {} px apart",
        dismiss_centre - text_centre
    );
}
