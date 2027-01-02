//! Window tests of the transport deck's decided geometry.
//! What:
//! each test holds one of the relations D135 and D136 decide,
//! and each builds `DeckGeometryWindow`,
//! one deck filling a window at a chosen width,
//! text scale and folder name,
//! on the testing backend,
//! and reads the boxes of the mode control,
//! its four segments,
//! the Shuffle segment's label and tail,
//! the two clock labels and the transport buttons.
//! Why:
//! D136 puts the mode control's outer edges on the clock labels' outer edges and gives the Shuffle segment the width the other three leave;
//! D135 lets the folder name use a stacked cell's whole label width;
//! D1 keeps the middle ellipsis for a name wider than that room;
//! D18 forbids a width that follows the folder name.
//! All four are relations between those boxes,
//! so a window test can hold them.
//!
//! What:
//! the mode control draws the four segments in one of three arrangements,
//! and the window width that reaches each one follows the width its labels need.
//! Why:
//! that width is the platform's font's,
//! not a number a test can name:
//! a narrower font reaches the 2×2 block and the shared line in narrower windows,
//! and can reach the one-per-row arrangement at no window width at all.
//! So the tests search the running deck for a width,
//! and for the sizes where no width reaches the smallest arrangement,
//! a text scale too,
//! and say in every failure message what they searched.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.
//! Note:
//! `MUSIC_PLAYER_DECK_TESTS_TEXT_SCALE` runs the whole suite at another text size,
//! for example 0.85 for a narrower font and 1.15 for a wider one.
//! It stands for the platform's own 100 percent,
//! so it multiplies every text scale a test asks for except the 200 percent capture,
//! which keeps its own multiplier.

// What:
// `RefCell` is Rust's "interior mutability" cell:
// a value a reader reaches through a shared reference and may still borrow mutably at run time,
// refusing a second borrow while one is open instead of failing at compile time.
// Its sibling `Cell` allows only copy-in and copy-out and cannot hand out a `Vec`.
// Why:
// the measured widths live in a `thread_local!` static, whose accessor lends them read-only,
// and the tests both read and extend that cache.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent: TS gives you a mutable module-level array for free.
// ```
use std::cell::RefCell;

/// Imports the element handle the tests read a box through.
use i_slint_backend_testing::ElementHandle;
/// Imports the trait that builds,
/// shows and lays out the window under test.
use slint::ComponentHandle;

/// Imports the window under test,
/// one deck filling a window.
use crate::DeckGeometryWindow;

/// What:
/// `EDGE_TOLERANCE_PX` is how far two edges may differ and still count as one line.
/// Why:
/// the markup rounds some edges to whole pixels,
/// and a rounding step of less than a pixel is not a difference a reader could see,
/// so an exact comparison would fail on it.
const EDGE_TOLERANCE_PX: f32 = 1.0;

/// What:
/// `SHARED_HAIRLINE_PX` is the one-pixel outline a stacked or one-row segment shares with its neighbour.
/// Why:
/// the four segment boxes each carry the full hairline,
/// so a sum of their widths counts three of them twice.
const SHARED_HAIRLINE_PX: f32 = 1.0;

/// What:
/// `MIN_WINDOW_PX` is the narrowest window the app allows:
/// the `min-width` of `AppWindow` in `ui/app_window.slint`.
/// Why:
/// the searches start there,
/// because a narrower window is one the app never draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_WINDOW_PX = 360;
/// ```
const MIN_WINDOW_PX: f32 = 360.0;

/// What:
/// `MAX_SEARCHED_WINDOW_PX` is the widest window a search tries.
/// Why:
/// the widest arrangement the tests need is the shared line,
/// and its window is the transport group's 160 px,
/// its 24 px gap and the one-row mode control,
/// plus the two insets;
/// that control measured 459 px wide at 100 percent text (a 705 px window here)
/// and 736 px wide at 200 percent (a 982 px window),
/// so 2560 px leaves room for a platform font half again as wide again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SEARCHED_WINDOW_PX = 2560;
/// ```
const MAX_SEARCHED_WINDOW_PX: f32 = 2560.0;

/// What:
/// `TEXT_SCALE_SEARCH_STEP` is the factor a search multiplies the text scale by
/// when no searched window width shows the arrangement it wants.
/// Why:
/// labels grow with the text scale,
/// so a step of 1.1 crosses a width threshold within a dozen tries,
/// while a coarser step could jump over the narrow band a smaller arrangement lives in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEXT_SCALE_SEARCH_STEP = 1.1;
/// ```
const TEXT_SCALE_SEARCH_STEP: f32 = 1.1;

/// What:
/// `MAX_SEARCHED_TEXT_SCALE` is the largest text scale a search tries.
/// Why:
/// it is twice the suite's own 200 percent capture,
/// the size D135's four-row capture was drawn at,
/// and a font that needs more than that fails by name,
/// saying which arrangements and which sizes were searched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SEARCHED_TEXT_SCALE = 4;
/// ```
const MAX_SEARCHED_TEXT_SCALE: f32 = 4.0;

/// What:
/// `DECK_TESTS_TEXT_SCALE` names the variable that runs this suite at another text size than the deck's 100 percent.
/// Why:
/// a platform's font is narrower or wider than the one these widths were measured with,
/// so the arrangements move;
/// setting this variable to 0.85 and to 1.15 runs every search at those sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECK_TESTS_TEXT_SCALE = 'MUSIC_PLAYER_DECK_TESTS_TEXT_SCALE';
/// ```
const DECK_TESTS_TEXT_SCALE: &str = "MUSIC_PLAYER_DECK_TESTS_TEXT_SCALE";

/// What:
/// `LARGE_TEXT_SCALE` is the text multiplier of the deck's 200 percent capture.
/// Why:
/// D135's folder name must also use the whole cell when the labels are large,
/// where the deck takes one segment per row.
const LARGE_TEXT_SCALE: f32 = 2.0;

/// What:
/// `REFERENCE_FOLDER` is D1's reference folder name.
/// Why:
/// "Camellia" is the name whose width caps the one-row Shuffle label,
/// so tests compare other names against it.
const REFERENCE_FOLDER: &str = "Camellia";

/// What:
/// `WIDER_FOLDER` is a common folder name wider than the reference name.
/// Why:
/// the form that chose D135 showed exactly this name cut to "Ast… ale" under the cap.
const WIDER_FOLDER: &str = "Aster Vale";

/// What:
/// `LONG_FOLDER` is D1's probe name for a folder wider than any label room.
/// Why:
/// it must keep the middle ellipsis,
/// so it is the case that shows the cut still happens.
const LONG_FOLDER: &str = "ExtraordinarilyLongDirectory";

/// What:
/// `ISSUE_FOLDER` is the folder name from issue 6942's picture.
/// Why:
/// its cut used to show a long head with a fixed three-letter tail,
/// so it is the guard that the drawn start and end are balanced.
const ISSUE_FOLDER: &str = "Drunken Goddess Reflux OST";

/// What:
/// `CJK_FOLDER` is a Japanese folder name,
/// whose glyphs the bundled Latin face cannot draw.
/// Why:
/// its width comes from the fallback face,
/// so the cell's room and the name's width must still meet.
const CJK_FOLDER: &str = "青い港";

/// What:
/// `ONE_CHARACTER_FOLDER` is the shortest possible name.
/// Why:
/// it must neither be cut nor narrow the segment,
/// which is where a width following the name would show.
const ONE_CHARACTER_FOLDER: &str = "港";

/// What:
/// `CONTENT_PADDING_FLOOR_PX` is the least horizontal padding on each side of a segment's content that D1 allows.
/// Why:
/// D1 keeps every segment at 12 dp of padding and adds rows instead of crossing it,
/// so the drawn content boxes must stay this far from both segment edges.
const CONTENT_PADDING_FLOOR_PX: f32 = 12.0;

