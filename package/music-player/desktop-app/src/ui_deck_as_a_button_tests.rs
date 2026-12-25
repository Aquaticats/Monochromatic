//! The deck as a round button and the motion between the two (D162):
//! where the circle and the card are at every moment,
//! what each press asks for,
//! and that the deck is not laid out anew while it travels.

/// What:
///     `use std::cell::Cell` imports a box whose value can change while it is shared,
///     and `use std::rc::Rc` a value with several owners on one thread.
/// Why:
///     A callback counts its calls in one and the test reads the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counter = { value: 0 };
/// ```
use std::cell::Cell;
/// What:
///     `Rc` is the shared owner;
///     its sibling `Arc` is for several threads.
/// Why:
///     The callback and the test both hold the counter,
///     on one thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared.
/// ```
use std::rc::Rc;
/// What:
///     `Duration` is a span of time.
/// Why:
///     The mock clock moves by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///     `ComponentHandle` is the trait that gives a window its `window`,
///     `show` and `global` methods.
/// Why:
///     The tests size and show the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: methods of the window object.
/// ```
use slint::ComponentHandle;
/// What:
///     `LogicalPosition` and `LogicalSize` are a point and a size in the window's own units.
/// Why:
///     Presses and window sizes are given in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Point = { x: number; y: number };
/// ```
use slint::{LogicalPosition, LogicalSize};
/// What:
///     `WindowEvent` is what a window system tells a window,
///     and `PointerEventButton` names a mouse button.
/// Why:
///     The tests press and scroll as a pointer does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowEvent = PointerEvent | WheelEvent;
/// ```
use slint::platform::{PointerEventButton, WindowEvent};

/// What:
///     `use crate::DeckAsAButtonWindow` imports the harness window Slint generated.
/// Why:
///     It holds the component under test alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeckAsAButtonWindow } from './ui';
/// ```
use crate::DeckAsAButtonWindow;

/// The window sizes the button has to work in:
/// the smallest,
/// the one of the owner's report,
/// and two more.
const SIZES: [(f32, f32); 4] = [(360.0, 360.0), (370.0, 427.0), (480.0, 400.0), (900.0, 360.0)];
/// The button's diameter (D162).
const BUTTON: f32 = 56.0;
/// How far the component floats the button from the edges,
/// its own default.
const EDGE: f32 = 16.0;
/// How far the open card stays from the window's edges,
/// its own default.
const MARGIN: f32 = 8.0;
/// The most of its whole way anything moves in one millisecond:
/// the radius on closing,
/// whose curve cubic-bezier(0,
/// 0,
/// 0.2, 1) starts at 1 / 0.2 = 5 times its mean speed over its 183 ms,
/// and a tenth of slack.
const STEEPEST_SHARE_PER_MS: f32 = 1.1 * (1.0 / 0.2) / 183.0;
/// Longer than the longest of the four motions with its delay.
const SETTLED_MS: u64 = 600;

/// What:
///     `struct Shape` is what can be read of the motion at one moment.
/// Why:
///     The tests compare moments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shape = { x: number; y: number; r: number; cardX: number; cardY: number; cardW: number; cardH: number; face: number };
/// ```
#[derive(Clone, Copy, Debug)]
struct Shape {
    x: f32,
    y: f32,
    r: f32,
    card_x: f32,
    card_y: f32,
    card_w: f32,
    card_h: f32,
    face: f32,
}

/// Reads the shape the window shows now.
fn shape(window: &DeckAsAButtonWindow) -> Shape {
    // What:     `Shape { ... }` builds the record; the tail expression is returned.
    // Why:      One read of every value at one moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { x: window.circleX, y: window.circleY };
    // ```
    return Shape {
        x: window.get_circle_x(),
        y: window.get_circle_y(),
        r: window.get_circle_radius(),
        card_x: window.get_card_x(),
        card_y: window.get_card_y(),
        card_w: window.get_card_width(),
        card_h: window.get_card_height(),
        face: window.get_face_opacity(),
    };
}

