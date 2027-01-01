//! Tests of the pure window-size fit and the Slint scale rule.

/// The rule under test.
use crate::window_initial_size::{
    fitted_size,
    slint_scale_factor,
    slint_scale_factor_from_text,
};

/// What:
/// When the platform reports no free area before showing the window,
/// the preferred size passes through unchanged.
/// Why:
/// Wayland's compositor reports its bounds in the first configure;
/// the startup hook must not invent a smaller size there.
#[test]
fn without_a_reported_free_area_the_preferred_size_stays() {
    let fitted = fitted_size(480.0, 600.0, None, 1.5);
    assert_eq!(fitted.width, 480.0);
    assert_eq!(fitted.height, 600.0);
}

/// What:
/// On a roomy screen the preferred size stays.
/// Why:
/// A screen with room must look exactly as before.
#[test]
fn a_roomy_screen_keeps_the_preferred_size() {
    let fitted = fitted_size(480.0, 600.0, Some((1920, 1040)), 1.0);
    assert_eq!(fitted.width, 480.0);
    assert_eq!(fitted.height, 600.0);
}

/// What:
/// On the issue's 1280 by 800 screen at 150 % the preferred height shrinks to the free height.
/// Why:
/// The 600 logical units became 900 pixels,
/// taller than the 800-pixel screen;
/// the free width still fits the preferred width.
#[test]
fn the_issue_screen_shrinks_only_the_too_tall_height() {
    let fitted = fitted_size(480.0, 600.0, Some((1280, 772)), 1.5);
    assert_eq!(fitted.width, 480.0);
    assert_eq!(fitted.height, 514.0);
}

/// What:
/// A narrow screen shrinks the width and leaves the height alone.
/// Why:
/// Each dimension is limited by its own free edge.
#[test]
fn a_narrow_screen_shrinks_only_the_too_wide_width() {
    let fitted = fitted_size(480.0, 600.0, Some((300, 900)), 1.0);
    assert_eq!(fitted.width, 300.0);
    assert_eq!(fitted.height, 600.0);
}

/// What:
/// A screen smaller than the preferred size in both directions shrinks both,
/// rounding down.
/// Why:
/// A fractional division that rounded up would put one physical pixel past the free edge.
#[test]
fn both_dimensions_shrink_and_round_down() {
    let fitted = fitted_size(480.0, 600.0, Some((640, 400)), 1.5);
    assert_eq!(fitted.width, 426.0);
    assert_eq!(fitted.height, 266.0);
}

/// What:
/// The Slint scale uses the override when it is a positive number and the OS scale otherwise.
/// Why:
/// Slint ignores an unset,
/// unparseable or non-positive override,
/// and the fit must read the same factor.
#[test]
fn the_slint_scale_reads_the_override_like_slint() {
    assert_eq!(slint_scale_factor_from_text(2.0, Some("1.5")), 1.5);
    assert_eq!(slint_scale_factor_from_text(2.0, Some("1")), 1.0);
    assert_eq!(slint_scale_factor_from_text(2.0, Some("not a number")), 2.0);
    assert_eq!(slint_scale_factor_from_text(2.0, Some("0")), 2.0);
    assert_eq!(slint_scale_factor_from_text(2.0, Some("-1")), 2.0);
    assert_eq!(slint_scale_factor_from_text(2.0, None), 2.0);
}

/// What:
/// The public scale reader falls back to the supplied OS scale when the environment is unset.
/// Why:
/// The startup hook passes the monitor's scale factor from the event loop.
#[test]
fn without_an_environment_override_the_os_scale_is_used() {
    if std::env::var_os("SLINT_SCALE_FACTOR").is_none() {
        assert_eq!(slint_scale_factor(1.75), 1.75);
    }
}