/// What:
/// `PIXEL_ROUNDING_PX` is the half-pixel a centered content group may shift by when Slint rounds its start edge.
/// Why:
/// D1 allows the 12 dp floor at every drawn pixel,
/// and rounding a centered group to a whole pixel can move one side from 12 to 11.5 without crossing the floor.
const PIXEL_ROUNDING_PX: f32 = 0.5;

/// What:
/// `REPORTING_PHONE_WINDOW_PX` is the reporting phone's width in logical pixels.
/// Why:
/// D1's 2×2 capture at 100 percent text and its four-row capture at 200 percent text are drawn at a phone this wide,
/// so the tests pin the rows there.
const REPORTING_PHONE_WINDOW_PX: f32 = 411.0;

/// What:
/// `NARROW_PHONE_WINDOW_PX` is the narrower phone width the measured captures compare.
/// Why:
/// at this width the old drawing cut into two rows and the shared drawing's complete-label rule takes four,
/// so the tests hold the rows independent of the folder name there.
const NARROW_PHONE_WINDOW_PX: f32 = 320.0;

/// What:
/// `base_text_scale` is the text scale the searches start from:
/// the deck's own 100 percent,
/// or the size `MUSIC_PLAYER_DECK_TESTS_TEXT_SCALE` names.
/// Why:
/// one environment variable runs the whole suite at a narrower or a wider font size,
/// which is how a person shows the searches do not depend on this machine's font.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function baseTextScale(): number {
///   const named = process.env.MUSIC_PLAYER_DECK_TESTS_TEXT_SCALE;
///   if (named === undefined) return 1;
///   const scale = Number(named);
///   if (!Number.isFinite(scale) || scale <= 0) throw new Error(`${named} is not a positive number`);
///   return scale;
/// }
/// ```
fn base_text_scale() -> f32 {
    // What:
    // `std::env::var(name)` returns `Ok(String)` holding the variable's text,
    // or `Err(VarError)` when the variable is unset or is not text.
    // `String` is an owned growable buffer of UTF-8 bytes; its sibling `&str` is a borrowed view of one.
    // Why:
    // an unset variable means the deck's own 100 percent,
    // which is the size the tests were written against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named: string | undefined = process.env[name];
    // if (named === undefined) return 1;
    // ```
    let named: Result<String, std::env::VarError> = std::env::var(DECK_TESTS_TEXT_SCALE);
    // What:
    // the `match` reads the success variant `Ok(value)` and the failure variant `Err(_)`;
    // the `_` stands for a value the branch ignores.
    // Why:
    // an unset variable is the ordinary case here, not an error to report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = named; // already checked above
    // ```
    let text: String = match named {
        Ok(value) => value,
        Err(_) => return 1.0,
    };
    // What:
    // `text.parse::<f32>()` reads the text as a decimal number and returns
    // `Ok(f32)`, or `Err(ParseFloatError)` for text that is not a number.
    // Why:
    // a mistyped variable must fail by name,
    // never silently run the suite at 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scale = Number(text);
    // if (Number.isNaN(scale)) throw ...
    // ```
    let parsed: Result<f32, std::num::ParseFloatError> = text.parse();
    let scale: f32 = match parsed {
        Ok(value) => value,
        Err(_) => panic!(
            "{DECK_TESTS_TEXT_SCALE} must be a number of times the deck's text size, not {text:?}"
        ),
    };
    // What:
    // the assertion refuses a zero, negative or infinite size,
    // which would lay every label out at no width or at no bound.
    // Why:
    // a scale of zero would make every arrangement search meaningless.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(scale > 0) || !Number.isFinite(scale)) throw new Error(...);
    // ```
    assert!(
        scale > 0.0 && scale.is_finite(),
        "{DECK_TESTS_TEXT_SCALE} must be a positive number, not {scale}"
    );
    return scale;
}

/// What:
/// `Placement` is one measured arrangement:
/// the window width and text scale at which the mode control draws it.
/// Why:
/// the width that reaches an arrangement is the platform's font's,
/// so a test carries the measured pair instead of a width measured elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Placement = { windowPx: number; textScale: number };
/// ```
#[derive(Clone, Copy, Debug)]
struct Placement {
    /// Window width in logical pixels.
    window_px: f32,
    /// Text scale,
    /// as a multiple of the deck's own font sizes.
    text_scale: f32,
}

/// What:
/// `describe` writes a placement the way the failure messages name it.
/// Why:
/// a message that says "at 480 px" would be wrong on another font,
/// so every message names the width and the text scale the test measured.
fn describe(placement: Placement) -> String {
    return format!(
        "{} px at {} times the text",
        placement.window_px, placement.text_scale
    );
}

