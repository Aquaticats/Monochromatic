//! Tests of `ui_window_focus.rs`:
//! which window events change the front.

use i_slint_backend_winit::winit::event::WindowEvent;

use super::{
    Front,
    front_change,
};

/// Coming to the front and losing it are told apart,
/// and other events change nothing.
#[test]
fn coming_to_the_front_and_losing_it_are_told_apart() {
    assert_eq!(front_change(&WindowEvent::Focused(true)), Some(Front::Came));
    assert_eq!(
        front_change(&WindowEvent::Focused(false)),
        Some(Front::Lost)
    );
    assert_eq!(front_change(&WindowEvent::RedrawRequested), None);
}