/// Builds the harness window at one size on the testing backend.
fn window_at(width: f32, height: f32) -> DeckAsAButtonWindow {
    crate::ui_test_support::keep_records_in_scratch();
    // What:     `thread_local!` declares a value each thread has its own of; `Cell<bool>` changes while shared.
    // Why:      The testing backend installs once per thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let installed = false;
    // ```
    thread_local! {
        static INSTALLED: Cell<bool> = const { Cell::new(false) };
    }
    if !INSTALLED.get() {
        i_slint_backend_testing::init_no_event_loop();
        INSTALLED.set(true);
    }
    // What:     `.expect("...")` takes the window out of the `Result` or ends the test with that message.
    // Why:      A window that cannot be built fails every test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = new DeckAsAButtonWindow();
    // ```
    let window: DeckAsAButtonWindow =
        DeckAsAButtonWindow::new().expect("the window builds on the testing backend");
    // `&` is not needed: the window hands its own handle to the wiring.
    crate::ui_deck_labels::wire_deck_labels(window.global::<crate::DeckLabels>());
    window.window().set_size(LogicalSize::new(width, height));
    window.show().expect("the window shows on the testing backend");
    slint::platform::update_timers_and_animations();
    return window;
}

/// Moves the mock clock on by `milliseconds`,
/// one step,
/// and runs what became due.
fn pass(milliseconds: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(milliseconds));
    slint::platform::update_timers_and_animations();
}

/// What:
///     `fn sample` sets `open` and reads the shape every millisecond until the motion is over,
///     the first read before any time has passed.
///     `Vec<Shape>` is a growable list (an array `[Shape; N]` would need the count in advance).
/// Why:
///     A jump or a frame outside the window shows only between the ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sample(window: DeckAsAButtonWindow, open: boolean, milliseconds: number): Shape[]
/// ```
fn sample(window: &DeckAsAButtonWindow, open: bool, milliseconds: u64) -> Vec<Shape> {
    window.set_open(open);
    let mut shapes: Vec<Shape> = vec![shape(window)];
    for _ in 0..milliseconds {
        pass(1);
        shapes.push(shape(window));
    }
    return shapes;
}

/// Whether two lengths agree to a hundredth of a pixel.
fn near(one: f32, other: f32) -> bool {
    return (one - other).abs() < 0.01;
}

/// Closed,
/// the circle is the button,
/// `EDGE` from the right and bottom edges;
/// open,
/// the card stands at the foot,
/// in the middle across,
/// and the circle covers all of it;
/// closing ends where it began.
#[test]
fn starts_at_the_button_ends_at_the_card_and_comes_back() {
    for (width, height) in SIZES {
        let window = window_at(width, height);
        let closed = shape(&window);
        assert!(near(closed.x, width - EDGE - BUTTON / 2.0) && near(closed.y, height - EDGE - BUTTON / 2.0), "{closed:?}");
        assert!(near(closed.r, BUTTON / 2.0) && closed.face == 1.0, "{closed:?}");
        let open = *sample(&window, true, SETTLED_MS).last().expect("a last shape");
        let middle = height - MARGIN - open.card_h / 2.0;
        assert!(near(open.x, width / 2.0) && near(open.y, middle), "{width}x{height} {open:?}");
        assert!(near(open.card_x, (width - open.card_w) / 2.0) && near(open.card_y, height - MARGIN - open.card_h), "{open:?}");
        assert!(near(open.r, (open.card_w / 2.0).hypot(open.card_h / 2.0)), "{open:?}");
        assert!(window.get_card_fits(), "{width}x{height}: the whole deck fits its card {open:?}");
        assert!(open.face == 0.0 && open.card_h > 0.0, "{open:?}");
        let again = *sample(&window, false, SETTLED_MS).last().expect("a last shape");
        assert!(near(again.x, closed.x) && near(again.y, closed.y) && near(again.r, closed.r), "{again:?}");
        assert!(again.face == 1.0, "{again:?}");
    }
}

