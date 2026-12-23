//! Controls for the marker cuts around a take-over and the healthy no-look promise.

use wfwc_rule_core::InstallMarker;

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