/// What:
/// `init_platform` installs the testing backend once per test thread.
/// Why:
/// `init_no_event_loop` installs a thread-local platform,
/// and each test runs on its own thread.
fn init_platform() {
    thread_local! {
        static INSTALLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !INSTALLED.get() {
        i_slint_backend_testing::init_no_event_loop();
        INSTALLED.set(true);
    }
}

/// What:
/// `deck_at` builds the deck window at a measured placement with the folder name `folder` and the selected `mode`.
/// Why:
/// every test differs only in those three inputs,
/// so the placement it measured reaches the window in one place.
fn deck_at(
    placement: Placement,
    folder: &str,
    mode: i32,
) -> DeckGeometryWindow {
    let deck = deck_at_size(placement.window_px, placement.text_scale, folder, mode);
    // Setting the requested mode can start a transition from the window's default selection.
    // Geometry comparisons need the resting position. The motion case then changes this same deck.
    i_slint_backend_testing::mock_elapsed_time(crate::ui_render_support::PASS_STEP);
    crate::ui_test_support::settle();
    return deck;
}

/// What:
/// `deck_at_size` builds the deck window at `width` and `text_scale` with the folder name `folder`,
/// the selected `mode` and the text scale `text_scale`.
/// Why:
/// the searches probe single widths and text scales,
/// while every test asks for a whole placement.
fn deck_at_size(
    width: f32,
    text_scale: f32,
    folder: &str,
    mode: i32,
) -> DeckGeometryWindow {
    init_platform();
    let deck =
        DeckGeometryWindow::new().expect("the deck window should build on the testing backend");
    crate::ui_deck_labels::wire_deck_labels(deck.global::<crate::DeckLabels>());
    deck.window()
        .set_size(slint::LogicalSize::new(width, 900.0));
    deck.global::<crate::Theme>().set_scheme_override(1);
    deck.set_shuffle_folder_label(folder.into());
    deck.set_mode(mode);
    crate::ui_text_scale::set_text_scale_on(&deck, text_scale);
    deck.show()
        .expect("the deck window should show on the testing backend");
    slint::platform::update_timers_and_animations();
    return deck;
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `one` finds the single element with a qualified id over the whole window tree.
/// Why:
/// a missing or duplicated element would put an assertion on the wrong box,
/// so the count is checked here.
fn one(
    deck: &DeckGeometryWindow,
    id: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(deck, id).collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one element is {id}, found {}",
        found.len()
    );
    return found.remove(0);
}

/// What:
/// `all` lists every element with a qualified id in tree order.
/// Why:
/// the four segments share one type,
/// so their boxes are read together in mode order.
fn all(
    deck: &DeckGeometryWindow,
    id: &str,
) -> Vec<ElementHandle> {
    return ElementHandle::find_by_element_id(deck, id).collect();
}

/// What:
/// `box_one` is `one` reduced to the box a test compares.
fn box_one(
    deck: &DeckGeometryWindow,
    id: &str,
) -> (f32, f32, f32, f32) {
    return box_of(&one(deck, id));
}

/// What:
/// `first_transport_button` is the box of the Previous button,
/// the leftmost play button of the deck.
/// Why:
/// the three play buttons share one component's id,
/// so the tests find the first one by its place on the row.
fn first_transport_button(deck: &DeckGeometryWindow) -> (f32, f32, f32, f32) {
    let mut buttons = all(deck, "TransportButton::button-touch");
    assert!(!buttons.is_empty(), "the deck draws its three play buttons");
    buttons.sort_by(|left, right| return box_of(left).0.total_cmp(&box_of(right).0));
    return box_of(&buttons[0]);
}

/// What:
/// `segments` lists the four mode segments' boxes in mode order:
/// Repeat,
/// In order,
/// Shuffle folder,
/// Shuffle all.
/// Why:
/// D136 gives the first,
/// second and fourth their natural widths and the third the width they leave.
fn segments(deck: &DeckGeometryWindow) -> Vec<(f32, f32, f32, f32)> {
    let mut boxes: Vec<(f32, f32, f32, f32)> = Vec::new();
    for index in 0..4 {
        // The segment ids are the markup's own names:
        // `seg-0` to `seg-3`.
        let id = format!("TransportDeck::seg-{index}");
        boxes.push(box_one(deck, id.as_str()));
    }
    return boxes;
}

/// What:
/// `rows_of` is how many rows the mode control draws,
/// counted from its height against one segment's height.
/// Why:
/// the arrangement is what D135 and D136 differ on,
/// and the height is where the markup shows it:
/// each further row adds one segment height less the hairline it shares.
fn rows_of(deck: &DeckGeometryWindow) -> i32 {
    let control = box_one(deck, "TransportDeck::mode-control");
    let segment = segments(deck)[0];
    let counted = ((control.3 + SHARED_HAIRLINE_PX) / segment.3).round();
    return counted as i32;
}

/// What:
/// `on_shared_line` is true when the mode control overlaps the transport buttons vertically,
/// so the two are drawn on one line rather than one under the other.
/// Why:
/// D136's edge alignment cannot hold beside the transport group,
/// so the tests say which arrangement they measure;
/// comparing the two boxes' overlap holds whatever height the labels give a segment,
/// while comparing their top edges alone would read a shared line as two rows at a larger text scale,
/// where a segment grows taller than the 48 px transport target.
fn on_shared_line(deck: &DeckGeometryWindow) -> bool {
    let prev = first_transport_button(deck);
    let control = box_one(deck, "TransportDeck::mode-control");
    return prev.1 < control.1 + control.3 && control.1 < prev.1 + prev.3;
}

/// A song needs only the minute places in its duration,
/// even as the playhead passes a power of ten.
/// Check the painted digits inside the seek row because the reserved boxes already lined up in issue 6942.
#[test]
fn short_clock_digits_reach_the_mode_control_edges_without_moving_the_slider() {
    use crate::ui_render_support::{
        draw_frame,
        install_software_platform,
    };

    let window = install_software_platform();
    let deck = DeckGeometryWindow::new().expect("the deck builds on the software renderer");
    crate::ui_deck_labels::wire_deck_labels(deck.global::<crate::DeckLabels>());
    // The reported 3840 by 1932 client at scale three gives the left deck 640 by 644 logical pixels.
    let width = 640;
    let height = 644;
    deck.window()
        .set_size(slint::PhysicalSize::new(width, height));
    deck.global::<crate::Theme>().set_scheme_override(1);
    deck.set_shuffle_folder_label(REFERENCE_FOLDER.into());
    deck.set_elapsed(100.0);
    deck.set_duration(215.0);
    deck.show().expect("the deck opens");
    let frame = draw_frame(&window, width as usize, height as usize);
    assert!(!on_shared_line(&deck));
    let control = box_one(&deck, "TransportDeck::mode-control");
    let seek = box_one(&deck, "SeekRow::seek-touch");
    let rows = seek.1 as usize..(seek.1 + seek.3) as usize;
    let background = frame.at(0, rows.start);
    let painted = |x: &usize| return rows.clone().any(|y| return frame.at(*x, y) != background);
    let left = (0..seek.0 as usize).find(painted).expect("elapsed digits");
    let right = ((seek.0 + seek.2).ceil() as usize..frame.width)
        .rfind(painted)
        .expect("duration digits")
        + 1;
    // Allow the side bearing of a digit, never the empty places reserved for extra minutes.
    let half_digit = box_one(&deck, "SeekRow::m-time").2 / "3:35".len() as f32 / 2.0;
    assert!(
        (left as f32 - control.0).abs() <= half_digit
            && (right as f32 - control.0 - control.2).abs() <= half_digit,
        "clock ink {left}..{right}, mode control {control:?}, allowed bearing {half_digit}"
    );
    let slider = || {
        let _frame = draw_frame(&window, width as usize, height as usize);
        return box_one(&deck, "SeekRow::seek-touch");
    };
    let mut previous = seek;
    // Changing digits must not move the slider. Adding a minute place to the duration must.
    for (duration, label) in [(599.0, "9:59"), (600.0, "10:00"), (6000.0, "100:00")] {
        deck.set_duration(duration);
        let current = slider();
        if label.len() == "3:35".len() {
            assert_eq!(current, previous);
        } else {
            assert!(
                current.0 > previous.0 && current.2 < previous.2,
                "{label}: {current:?} vs {previous:?}"
            );
        }
        previous = current;
        for elapsed in [0.0, duration - 1.0, duration] {
            deck.set_elapsed(elapsed);
            assert_eq!(current, slider(), "{elapsed} of {label}");
        }
        // Private-use digits belong to paint only, and the seek bar is the one element that speaks the time.
        for id in ["SeekRow::elapsed-text", "SeekRow::total-text"] {
            let clock = one(&deck, id);
            assert_eq!(
                clock.accessible_role(),
                Some(i_slint_backend_testing::AccessibleRole::None),
                "{id} adds no accessible text"
            );
            assert_eq!(clock.accessible_label(), None, "{id} is not spoken");
        }
    }
}

/// Check both ends of a full heading and the centering of a short one at every own-row arrangement.
#[test]
fn the_long_heading_and_its_hit_targets_obey_the_mode_control_edges() {
    for placement in [one_row(), two_by_two(), one_per_row()] {
        let deck = deck_at(placement, REFERENCE_FOLDER, 1);
        // The column widths and whole-word cuts must be those of the app.
        // The host default can leave an entire word outside the tracking range.
        crate::ui_test_support::settle();
        let control = box_one(&deck, "TransportDeck::mode-control");
        let short = box_one(&deck, "DeckHeading::title-text");
        assert!(near(short.0 + short.2 / 2.0, control.0 + control.2 / 2.0));
        deck.set_playing_folder(REFERENCE_FOLDER.into());
        deck.set_playing_title(LONG_FOLDER.repeat(REFERENCE_FOLDER.len()).into());
        crate::ui_test_support::settle();
        for name in ["DeckHeading::folder-text", "DeckHeading::folder-touch"] {
            let folder = box_one(&deck, name);
            assert!(
                near(folder.0, control.0),
                "{name}: {folder:?} vs {control:?}"
            );
        }
        for name in ["DeckHeading::title-text", "DeckHeading::title-touch"] {
            let title = box_one(&deck, name);
            assert!(
                near(title.0 + title.2, control.0 + control.2),
                "{name}: {title:?} vs {control:?}"
            );
        }
    }
}

/// What:
/// `near` compares two logical lengths to the one-pixel tolerance.
fn near(
    left: f32,
    right: f32,
) -> bool {
    return (left - right).abs() < EDGE_TOLERANCE_PX;
}

/// What:
/// `Arrangement` names one shape the mode control's four segments can take.
/// Why:
/// each search looks for one of these,
/// and each failure message names the one it could not find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arrangement = 'one-per-row' | 'two-by-two' | 'one-row' | 'shared-line';
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Arrangement {
    /// Four rows:
    /// one segment per row.
    OnePerRow,
    /// Two rows:
    /// the 2×2 block.
    TwoByTwo,
    /// One row,
    /// on a row of its own under the transport buttons.
    OneRow,
    /// One row,
    /// sharing its line with the transport group.
    SharedLine,
}

/// Methods of `Arrangement`.
impl Arrangement {
    /// What:
    /// `holds_for` is true when `deck` draws this arrangement.
    /// Why:
    /// a search and the test that uses its answer check the same relation,
    /// so the two cannot drift apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function holdsFor(self: Arrangement, deck: Deck) {
    ///   switch (self) {
    ///     case 'one-per-row': return rowsOf(deck) === 4;
    ///     case 'two-by-two': return rowsOf(deck) === 2;
    ///     case 'one-row': return rowsOf(deck) === 1 && !onSharedLine(deck);
    ///     case 'shared-line': return rowsOf(deck) === 1 && onSharedLine(deck);
    ///   }
    /// }
    /// ```
    fn holds_for(
        self,
        deck: &DeckGeometryWindow,
    ) -> bool {
        return match self {
            Arrangement::OnePerRow => rows_of(deck) == 4,
            Arrangement::TwoByTwo => rows_of(deck) == 2,
            Arrangement::OneRow => rows_of(deck) == 1 && !on_shared_line(deck),
            Arrangement::SharedLine => rows_of(deck) == 1 && on_shared_line(deck),
        };
    }

    /// What:
    /// `name` is how the searches and their failure messages call this arrangement,
    /// in the plural of what the deck draws.
    /// Why:
    /// a failed search must say what it looked for in words a reader needs no key for.
    fn name(self) -> &'static str {
        return match self {
            Arrangement::OnePerRow => "one segment per row",
            Arrangement::TwoByTwo => "the 2×2 block",
            Arrangement::OneRow => "one row on a row of its own",
            Arrangement::SharedLine => "the shared line",
        };
    }
}