/// At no moment of either way does the card leave the window,
/// and the centre stays on the quarter ellipse between the button's place and the card's.
#[test]
fn keeps_the_card_in_the_window_and_the_centre_on_the_arc() {
    for (width, height) in SIZES {
        let window = window_at(width, height);
        let closed = shape(&window);
        let opening = sample(&window, true, SETTLED_MS);
        let foot = opening.last().expect("a last shape").y;
        let closing = sample(&window, false, SETTLED_MS);
        for now in opening.iter().chain(closing.iter()) {
            assert!(now.card_x >= -0.01 && now.card_y >= -0.01, "{width}x{height} {now:?}");
            assert!(now.card_x + now.card_w <= width + 0.01 && now.card_y + now.card_h <= height + 0.01, "{width}x{height} {now:?}");
            // The ellipse's centre is straight above or below the start and level with the end.
            let across = (now.x - closed.x) / (width / 2.0 - closed.x);
            let down = (now.y - closed.y) / (foot - closed.y);
            assert!(((across - 1.0).powi(2) + (down).powi(2) - 1.0).abs() < 0.001 || ((across).powi(2) + (down - 1.0).powi(2) - 1.0).abs() < 0.001, "{width}x{height} across {across} down {down}");
        }
    }
}

/// No step of one millisecond moves anything further than the steepest of the measured motions could,
/// also when the motion is turned back half-way.
/// A jump moves a whole way at once.
#[test]
fn never_jumps() {
    for (width, height) in SIZES {
        let window = window_at(width, height);
        let closed = shape(&window);
        let mut shapes = sample(&window, true, 150);
        let half_way = *shapes.last().expect("a last shape");
        let foot = height - MARGIN - half_way.card_h / 2.0;
        assert!(half_way.x < closed.x - 1.0 && half_way.x > width / 2.0 + 1.0, "the turn is taken half-way: {half_way:?}");
        shapes.extend(sample(&window, false, 100));
        shapes.extend(sample(&window, true, SETTLED_MS));
        shapes.extend(sample(&window, false, SETTLED_MS));
        let open_radius = shapes.iter().map(|now| return now.r).fold(0.0, f32::max);
        for pair in shapes.windows(2) {
            let (before, after) = (pair[0], pair[1]);
            assert!((after.x - before.x).abs() <= (closed.x - width / 2.0).abs() * STEEPEST_SHARE_PER_MS, "{before:?} {after:?}");
            assert!((after.y - before.y).abs() <= (closed.y - foot).abs() * STEEPEST_SHARE_PER_MS, "{before:?} {after:?}");
            assert!((after.r - before.r).abs() <= (open_radius - closed.r) * STEEPEST_SHARE_PER_MS, "{before:?} {after:?}");
            assert!((after.face - before.face).abs() <= 1.0 * STEEPEST_SHARE_PER_MS, "{before:?} {after:?}");
        }
    }
}

/// With reduced motion the deck is there at once and gone at once:
/// nothing is ever between the two ends.
#[test]
fn does_not_travel_with_reduced_motion() {
    let (width, height) = SIZES[1];
    let window = window_at(width, height);
    window.set_reduced_motion(true);
    let closed = shape(&window);
    let opened = sample(&window, true, SETTLED_MS);
    let open = *opened.last().expect("a last shape");
    let back = sample(&window, false, SETTLED_MS);
    for now in opened.iter().chain(back.iter()) {
        let at_an_end = (near(now.x, open.x) && near(now.r, open.r) && now.face == 0.0)
            || (near(now.x, closed.x) && near(now.r, closed.r) && now.face == 1.0);
        assert!(at_an_end, "{now:?}");
    }
}

