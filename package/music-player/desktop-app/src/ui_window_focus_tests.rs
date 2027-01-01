//! Tests of `ui_window_focus.rs`:
//! which window events change the front.

use i_slint_backend_winit::winit::dpi::PhysicalPosition;
use i_slint_backend_winit::winit::event::{
    ButtonSource,
    DeviceId,
    ElementState,
    FingerId,
    MouseButton,
    MouseScrollDelta,
    PointerSource,
    ScrollSource,
    TouchPhase,
    WindowEvent,
};

use super::{
    Front,
    Way,
    front_change,
    pointer_seen,
    way_for_token,
};

/// A non-empty token chooses the compositor activation,
/// while an empty or absent one chooses attention.
#[test]
fn a_token_activates_and_an_empty_or_absent_token_asks_for_attention() {
    // What:     `matches!` matches the variant and keeps the token text out for the comparison.
    // Why:      The trial showed an empty token does nothing, so only a present token activates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(wayForToken('token')).toEqual({ kind: 'withToken', token: 'token' });
    // ```
    match way_for_token(Some("token")) {
        Way::WithToken(text) => assert_eq!(text, "token"),
        Way::Attention => panic!("a token must choose compositor activation"),
    }
    assert!(matches!(way_for_token(Some("")), Way::Attention));
    assert!(matches!(way_for_token(Some("   ")), Way::Attention));
    assert!(matches!(way_for_token(None), Way::Attention));
}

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

#[test]
fn a_press_a_wheel_turn_and_a_touch_are_placed_and_nothing_else_is() {
    // The stand-in device id is only compared, never handed to winit or the system.
    const STAND_IN_DEVICE_ID: i64 = 0;
    let device_id = DeviceId::from_raw(STAND_IN_DEVICE_ID);
    let mut cursor = (0.0, 0.0);
    let moved = WindowEvent::PointerMoved {
        device_id: Some(device_id),
        position: PhysicalPosition::new(30.0, 50.0),
        primary: true,
        source: PointerSource::Mouse,
    };
    assert_eq!(pointer_seen(&moved, &mut cursor, 2.0), None);
    let pressed = WindowEvent::PointerButton {
        device_id: Some(device_id),
        state: ElementState::Pressed,
        position: PhysicalPosition::new(60.0, 80.0),
        primary: true,
        button: ButtonSource::Mouse(MouseButton::Left),
        is_macos_activation_click: false,
    };
    assert_eq!(pointer_seen(&pressed, &mut cursor, 2.0), Some((30.0, 40.0)));
    let released = WindowEvent::PointerButton {
        device_id: Some(device_id),
        state: ElementState::Released,
        position: PhysicalPosition::new(60.0, 80.0),
        primary: true,
        button: ButtonSource::Mouse(MouseButton::Left),
        is_macos_activation_click: false,
    };
    assert_eq!(pointer_seen(&released, &mut cursor, 2.0), None);
    let wheel = WindowEvent::MouseWheel {
        device_id: Some(device_id),
        delta: MouseScrollDelta::LineDelta(0.0, -1.0),
        phase: TouchPhase::Moved,
        source: ScrollSource::Unknown,
    };
    assert_eq!(pointer_seen(&wheel, &mut cursor, 2.0), Some((15.0, 25.0)));
    let finger = FingerId::from_raw(0);
    let touch = WindowEvent::PointerButton {
        device_id: Some(device_id),
        state: ElementState::Pressed,
        position: PhysicalPosition::new(80.0, 90.0),
        primary: true,
        button: ButtonSource::Touch {
            finger_id: finger,
            force: None,
        },
        is_macos_activation_click: false,
    };
    assert_eq!(pointer_seen(&touch, &mut cursor, 2.0), Some((40.0, 45.0)));
    let touch_moved = WindowEvent::PointerMoved {
        device_id: Some(device_id),
        position: PhysicalPosition::new(120.0, 130.0),
        primary: true,
        source: PointerSource::Touch {
            finger_id: finger,
            force: None,
        },
    };
    assert_eq!(pointer_seen(&touch_moved, &mut cursor, 2.0), None);
    assert_eq!(
        pointer_seen(&wheel, &mut cursor, 2.0),
        Some((15.0, 25.0)),
        "a touch move is not the mouse cursor's place"
    );
}