/// What:
/// `WidthQuery` names the three window widths the searches measure at one text scale.
/// Why:
/// the arrangements differ only in where those three widths fall,
/// so each width is measured once per text scale and shared by every arrangement that needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WidthQuery = 'at-most-two-rows' | 'one-row' | 'shared-line';
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WidthQuery {
    /// The smallest window whose mode control takes at most two rows.
    AtMostTwoRows,
    /// The smallest window whose mode control takes one row.
    OneRow,
    /// The smallest window whose transport group and mode control share one line.
    SharedLine,
}

thread_local! {
    // What:
    // `MEASURED_WIDTHS` remembers, per text scale, the window width each query found.
    // Why:
    // one test asks for several arrangements at the same text scale,
    // and a width search builds about a dozen windows,
    // so a repeat costs a lookup instead of another search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measuredWidths: [WidthQuery, number, number | undefined][] = [];
    // ```
    static MEASURED_WIDTHS: RefCell<Vec<(WidthQuery, f32, Option<f32>)>> = const { RefCell::new(Vec::new()) };
}

/// What:
/// `measured_width` answers one `WidthQuery` at `text_scale`,
/// from the cache when this test asked it before.
/// Why:
/// the binary search below costs about a dozen window builds,
/// and one test asks for the same width through more than one arrangement.
fn measured_width(
    query: WidthQuery,
    text_scale: f32,
) -> Option<f32> {
    // What:
    // `MEASURED_WIDTHS.with(closure)` runs the closure with this thread's cache;
    // the closure gives `Some(answer)` when the pair was measured before and `None` when it was not,
    // so the outer `Option` says "measured" and the inner one says "a width was found".
    // Why:
    // the two states must not be confused:
    // a remembered "no width in range" is an answer, and searching again cannot improve it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remembered: [boolean, number | undefined] = (() => {
    //   const entry = measuredWidths.find(([q, s]) => q === query && s === textScale);
    //   return entry === undefined ? [false, undefined] : [true, entry[2]];
    // })();
    // if (remembered[0]) return remembered[1];
    // ```
    let remembered: Option<Option<f32>> = MEASURED_WIDTHS.with(|cache| {
        for (queried, scale, answer) in cache.borrow().iter() {
            if *queried == query && scale.to_bits() == text_scale.to_bits() {
                return Some(*answer);
            }
        }
        return None;
    });
    if let Some(answer) = remembered {
        return answer;
    }
    // What:
    // each arm searches for the first window width where its relation holds,
    // with a closure that builds one deck at the width it is given.
    // Why:
    // the deck is the only thing that knows the width its labels need,
    // so a search may not compute the width from font metrics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let measured: number | undefined;
    // if (query === 'at-most-two-rows') measured = firstWidthWhere(w => rowsOf(deckAtSize(w, textScale)) <= 2);
    // if (query === 'one-row') measured = firstWidthWhere(w => rowsOf(deckAtSize(w, textScale)) === 1);
    // if (query === 'shared-line') measured = firstWidthWhere(w => onSharedLine(deckAtSize(w, textScale)));
    // ```
    let measured: Option<f32> = match query {
        WidthQuery::AtMostTwoRows => first_width_where(|width| {
            return rows_of(&deck_at_size(width, text_scale, REFERENCE_FOLDER, 1)) <= 2;
        }),
        WidthQuery::OneRow => first_width_where(|width| {
            return rows_of(&deck_at_size(width, text_scale, REFERENCE_FOLDER, 1)) == 1;
        }),
        WidthQuery::SharedLine => first_width_where(|width| {
            return on_shared_line(&deck_at_size(width, text_scale, REFERENCE_FOLDER, 1));
        }),
    };
    MEASURED_WIDTHS.with(|cache| cache.borrow_mut().push((query, text_scale, measured)));
    return measured;
}

/// What:
/// `first_width_where` is the smallest whole-pixel window width between `MIN_WINDOW_PX` and `MAX_SEARCHED_WINDOW_PX`
/// whose deck satisfies `holds`,
/// or `None` when no width in that range does.
/// Why:
/// each of the three relations holds from one width upwards and never again below it,
/// so a binary search finds that width in about a dozen window builds instead of building one window per pixel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstWidthWhere(holds: (width: number) => boolean): number | undefined {
///   if (holds(MIN_WINDOW_PX)) return MIN_WINDOW_PX;
///   if (!holds(MAX_SEARCHED_WINDOW_PX)) return undefined;
///   let narrow = MIN_WINDOW_PX;
///   let wide = MAX_SEARCHED_WINDOW_PX;
///   while (narrow < wide) {
///     const middle = Math.floor((narrow + wide) / 2);
///     if (holds(middle)) wide = middle; else narrow = middle + 1;
///   }
///   return narrow;
/// }
/// ```
fn first_width_where(holds: impl Fn(f32) -> bool) -> Option<f32> {
    if holds(MIN_WINDOW_PX) {
        return Some(MIN_WINDOW_PX);
    }
    if !holds(MAX_SEARCHED_WINDOW_PX) {
        return None;
    }
    let mut narrow = MIN_WINDOW_PX;
    let mut wide = MAX_SEARCHED_WINDOW_PX;
    while narrow < wide {
        let middle = ((narrow + wide) / 2.0).floor();
        if holds(middle) {
            wide = middle;
        } else {
            narrow = middle + 1.0;
        }
    }
    return Some(narrow);
}

