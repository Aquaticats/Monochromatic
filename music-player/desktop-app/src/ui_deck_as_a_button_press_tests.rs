//! Tests of presses and the wheel on the deck as a button when it is closed and open.

/// Import the parent test module's window helpers and constants.
use super::*;

/// One press and release of the left button at a point.
fn press(
    window: &DeckAsAButtonWindow,
    x: f32,
    y: f32,
) {
    let position = LogicalPosition::new(x, y);
    window.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
    pass(1);
}

/// One turn of the wheel at a point.
fn scroll(
    window: &DeckAsAButtonWindow,
    x: f32,
    y: f32,
) {
    window
        .window()
        .dispatch_event(WindowEvent::PointerScrolled {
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
    press(
        &window,
        width - EDGE - BUTTON / 2.0,
        height - EDGE - BUTTON / 2.0,
    );
    assert_eq!(
        (window.get_open_requests(), window.get_list_presses()),
        (1, 0)
    );
    press(&window, 4.0, 4.0);
    assert_eq!(
        (window.get_open_requests(), window.get_list_presses()),
        (1, 1)
    );
    // The wheel over the button moves the list.
    scroll(
        &window,
        width - EDGE - BUTTON / 2.0,
        height - EDGE - BUTTON / 2.0,
    );
    assert_eq!(window.get_list_scrolls(), 1);
    window.invoke_learn_of_pointer(4.0, 4.0);
    assert_eq!(
        window.get_close_requests(),
        0,
        "a closed deck has nothing to close"
    );
}

/// Open,
/// a press or a turn of the wheel beside the card reaches the list and asks to close;
/// on the card it reaches neither.
#[test]
fn closes_and_lets_the_list_act_beside_the_open_card() {
    let (width, height) = SIZES[2];
    let window = window_at(width, height);
    let open = *sample(&window, true, SETTLED_MS)
        .last()
        .expect("a last shape");
    // Above the card, far from it and just at its edge.
    for (x, y) in [
        (width / 2.0, open.card_y / 2.0),
        (open.card_x + EDGE, open.card_y - 1.0),
    ] {
        let before = (
            window.get_list_presses(),
            window.get_list_scrolls(),
            window.get_close_requests(),
        );
        press(&window, x, y);
        window.invoke_learn_of_pointer(x, y);
        scroll(&window, x, y);
        let after = (
            window.get_list_presses(),
            window.get_list_scrolls(),
            window.get_close_requests(),
        );
        assert_eq!(
            after,
            (before.0 + 1, before.1 + 1, before.2 + 1),
            "at {x} {y}"
        );
    }
    // On the card, beside every control: its upper left corner, inside the edge.
    let (x, y) = (open.card_x + EDGE / 2.0, open.card_y + EDGE / 2.0);
    let before = (
        window.get_list_presses(),
        window.get_list_scrolls(),
        window.get_close_requests(),
    );
    press(&window, x, y);
    window.invoke_learn_of_pointer(x, y);
    scroll(&window, x, y);
    let after = (
        window.get_list_presses(),
        window.get_list_scrolls(),
        window.get_close_requests(),
    );
    assert_eq!(after, before, "a press on the card is the card's");
}
