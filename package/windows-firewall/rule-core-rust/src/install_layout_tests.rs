//! Controls for classifying the install marker that tells setup which version owns the folder.

/// What:
///     `crate::install_layout` holds the marker text constants,
///     the `InstallMarker` states,
///     `classify_install_marker` and `install_marker_leads_to_plan`.
/// Why:
///     The control checks that each marker text becomes its own state
///     and that only the take-over text leads to reading the plan again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { INSTALL_LAYOUT_MARKER_TEXT, INSTALL_LAYOUT_TAKEOVER_TEXT, InstallMarker,
///   classifyInstallMarker, installMarkerLeadsToPlan } from './install_layout.ts';
/// ```
use crate::install_layout::{
    INSTALL_LAYOUT_MARKER_TEXT,
    INSTALL_LAYOUT_TAKEOVER_TEXT,
    InstallMarker,
    classify_install_marker,
    install_marker_leads_to_plan,
};

/// Each marker text becomes its own state and only the take-over text asks for a plan look.
#[test]
fn marker_texts_classify_and_only_takeover_leads_to_plan() {
    assert_eq!(classify_install_marker(None), InstallMarker::Missing);
    assert_eq!(
        classify_install_marker(Some(INSTALL_LAYOUT_MARKER_TEXT)),
        InstallMarker::Final
    );
    assert_eq!(
        classify_install_marker(Some(INSTALL_LAYOUT_TAKEOVER_TEXT)),
        InstallMarker::TakingOver
    );
    assert_eq!(
        classify_install_marker(Some("something else")),
        InstallMarker::Other
    );
    assert_eq!(classify_install_marker(Some("")), InstallMarker::Other);
    assert!(!install_marker_leads_to_plan(InstallMarker::Missing));
    assert!(!install_marker_leads_to_plan(InstallMarker::Final));
    assert!(install_marker_leads_to_plan(InstallMarker::TakingOver));
    assert!(!install_marker_leads_to_plan(InstallMarker::Other));
    assert_ne!(INSTALL_LAYOUT_MARKER_TEXT, INSTALL_LAYOUT_TAKEOVER_TEXT);
}