/// What:
/// `find` searches the running deck for the arrangement `wanted`,
/// beginning at `from_text_scale`.
/// Why:
/// a width that reaches an arrangement depends on the platform's font,
/// and a narrow font can put the smallest arrangement out of reach at the suite's own text size,
/// so the search widens the text scale until a width shows it,
/// and fails by name when none does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function find(wanted: Arrangement, fromTextScale: number): Placement {
///   for (let textScale = fromTextScale; textScale <= MAX_SEARCHED_TEXT_SCALE; textScale *= TEXT_SCALE_SEARCH_STEP) {
///     const width = candidateWidth(wanted, textScale); // one measured query
///     if (width !== undefined && wanted.holdsFor(deckAtSize(width, textScale))) {
///       return { windowPx: width, textScale };
///     }
///   }
///   throw new Error(`no window width ... shows ${wanted.name()}`);
/// }
/// ```
fn find(
    wanted: Arrangement,
    from_text_scale: f32,
) -> Placement {
    let mut text_scale = from_text_scale;
    loop {
        let candidate: Option<f32> = match wanted {
            // What:
            // four rows begin at the app's smallest window,
            // because the narrowest window is where a label has the least room.
            // Why:
            // the check below builds that one window and says whether the text scale reaches the arrangement there,
            // and a larger text scale is the only thing that can bring it back.
            Arrangement::OnePerRow => Some(MIN_WINDOW_PX),
            Arrangement::TwoByTwo => measured_width(WidthQuery::AtMostTwoRows, text_scale),
            Arrangement::OneRow => measured_width(WidthQuery::OneRow, text_scale),
            Arrangement::SharedLine => measured_width(WidthQuery::SharedLine, text_scale),
        };
        if let Some(window_px) = candidate {
            let placement = Placement {
                window_px,
                text_scale,
            };
            // What:
            // one window build proves the candidate is the arrangement this search wanted.
            // Why:
            // a measured threshold could point one width past its band,
            // and a test must never measure a window of another shape.
            if wanted.holds_for(&deck_at_size(window_px, text_scale, REFERENCE_FOLDER, 1)) {
                return placement;
            }
        }
        // What:
        // no width at this text scale shows the arrangement,
        // so the next attempt asks for a larger text, or fails naming every size it searched.
        // Why:
        // larger labels need more room, which moves the arrangement to a width the search can reach.
        text_scale *= TEXT_SCALE_SEARCH_STEP;
        assert!(
            text_scale <= MAX_SEARCHED_TEXT_SCALE,
            "no window width from {MIN_WINDOW_PX} px to {MAX_SEARCHED_WINDOW_PX} px shows {} at a text scale from {from_text_scale} to {MAX_SEARCHED_TEXT_SCALE}, searched in steps of {TEXT_SCALE_SEARCH_STEP}",
            wanted.name()
        );
    }
}

/// What:
/// `two_by_two` is the narrowest window whose mode control draws the 2×2 block.
/// Why:
/// the tests that measure the block's tightest cell start there.
fn two_by_two() -> Placement {
    return find(Arrangement::TwoByTwo, base_text_scale());
}

/// What:
/// `two_by_two_wider` is the widest window that still draws the 2×2 block.
/// Why:
/// D135's whole-name claims need the cell room the wider end of the block gives,
/// and the block's narrowest cell is only as wide as the reference cap.
fn two_by_two_wider() -> Placement {
    let narrow = two_by_two();
    let one_row_from = measured_width(WidthQuery::OneRow, narrow.text_scale);
    // What:
    // one pixel below the first one-row window is the block's last window,
    // and the widest searched window stands in when no searched width takes one row at all.
    // Why:
    // the block ends exactly where one row begins.
    let window_px = match one_row_from {
        Some(width) => width - 1.0,
        None => MAX_SEARCHED_WINDOW_PX,
    };
    let placement = Placement {
        window_px,
        text_scale: narrow.text_scale,
    };
    assert!(
        Arrangement::TwoByTwo.holds_for(&deck_at_size(
            window_px,
            narrow.text_scale,
            REFERENCE_FOLDER,
            1
        )),
        "{} is not {}: the search found the block at {}",
        describe(placement),
        Arrangement::TwoByTwo.name(),
        describe(narrow)
    );
    return placement;
}

/// What:
/// `one_per_row` is the app's smallest window,
/// where the deck draws one segment per row.
/// Why:
/// D135's 200 percent capture is drawn at that window,
/// and a narrow font can need a larger text scale before the arrangement appears there at all.
fn one_per_row() -> Placement {
    return find(Arrangement::OnePerRow, base_text_scale());
}

/// What:
/// `one_per_row_large_text` is the arrangement one segment per row at the 200 percent capture's text size.
/// Why:
/// D135's capture shows the folder name using the whole cell there,
/// and the text size is the capture's own,
/// so it keeps its own multiplier.
fn one_per_row_large_text() -> Placement {
    return find(Arrangement::OnePerRow, LARGE_TEXT_SCALE);
}

/// What:
/// `one_row` is the narrowest window whose mode control draws one row on a row of its own.
/// Why:
/// D136 gives the Shuffle segment the width the other three segments leave in exactly that arrangement.
fn one_row() -> Placement {
    return find(Arrangement::OneRow, base_text_scale());
}

/// What:
/// `one_row_wider` is the widest window that still draws one row on a row of its own.
/// Why:
/// growing the window between the two must move only the Shuffle segment,
/// so the other three are compared between them.
fn one_row_wider() -> Placement {
    let narrow = one_row();
    let shared_line_from = measured_width(WidthQuery::SharedLine, narrow.text_scale);
    // What:
    // one pixel below the first shared-line window is the last own-row window,
    // and the widest searched window stands in when no searched width shares the line at all.
    // Why:
    // the own row ends exactly where the shared line begins.
    let window_px = match shared_line_from {
        Some(width) => width - 1.0,
        None => MAX_SEARCHED_WINDOW_PX,
    };
    let placement = Placement {
        window_px,
        text_scale: narrow.text_scale,
    };
    assert!(
        Arrangement::OneRow.holds_for(&deck_at_size(
            window_px,
            narrow.text_scale,
            REFERENCE_FOLDER,
            1
        )),
        "{} is not {}: the search found the own row at {}",
        describe(placement),
        Arrangement::OneRow.name(),
        describe(narrow)
    );
    assert!(
        window_px > narrow.window_px,
        "the wider own-row window must be wider than {}",
        describe(narrow)
    );
    return placement;
}

/// What:
/// `shared_line` is the narrowest window whose transport group and mode control share one line.
/// Why:
/// that line is the one arrangement D136 leaves as it was,
/// and its window follows the width the four labels need,
/// so the guard test checks the arrangement exists at all.
fn shared_line() -> Placement {
    return find(Arrangement::SharedLine, base_text_scale());
}

/// What:
/// `shared_line_with_room` is the narrowest shared-line window whose control clears the total label's right edge.
/// Why:
/// at the very window where the two start to share a line,
/// they exactly fill the seek row,
/// so the control's right edge lands on the total label's edge there,
/// which is a degenerate case of the arrangement rather than the one D136's open question is about;
/// this width is inside the same arrangement with room to spare,
/// and it is measured for the same reason the others are:
/// the width follows the platform's font.
fn shared_line_with_room() -> Placement {
    let text_scale = base_text_scale();
    let measured = first_width_where(|width| {
        let deck = deck_at_size(width, text_scale, REFERENCE_FOLDER, 1);
        if !on_shared_line(&deck) {
            return false;
        }
        let control = box_one(&deck, "TransportDeck::mode-control");
        let total = box_one(&deck, "SeekRow::total-text");
        return total.0 + total.2 - (control.0 + control.2) > EDGE_TOLERANCE_PX;
    });
    let window_px = match measured {
        Some(found) => found,
        None => panic!(
            "no window width from {MIN_WINDOW_PX} px to {MAX_SEARCHED_WINDOW_PX} px on the shared line leaves the mode control clear of the total label's right edge at {text_scale} times the text"
        ),
    };
    return Placement {
        window_px,
        text_scale,
    };
}

/// What:
/// `shuffle_label` is the Shuffle segment's drawn label box:
/// the head of the name the segment has room for.
fn shuffle_label(deck: &DeckGeometryWindow) -> (f32, f32, f32, f32) {
    let labels: Vec<ElementHandle> = all(deck, "ModeSegment::label-text");
    assert_eq!(labels.len(), 4, "one drawn label per segment");
    return box_of(&labels[2]);
}

