//! Slint's own preference is set by the test as Slint's Windows backend sets it,
//! so no setting of the machine is read or changed.

/// Slint's preference and the testing backend's way to set it.
use i_slint_backend_testing::{
    MotionPreference,
    set_motion_preference,
};

/// What is under test.
use super::{
    keep_small_animations,
    slint_asks_for_less,
};
/// Time that passes only when the test says so.
use crate::ui_test_support::{
    advance,
    fresh_window_at,
};

#[test]
fn slint_is_put_back_whenever_it_is_told_to_drop_animations() {
    let (_app, _host) = fresh_window_at(900.0, 700.0);
    // Already "reduced" when the keeping begins, as on a Windows machine with animations off at the start.
    set_motion_preference(MotionPreference::Reduced);
    let _keeper = keep_small_animations();
    assert!(!slint_asks_for_less(), "put back at the start");
    // Twice, as at two gains of focus.
    for _ in 0..2 {
        set_motion_preference(MotionPreference::Reduced);
        advance(1);
        assert!(
            !slint_asks_for_less(),
            "put back at the event loop's next round"
        );
    }
}
