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
use wfwc_rule_core::screen::OlderTakeover;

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
use crate::setup_plan::{
    older_version_from_marker,
    plan_takeover_setup,
    setup_marker_text,
    takeover_plan_in_steps,
};
use crate::takeover_plan::{
    TakeoverPlan,
    takeover_plan_needs_offer,
};

/// A healthy final marker never starts the plan program,
/// even if a record were unfinished.
#[test]
fn healthy_final_marker_never_starts_a_second_program() {
    let older: bool = older_version_from_marker(InstallMarker::Final, true, true);
    assert!(!older);
}

/// The take-over marker text asks for the closer look and keeps the half-done offer.
#[test]
fn taking_over_marker_asks_for_the_plan_look() {
    assert!(older_version_from_marker(
        InstallMarker::TakingOver,
        true,
        true
    ));
    assert!(older_version_from_marker(
        InstallMarker::TakingOver,
        false,
        false
    ));
}

/// A missing marker still recognizes an older install from its files without reading the plan.
#[test]
fn missing_marker_uses_files_without_a_plan_look() {
    assert!(older_version_from_marker(
        InstallMarker::Missing,
        true,
        false
    ));
    assert!(older_version_from_marker(
        InstallMarker::Missing,
        false,
        true
    ));
    assert!(!older_version_from_marker(
        InstallMarker::Missing,
        false,
        false
    ));
}

/// Another marker text still leaves a foreign install alone without starting a plan program.
#[test]
fn other_marker_never_starts_a_program() {
    let older: bool = older_version_from_marker(InstallMarker::Other, true, false);
    assert!(older);
    let older_service: bool = older_version_from_marker(InstallMarker::Other, false, true);
    assert!(older_service);
    let empty: bool = older_version_from_marker(InstallMarker::Other, false, false);
    assert!(!empty);
}

/// The plan's own unfinished and putting-back fields both need the offer.
#[test]
fn plan_fields_decide_whether_an_offer_is_needed() {
    for unfinished in [false, true] {
        for rolling_back in [false, true] {
            let plan: TakeoverPlan = TakeoverPlan {
                unfinished,
                rolling_back,
                ..TakeoverPlan::default()
            };
            assert_eq!(
                takeover_plan_needs_offer(&plan),
                unfinished || rolling_back,
                "unfinished {unfinished}, rolling_back {rolling_back}"
            );
        }
    }
}

/// Putting the older version back plans only that step even when repairs are due.
#[test]
fn putting_back_plans_only_the_put_back_step() {
    let seen: OlderTakeover = OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        rolling_back: true,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,

        plan_unknown: false,
    };
    let state: crate::setup_plan::SetupState = crate::setup_plan::SetupState {
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: true,
        install_entry_present: false,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    };
    let folder = wfwc_rule_core::WindowsPath::new(r"C:\Program Files\wfwc");
    let plan = plan_takeover_setup(
        &state,
        &folder,
        seen,
        wfwc_rule_core::FileFingerprint {
            length: 3,
            hash: [9u8; 32],
        },
    );
    assert_eq!(plan.steps.len(), 1);
    assert!(matches!(
        plan.steps[0],
        wfwc_rule_core::screen::SetupStep::PutOlderBack { .. }
    ));
    assert!(takeover_plan_in_steps(&plan.steps).is_some());
}

/// What:
///     `recording_state_from_observations` picks Windows' own answer first,
///     then the service's answer and then the saved state.
/// Why:
///     A stopped service cannot answer,
///     and a stale saved state must not hide the service's fresh answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(recordingStateFromObservations(false, true, true) === false);
/// ```
#[test]
fn recording_state_prefers_fresh_answers_over_saved_state() {
    let none: Option<bool> = None;
    assert!(!crate::setup_plan::recording_state_from_observations(
        Some(false),
        Some(true),
        Some(true),
    ));
    assert!(crate::setup_plan::recording_state_from_observations(
        Some(true),
        Some(false),
        Some(false),
    ));
    assert!(!crate::setup_plan::recording_state_from_observations(
        none,
        Some(false),
        Some(true),
    ));
    assert!(crate::setup_plan::recording_state_from_observations(
        none,
        none,
        Some(true),
    ));
    assert!(!crate::setup_plan::recording_state_from_observations(
        none,
        none,
        Some(false),
    ));
    assert!(!crate::setup_plan::recording_state_from_observations(
        none, none, none,
    ));
}

/// What:
///     Only a plan that puts the programs in place counts as first setup.
/// Why:
///     A repair that only starts a service or switches the firewall on reports only what it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(isFirstSetup([{ kind: 'put_programs', folder }]) === true);
/// assert(isFirstSetup([{ kind: 'start_service' }]) === false);
/// ```
#[test]
fn first_setup_is_only_the_plan_that_puts_programs_in() {
    let folder = wfwc_rule_core::WindowsPath::new(r"C:\Program Files\wfwc");
    let first: Vec<wfwc_rule_core::screen::SetupStep> = Vec::from([
        wfwc_rule_core::screen::SetupStep::PutPrograms {
            folder: folder.clone(),
        },
        wfwc_rule_core::screen::SetupStep::InstallService,
    ]);
    let mend: Vec<wfwc_rule_core::screen::SetupStep> =
        Vec::from([wfwc_rule_core::screen::SetupStep::StartService]);
    let replace: Vec<wfwc_rule_core::screen::SetupStep> =
        Vec::from([wfwc_rule_core::screen::SetupStep::ReplacePrograms {
            folder,
        }]);
    assert!(crate::setup_plan::is_first_setup(first.as_slice()));
    assert!(!crate::setup_plan::is_first_setup(mend.as_slice()));
    assert!(!crate::setup_plan::is_first_setup(replace.as_slice()));
}

/// Ordinary setup leaves a take-over marker alone and writes the final marker otherwise.
#[test]
fn ordinary_setup_never_replaces_the_take_over_marker() {
    assert_eq!(setup_marker_text(InstallMarker::TakingOver), None);
    for marker in [
        InstallMarker::Missing,
        InstallMarker::Final,
        InstallMarker::Other,
    ] {
        assert_eq!(
            setup_marker_text(marker),
            Some(wfwc_rule_core::INSTALL_LAYOUT_MARKER_TEXT)
        );
    }
}