/// What:
/// `shuffle_tail` is the box after the drawn head,
/// holding the tail the markup draws after the middle ellipsis.
/// Why:
/// the tail element is in the window tree only while it has text,
/// so a cut name is told from a whole one by whether this exists at all.
fn shuffle_tail(deck: &DeckGeometryWindow) -> Option<(f32, f32, f32, f32)> {
    let shuffle = segments(deck)[2];
    let tails: Vec<(f32, f32, f32, f32)> = all(deck, "ModeSegment::tail-text")
        .iter()
        .map(box_of)
        .collect();
    for tail in tails {
        // A tail belongs to the Shuffle segment when it sits inside that segment's box on the same line.
        if tail.0 >= shuffle.0 && tail.0 < shuffle.0 + shuffle.2 && near(tail.1, shuffle.1) {
            return Some(tail);
        }
    }
    return None;
}

/// What:
/// `shuffle_ellipsis` is the box of the middle ellipsis in the Shuffle segment.
/// Why:
/// the ellipsis sits between the drawn head and the tail,
/// and its absence is how a whole label tells itself from a cut one.
fn shuffle_ellipsis(deck: &DeckGeometryWindow) -> Option<(f32, f32, f32, f32)> {
    let shuffle = segments(deck)[2];
    let ellipses: Vec<(f32, f32, f32, f32)> = all(deck, "ModeSegment::ellipsis-text")
        .iter()
        .map(box_of)
        .collect();
    for ellipsis in ellipses {
        // An ellipsis belongs to the Shuffle segment when it sits inside that segment's box on the same line.
        if ellipsis.0 >= shuffle.0
            && ellipsis.0 < shuffle.0 + shuffle.2
            && near(ellipsis.1, shuffle.1)
            && ellipsis.2 > 0.0
        {
            return Some(ellipsis);
        }
    }
    return None;
}

/// What:
/// `full_label_width` is the width the Shuffle label needs for the whole folder name.
/// Why:
/// the segment's own hidden probe measures it,
/// so "shown whole" is whether the drawn label is as wide as that.
fn full_label_width(deck: &DeckGeometryWindow) -> f32 {
    return box_one(deck, "TransportDeck::m-shuffle-folder").2;
}

/// What:
/// `cap_label_width` is the width of D1's reference label `Shuffle Camellia`.
/// Why:
/// D135's claim is that a stacked cell's room is wider than that cap,
/// so the comparison names both.
fn cap_label_width(deck: &DeckGeometryWindow) -> f32 {
    return box_one(deck, "TransportDeck::m-shuffle-cap").2;
}

/// D136:
/// with the mode control on a row of its own,
/// its outer left edge lands on the elapsed label's left edge.
#[test]
fn the_mode_control_starts_on_the_elapsed_labels_left_edge() {
    for placement in [one_row(), two_by_two(), one_per_row()] {
        let deck = deck_at(placement, REFERENCE_FOLDER, 1);
        assert!(
            !on_shared_line(&deck),
            "{}: the control has a row of its own",
            describe(placement)
        );
        let control = box_one(&deck, "TransportDeck::mode-control");
        let elapsed = box_one(&deck, "SeekRow::elapsed-text");
        assert!(
            near(control.0, elapsed.0),
            "{}: the control starts at {}, the elapsed label at {}",
            describe(placement),
            control.0,
            elapsed.0
        );
    }
}

/// D136:
/// with the mode control on a row of its own,
/// its outer right edge lands on the total label's right edge.
#[test]
fn the_mode_control_ends_on_the_total_labels_right_edge() {
    for placement in [one_row(), two_by_two(), one_per_row()] {
        let deck = deck_at(placement, REFERENCE_FOLDER, 1);
        let control = box_one(&deck, "TransportDeck::mode-control");
        let total = box_one(&deck, "SeekRow::total-text");
        assert!(
            near(control.0 + control.2, total.0 + total.2),
            "{}: the control ends at {}, the total label at {}",
            describe(placement),
            control.0 + control.2,
            total.0 + total.2
        );
    }
}

/// D136,
/// D135:
/// each value the searches found draws the arrangement the tests below measure with it.
/// Why:
/// a search that answered a width of another arrangement,
/// would put every assertion of that test on a window of the wrong shape,
/// and the pixel widths it reports are the platform's,
/// so no test may compare them with a number written here.
#[test]
fn the_found_values_give_the_three_arrangements() {
    for (wanted, placement) in [
        (Arrangement::OneRow, one_row()),
        (Arrangement::TwoByTwo, two_by_two()),
        (Arrangement::OnePerRow, one_per_row()),
        (Arrangement::OnePerRow, one_per_row_large_text()),
        (Arrangement::SharedLine, shared_line()),
    ] {
        let deck = deck_at(placement, REFERENCE_FOLDER, 1);
        assert!(
            wanted.holds_for(&deck),
            "{} is not {}: it draws {} rows{}",
            describe(placement),
            wanted.name(),
            rows_of(&deck),
            if on_shared_line(&deck) {
                " on the shared line"
            } else {
                " on a row of its own"
            }
        );
    }
}

/// D136:
/// in one row the Repeat,
/// In order and Shuffle all segments keep their natural widths while the window grows,
/// and the Shuffle segment takes all the width they leave.
#[test]
fn one_row_gives_the_shuffle_segment_the_width_the_others_leave() {
    let narrow = one_row();
    let wide = one_row_wider();
    let narrow_deck = deck_at(narrow, REFERENCE_FOLDER, 1);
    let wide_deck = deck_at(wide, REFERENCE_FOLDER, 1);
    assert!(
        Arrangement::OneRow.holds_for(&narrow_deck),
        "{} is one row on a row of its own",
        describe(narrow)
    );
    assert!(
        Arrangement::OneRow.holds_for(&wide_deck),
        "{} is one row on a row of its own",
        describe(wide)
    );
    let narrow_boxes = segments(&narrow_deck);
    let wide_boxes = segments(&wide_deck);
    for index in [0, 1, 3] {
        assert!(
            near(narrow_boxes[index].2, wide_boxes[index].2),
            "segment {index} is {} px at {} and {} px at {}",
            narrow_boxes[index].2,
            describe(narrow),
            wide_boxes[index].2,
            describe(wide)
        );
    }
    // The window the wider placement adds is exactly what the Shuffle segment takes.
    let added = wide.window_px - narrow.window_px;
    assert!(
        near(wide_boxes[2].2 - narrow_boxes[2].2, added),
        "the Shuffle segment takes the {added} px the wider window adds, {} px at {} against {} px at {}",
        wide_boxes[2].2,
        describe(wide),
        narrow_boxes[2].2,
        describe(narrow)
    );
    // The four segments together fill the control exactly,
    // once the three shared hairlines are counted once.
    for deck in [&narrow_deck, &wide_deck] {
        let control = box_one(deck, "TransportDeck::mode-control");
        let sum: f32 = segments(deck).iter().map(|found| return found.2).sum();
        assert!(
            near(sum - 3.0 * SHARED_HAIRLINE_PX, control.2),
            "the segments take {} px of the control's {} px",
            sum - 3.0 * SHARED_HAIRLINE_PX,
            control.2
        );
    }
}

/// D135:
/// a 2×2 cell shows a folder name the reference cap would cut,
/// and its room is wider than that cap.
#[test]
fn a_stacked_cell_shows_a_name_the_reference_cap_would_cut() {
    let placement = two_by_two_wider();
    let deck = deck_at(placement, WIDER_FOLDER, 1);
    assert!(
        Arrangement::TwoByTwo.holds_for(&deck),
        "{} is the 2×2 block",
        describe(placement)
    );
    let drawn = shuffle_label(&deck);
    let full = full_label_width(&deck);
    let cap = cap_label_width(&deck);
    assert!(
        full > cap,
        "{WIDER_FOLDER} is wider than the reference cap, {full} px against {cap} px"
    );
    assert!(
        near(drawn.2, full),
        "{}: the cell draws all {full} px of the label, not {} of them",
        describe(placement),
        drawn.2
    );
    assert!(
        shuffle_tail(&deck).is_none(),
        "nothing is cut, so no tail is drawn"
    );
}

