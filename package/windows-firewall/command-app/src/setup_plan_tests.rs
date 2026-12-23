//! Controls for the marker cuts around a take-over and the healthy no-look promise.

/// What:
///     `wfwc_rule_core::InstallMarker` is the marker text left in the install folder:
///     final,
///     taking over,
///     missing or other.
/// Why:
///     The controls pass each marker kind to the older-version check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { InstallMarker } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::InstallMarker;

/// What:
///     `crate::setup_plan::older_version_from_marker` decides from the marker and files whether
///     an older wfwc is installed,
///     asking for the take-over plan only when needed.
/// Why:
///     The controls prove a healthy final marker never starts the plan program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { olderVersionFromMarker } from './setup_plan.ts';
/// ```
use crate::setup_plan::older_version_from_marker;

/// A healthy final marker never starts the plan program,
/// even if a record were unfinished.
#[test]
fn healthy_final_marker_never_starts_a_second_program() {
    let older: bool = older_version_from_marker(InstallMarker::Final, true, true, || -> bool {
        panic!("a final marker must not read the take-over plan")
    });
    assert!(!older);
}

/// The take-over marker text asks for the closer look and keeps the half-done offer.
#[test]
fn taking_over_marker_asks_for_the_plan_look() {
    let mut looked: bool = false;
    let unfinished: bool =
        older_version_from_marker(InstallMarker::TakingOver, true, true, || -> bool {
            looked = true;
            return true;
        });
    assert!(looked);
    assert!(unfinished);
    let stale: bool =
        older_version_from_marker(InstallMarker::TakingOver, true, true, || -> bool {
            return false;
        });
    assert!(!stale);
}

/// A missing marker still recognizes an older install from its files without reading the plan.
#[test]
fn missing_marker_uses_files_without_a_plan_look() {
    let look = || -> bool { panic!("a missing marker must not read the take-over plan here") };
    assert!(older_version_from_marker(
        InstallMarker::Missing,
        true,
        false,
        look
    ));
    assert!(older_version_from_marker(
        InstallMarker::Missing,
        false,
        true,
        look
    ));
    assert!(!older_version_from_marker(
        InstallMarker::Missing,
        false,
        false,
        look
    ));
}

/// Another marker text is ignored by this check and starts no plan program.
#[test]
fn other_marker_never_starts_a_program() {
    let older: bool = older_version_from_marker(InstallMarker::Other, true, true, || -> bool {
        panic!("an unknown marker text must not read the take-over plan")
    });
    assert!(!older);
}
