//! Tests of `ui_window_focus.rs`:
//! what the two front events call.

use std::cell::Cell;

use i_slint_backend_winit::winit::event::WindowEvent;

use super::heard_window_event;

/// Coming to the front calls the one function,
/// losing it the other.
#[test]
fn coming_to_the_front_and_losing_it_are_told_apart() {
    // `Cell` is a box whose value may change while it is only lent.
    let lost = Cell::new(0);
    let came = Cell::new(0);
    let count = |event: WindowEvent| {
        heard_window_event(&event, &|| lost.set(lost.get() + 1), &|| came.set(came.get() + 1));
    };
    count(WindowEvent::Focused(true));
    assert_eq!((lost.get(), came.get()), (0, 1));
    count(WindowEvent::Focused(false));
    assert_eq!((lost.get(), came.get()), (1, 1));
    count(WindowEvent::RedrawRequested);
    assert_eq!((lost.get(), came.get()), (1, 1));
}