/// D135:
/// the one-per-row arrangement also gives the folder name its whole cell.
#[test]
fn a_one_per_row_cell_shows_a_name_the_reference_cap_would_cut() {
    let placement = one_per_row_large_text();
    let deck = deck_at(placement, WIDER_FOLDER, 1);
    // This claim concerns the app's 200% capture. A platform default such as
    // DejaVu Math can make the name wider than the entire available cell.
    crate::ui_test_support::settle();
    assert!(
        Arrangement::OnePerRow.holds_for(&deck),
        "{} is one segment per row",
        describe(placement)
    );
    let drawn = shuffle_label(&deck);
    let full = full_label_width(&deck);
    assert!(
        full > cap_label_width(&deck),
        "the example must exceed the reference cap"
    );
    assert!(
        near(drawn.2, full),
        "{}: the cell draws all {full} px of the label, not {} of them",
        describe(placement),
        drawn.2
    );
    assert!(
        shuffle_tail(&deck).is_none(),
        "nothing is cut, so no tail is drawn"
    );
}

/// D135 and D1:
/// a name wider than the stacked cell still gets the middle ellipsis,
/// drawn as a head,
/// then a tail.
#[test]
fn a_name_wider_than_a_stacked_cell_keeps_the_middle_ellipsis() {
    let placement = two_by_two();
    let deck = deck_at(placement, LONG_FOLDER, 1);
    let drawn = shuffle_label(&deck);
    let full = full_label_width(&deck);
    let tail = shuffle_tail(&deck).expect("a cut name draws the tail after its ellipsis");
    let shuffle = segments(&deck)[2];
    assert!(
        drawn.2 < full,
        "{}: the drawn head is cut from {full} px to {} px",
        describe(placement),
        drawn.2
    );
    assert!(tail.2 > 0.0, "the tail after the ellipsis is drawn");
    assert!(
        drawn.0 + drawn.2 <= tail.0,
        "the head ends at {} and the tail starts at {}, left to right",
        drawn.0 + drawn.2,
        tail.0
    );
    assert!(
        tail.0 + tail.2 <= shuffle.0 + shuffle.2,
        "the head and the tail stay inside the Shuffle cell"
    );
}

/// D1 and issue 6942:
/// a folder name wider than its cell is cut with its drawn head and tail balanced around the ellipsis,
/// and the two pieces meet the ellipsis without a free gap.
#[test]
fn a_cut_shuffle_name_balances_its_drawn_head_and_tail() {
    let placement = two_by_two();
    let deck = deck_at(placement, ISSUE_FOLDER, 1);
    let drawn = shuffle_label(&deck);
    let ellipsis = shuffle_ellipsis(&deck).expect("a cut name draws the middle ellipsis");
    let tail = shuffle_tail(&deck).expect("a cut name draws the tail after the ellipsis");
    let shuffle = segments(&deck)[2];
    let prefix = box_one(&deck, "TransportDeck::m-shuffle-prefix");
    let head_width = drawn.2 - prefix.2;
    let tail_width = tail.2;
    assert!(
        head_width > 0.0 && tail_width > 0.0,
        "{}: the cut draws both name ends: head {head_width} px, tail {tail_width} px",
        describe(placement)
    );
    let difference = (head_width - tail_width).abs();
    let total = head_width + tail_width;
    let full = full_label_width(&deck);
    assert!(
        difference <= total * 0.25,
        "{}: the drawn head {head_width} px and tail {tail_width} px are balanced around the ellipsis (label {drawn:?}, prefix {prefix:?}, ellipsis {ellipsis:?}, tail {tail:?}, shuffle {shuffle:?}, full {full} px)",
        describe(placement)
    );
    assert!(
        near(ellipsis.0, drawn.0 + drawn.2),
        "{}: the ellipsis starts at the head's end, {} against {}",
        describe(placement),
        ellipsis.0,
        drawn.0 + drawn.2
    );
    assert!(
        near(tail.0, ellipsis.0 + ellipsis.2),
        "{}: the tail starts at the ellipsis's end, {} against {}",
        describe(placement),
        tail.0,
        ellipsis.0 + ellipsis.2
    );
    assert!(
        tail.0 + tail.2 <= shuffle.0 + shuffle.2,
        "{}: the head, ellipsis and tail stay inside the Shuffle cell",
        describe(placement)
    );
}

/// D135:
/// a CJK folder name is measured and shown whole in a stacked cell.
#[test]
fn a_stacked_cell_shows_a_cjk_name_whole() {
    let placement = two_by_two_wider();
    let deck = deck_at(placement, CJK_FOLDER, 1);
    let drawn = shuffle_label(&deck);
    let full = full_label_width(&deck);
    assert!(
        near(drawn.2, full),
        "{CJK_FOLDER} is drawn whole at {}: {full} px, not {} px",
        describe(placement),
        drawn.2
    );
    assert!(
        shuffle_tail(&deck).is_none(),
        "a name that fits draws no tail"
    );
}

/// D135 and D18:
/// a one-character name is shown whole and leaves the segment's width to the window.
#[test]
fn a_one_character_name_is_shown_whole_and_does_not_narrow_the_segment() {
    let placement = two_by_two();
    let short = deck_at(placement, ONE_CHARACTER_FOLDER, 1);
    let longer = deck_at(placement, WIDER_FOLDER, 1);
    let drawn = shuffle_label(&short);
    let full = full_label_width(&short);
    assert!(
        near(drawn.2, full),
        "{}: the one-character name is drawn whole",
        describe(placement)
    );
    assert!(
        shuffle_tail(&short).is_none(),
        "a name that fits draws no tail"
    );
    assert!(
        near(segments(&short)[2].2, segments(&longer)[2].2),
        "the Shuffle cell keeps one width for either name (D18)"
    );
}

/// The unselected text alone and the selected check plus text share the center of each segment.
/// Include the whole cut name in the measurement,
/// from the prefix to the far end of the tail.
#[test]
fn mode_segments_center_the_visible_content_without_recutting_the_name() {
    for placement in [
        shared_line(),
        one_row(),
        two_by_two(),
        one_per_row_large_text(),
    ] {
        for name in [ONE_CHARACTER_FOLDER, LONG_FOLDER] {
            let reference = deck_at(placement, name, 0);
            let head = shuffle_label(&reference);
            let tail = shuffle_tail(&reference);
            for mode in 0..4 {
                let deck = deck_at(placement, name, mode);
                let labels = all(&deck, "ModeSegment::label-text");
                let cells = segments(&deck);
                assert_eq!(labels.len(), cells.len());
                assert!(near(head.2, shuffle_label(&deck).2));
                assert_eq!(
                    tail.map(|part| return part.2),
                    shuffle_tail(&deck).map(|part| return part.2)
                );
                for (index, (label, cell)) in labels.iter().zip(&cells).enumerate() {
                    let text = box_of(label);
                    let end = if index == 2 {
                        shuffle_tail(&deck).unwrap_or(text)
                    } else {
                        text
                    };
                    let start = if index == mode as usize {
                        box_one(&deck, "ModeSegment::check-mark").0
                    } else {
                        text.0
                    };
                    let center = (start + end.0 + end.2) / 2.0;
                    let expected = cell.0 + cell.2 / 2.0;
                    assert!(
                        near(center, expected),
                        "{}: mode {mode}, segment {index} centers at {center} instead of {expected} for {name}",
                        describe(placement)
                    );
                }
            }
        }
    }
}

