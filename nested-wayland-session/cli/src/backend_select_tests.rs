//! Backend selection regressions independent of a display.

use std::ffi::OsStr;

use super::*;

/// Every combination of the two parent Wayland display variables,
/// present or absent.
fn every_parent_combination() -> Vec<ParentEnvironment> {
    let mut combinations = Vec::new();
    for bits in 0..4u8 {
        combinations.push(ParentEnvironment {
            wayland_display: bits & 1 != 0,
            wayland_socket: bits & 2 != 0,
        });
    }
    return combinations;
}

/// Without the flag the nested window is chosen whether or not a parent Wayland display exists.
#[test]
fn default_backend_is_nested_winit_for_every_parent_combination() {
    let combinations = every_parent_combination();
    assert_eq!(combinations.len(), 4);
    for parent in combinations {
        let choice = select_backend(false, parent);
        assert_eq!(choice.kind, BackendKind::NestedWinit, "{parent:?}");
        assert!(!choice.ignored_parent_display, "{parent:?}");
    }
}

/// A missing parent display never turns headless on by itself.
#[test]
fn absent_parent_display_does_not_select_headless() {
    let absent = ParentEnvironment::default();
    assert!(!absent.any_display());
    assert_eq!(select_backend(false, absent).kind, BackendKind::NestedWinit);
}

/// The flag selects headless with or without a parent display,
/// and reports an ignored parent.
#[test]
fn headless_flag_selects_headless_for_every_parent_combination() {
    for parent in every_parent_combination() {
        let choice = select_backend(true, parent);
        assert_eq!(choice.kind, BackendKind::Headless, "{parent:?}");
        assert_eq!(
            choice.ignored_parent_display,
            parent.any_display(),
            "{parent:?}"
        );
    }
}

/// Empty values count as absent,
/// like libwayland treats them.
#[test]
fn empty_values_count_as_absent() {
    let parent = ParentEnvironment::from_values(Some(OsStr::new("")), Some(OsStr::new("")));
    assert_eq!(parent, ParentEnvironment::default());
    let present = ParentEnvironment::from_values(Some(OsStr::new("wayland-0")), None);
    assert!(present.wayland_display && !present.wayland_socket);
}

/// With no Wayland display the message says a Wayland desktop is needed and names the flag.
#[test]
fn missing_wayland_message_says_what_is_needed() {
    let message = missing_wayland_message();
    assert!(message.contains("Wayland desktop"), "{message}");
    assert!(message.contains("--headless"), "{message}");
}

/// With no parent Wayland display the failure keeps the original cause and names the flag.
#[test]
fn failure_without_parent_display_names_the_headless_flag() {
    let message = nested_failure_message("NoCompositor", ParentEnvironment::default());
    assert!(message.contains("--headless"), "{message}");
    assert!(message.contains("NoCompositor"), "{message}");
    assert!(message.contains("WAYLAND_DISPLAY"), "{message}");
}

/// With a parent display the failure keeps the original prefix
/// and still names the `--headless` remediation,
/// because the named display may be stale or unreachable.
#[test]
fn failure_with_parent_display_names_the_headless_flag() {
    for parent in every_parent_combination()
        .into_iter()
        .filter(|parent| return parent.any_display())
    {
        let message = nested_failure_message("NoCompositor", parent);
        assert!(
            message.starts_with("winit backend init failed: NoCompositor"),
            "{parent:?}: {message}"
        );
        assert!(message.contains("--headless"), "{parent:?}: {message}");
    }
}