/// The card keeps one size through the whole motion and the deck's heading is planned no more while it travels,
/// so nothing in the deck is laid out anew from frame to frame.
#[test]
fn does_not_lay_the_deck_out_anew_while_it_travels() {
    let (width, height) = SIZES[1];
    let window = window_at(width, height);
    // Count the deck's heading plans, which measure its texts.
    let plans: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let counted = Rc::clone(&plans);
    window.global::<crate::DeckLabels>().on_heading(move |folder, title, _, _, _, _, _| {
        counted.set(counted.get() + 1);
        let _ = (folder, title);
        return crate::HeadingPlan::default();
    });
    let first = sample(&window, true, SETTLED_MS);
    let after_first = plans.get();
    let again = [sample(&window, false, SETTLED_MS), sample(&window, true, SETTLED_MS)].concat();
    assert_eq!(plans.get(), after_first, "the heading was planned again while the card travelled");
    for now in first.iter().chain(again.iter()) {
        assert!(near(now.card_w, first[0].card_w) && near(now.card_h, first[0].card_h), "{now:?}");
    }
}

/// One press and release of the left button at a point.
fn press(window: &DeckAsAButtonWindow, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    window.window().dispatch_event(WindowEvent::PointerMoved { position });
    window.window().dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    window.window().dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
    pass(1);
}

/// One turn of the wheel at a point.
fn scroll(window: &DeckAsAButtonWindow, x: f32, y: f32) {
    window.window().dispatch_event(WindowEvent::PointerScrolled {
        position: LogicalPosition::new(x, y),
        delta_x: 0.0,
        delta_y: -40.0,
    });
    pass(1);
}

/// The button asks to open,
/// and the list under the closed component gets everything beside it.
#[test]
fn asks_to_open_and_leaves_the_list_alone_when_closed() {
    let (width, height) = SIZES[2];
    let window = window_at(width, height);
    press(&window, width - EDGE - BUTTON / 2.0, height - EDGE - BUTTON / 2.0);
    assert_eq!((window.get_open_requests(), window.get_list_presses()), (1, 0));
    press(&window, 4.0, 4.0);
    assert_eq!((window.get_open_requests(), window.get_list_presses()), (1, 1));
    // The wheel over the button moves the list.
    scroll(&window, width - EDGE - BUTTON / 2.0, height - EDGE - BUTTON / 2.0);
    assert_eq!(window.get_list_scrolls(), 1);
    window.invoke_learn_of_pointer(4.0, 4.0);
    assert_eq!(window.get_close_requests(), 0, "a closed deck has nothing to close");
}

/// Open,
/// a press or a turn of the wheel beside the card reaches the list and asks to close;
/// on the card it reaches neither.
#[test]
fn closes_and_lets_the_list_act_beside_the_open_card() {
    let (width, height) = SIZES[2];
    let window = window_at(width, height);
    let open = *sample(&window, true, SETTLED_MS).last().expect("a last shape");
    // Above the card, and in the margin at its left.
    for (x, y) in [(width / 2.0, open.card_y / 2.0), (open.card_x / 2.0, height - MARGIN - open.card_h / 2.0)] {
        let before = (window.get_list_presses(), window.get_list_scrolls(), window.get_close_requests());
        press(&window, x, y);
        window.invoke_learn_of_pointer(x, y);
        scroll(&window, x, y);
        let after = (window.get_list_presses(), window.get_list_scrolls(), window.get_close_requests());
        assert_eq!(after, (before.0 + 1, before.1 + 1, before.2 + 1), "at {x} {y}");
    }
    // On the card, beside every control: its upper left corner, inside the edge.
    let (x, y) = (open.card_x + EDGE / 2.0, open.card_y + EDGE / 2.0);
    let before = (window.get_list_presses(), window.get_list_scrolls(), window.get_close_requests());
    press(&window, x, y);
    window.invoke_learn_of_pointer(x, y);
    scroll(&window, x, y);
    let after = (window.get_list_presses(), window.get_list_scrolls(), window.get_close_requests());
    assert_eq!(after, before, "a press on the card is the card's");
}