/// Only the visible group slides.
/// Reversing before it settles starts from the current position.
#[test]
fn a_mode_change_slides_the_name_and_reverses_without_a_jump() {
    let placement = one_row();
    let deck = deck_at(placement, LONG_FOLDER, 0);
    let cells = segments(&deck);
    let start = shuffle_label(&deck);
    let finish = shuffle_label(&deck_at(placement, LONG_FOLDER, 2));
    let tail = shuffle_tail(&deck).expect("the long folder needs a tail");
    let duration = crate::ui_render_support::PASS_STEP;
    deck.set_mode(2);
    crate::ui_test_support::settle();
    assert_eq!(shuffle_label(&deck), start);
    i_slint_backend_testing::mock_elapsed_time(duration / 2);
    crate::ui_test_support::settle();
    let middle = shuffle_label(&deck);
    assert!(
        start.0 < middle.0 && middle.0 < finish.0,
        "{start:?} -> {middle:?} -> {finish:?}"
    );
    assert!(near(start.2, middle.2));
    let moving_tail = shuffle_tail(&deck).expect("the tail stays visible during the slide");
    assert!(near(moving_tail.0 - tail.0, middle.0 - start.0));
    assert_eq!(segments(&deck), cells);
    assert_eq!(all(&deck, "ModeSegment::check-mark").len(), 2);
    deck.set_mode(0);
    crate::ui_test_support::settle();
    assert_eq!(shuffle_label(&deck), middle);
    i_slint_backend_testing::mock_elapsed_time(duration);
    crate::ui_test_support::settle();
    assert_eq!(shuffle_label(&deck), start);
    assert_eq!(segments(&deck), cells);
    assert_eq!(all(&deck, "ModeSegment::check-mark").len(), 1);
}

/// D135 and D136:
/// every segment reserves the check mark's room,
/// so selecting a mode never widens or narrows a segment.
#[test]
fn selecting_a_mode_never_moves_a_segment() {
    for placement in [one_row(), two_by_two(), one_per_row_large_text()] {
        let unselected = segments(&deck_at(placement, REFERENCE_FOLDER, 1));
        for mode in [0, 2, 3] {
            let selected = segments(&deck_at(placement, REFERENCE_FOLDER, mode));
            for index in 0..4 {
                assert!(
                    near(unselected[index].0, selected[index].0)
                        && near(unselected[index].2, selected[index].2),
                    "{}: mode {mode} moves segment {index} to {} width {} against {} width {}",
                    describe(placement),
                    selected[index].0,
                    selected[index].2,
                    unselected[index].0,
                    unselected[index].2
                );
            }
        }
    }
}

/// D1:
/// every mode segment keeps at least 12 px of horizontal padding once one row has a row of its own,
/// where the three fixed segments hug their labels and show the pad directly.
#[test]
fn every_mode_segment_keeps_at_least_12_px_of_padding() {
    let placement = one_row();
    for mode in 0..4 {
        let deck = deck_at(placement, REFERENCE_FOLDER, mode);
        let cells = segments(&deck);
        let labels = all(&deck, "ModeSegment::label-text");
        let checks = all(&deck, "ModeSegment::check-mark");
        assert_eq!(labels.len(), 4, "one drawn label per segment");
        assert_eq!(
            checks.len(),
            1,
            "only the selected segment draws the check mark"
        );
        let cell = cells[mode as usize];
        let check = box_of(&checks[0]);
        let label = box_of(&labels[mode as usize]);
        let left_pad = check.0 - cell.0;
        let right_pad = cell.0 + cell.2 - (label.0 + label.2);
        assert!(
            left_pad >= CONTENT_PADDING_FLOOR_PX - PIXEL_ROUNDING_PX,
            "{}: mode {mode} keeps {left_pad} px of padding at its start edge, below the 12 px floor (cell {cell:?}, check {check:?})",
            describe(placement)
        );
        assert!(
            right_pad >= CONTENT_PADDING_FLOOR_PX - PIXEL_ROUNDING_PX,
            "{}: mode {mode} keeps {right_pad} px of padding at its end edge, below the 12 px floor (cell {cell:?}, label {label:?})",
            describe(placement)
        );
    }
}

/// D1 and D18:
/// the rows follow the window and the text size and never the folder name,
/// taking the 2×2 block at the reporting phone's 100 percent text and four rows at 200 percent and at the narrow width,
/// whatever the folder is called.
#[test]
fn the_rows_follow_the_window_and_text_size_never_the_folder_name() {
    let cases = [
        (REPORTING_PHONE_WINDOW_PX, 1.0, 2),
        (REPORTING_PHONE_WINDOW_PX, LARGE_TEXT_SCALE, 4),
        (NARROW_PHONE_WINDOW_PX, 1.0, 4),
    ];
    for (window_px, text_scale, expected_rows) in cases {
        let placement = Placement {
            window_px,
            text_scale,
        };
        for folder in [REFERENCE_FOLDER, WIDER_FOLDER, LONG_FOLDER] {
            let deck = deck_at(placement, folder, 1);
            assert_eq!(
                rows_of(&deck),
                expected_rows,
                "{} with folder {folder} must take {expected_rows} rows",
                describe(placement)
            );
        }
    }
}

/// D18:
/// the arrangement and every segment's box follow the window,
/// never the folder name.
#[test]
fn the_folder_name_never_moves_the_mode_control() {
    let placement = two_by_two();
    let named = [
        REFERENCE_FOLDER,
        WIDER_FOLDER,
        LONG_FOLDER,
        CJK_FOLDER,
        ONE_CHARACTER_FOLDER,
    ];
    let decks = named.map(|folder| return deck_at(placement, folder, 1));
    let first = segments(&decks[0]);
    let control = box_one(&decks[0], "TransportDeck::mode-control");
    for (index, deck) in decks.iter().enumerate().skip(1) {
        assert_eq!(
            rows_of(deck),
            rows_of(&decks[0]),
            "{}: name {index} takes another arrangement",
            describe(placement)
        );
        let boxes = segments(deck);
        for segment in 0..4 {
            assert!(
                near(boxes[segment].0, first[segment].0)
                    && near(boxes[segment].2, first[segment].2),
                "{}: name {index} moves segment {segment} to {} width {} against {} width {}",
                describe(placement),
                boxes[segment].0,
                boxes[segment].2,
                first[segment].0,
                first[segment].2
            );
        }
        let other = box_one(deck, "TransportDeck::mode-control");
        assert!(
            near(other.0, control.0) && near(other.2, control.2),
            "{}: name {index} moves the mode control to {} width {} against {} width {}",
            describe(placement),
            other.0,
            other.2,
            control.0,
            control.2
        );
    }
}

/// D136,
/// open question:
/// on the shared line the mode control keeps its natural width beside the transport group,
/// so it cannot reach the clock labels' outer edges there.
/// The design record leaves the shared line to the owner,
/// so this test records the behaviour the deck has until that answer lands.
#[test]
fn the_shared_line_keeps_the_control_beside_the_transport_group() {
    let placement = shared_line_with_room();
    let deck = deck_at(placement, REFERENCE_FOLDER, 1);
    assert!(
        on_shared_line(&deck),
        "{}: the controls share one line",
        describe(placement)
    );
    let control = box_one(&deck, "TransportDeck::mode-control");
    let total = box_one(&deck, "SeekRow::total-text");
    let prev = first_transport_button(&deck);
    assert!(
        control.0 > prev.0,
        "the control starts right of the transport group, not at the seek row's left edge"
    );
    assert!(
        !near(control.0 + control.2, total.0 + total.2),
        "the control ends before the total label's right edge on the shared line"
    );
}

/// Rendered heading checks reuse this module's geometry accessors.
#[path = "ui_deck_heading_render_tests.rs"]
mod heading;
