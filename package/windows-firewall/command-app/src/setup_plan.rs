//! What:
//!     What setup found on this PC and which steps it still has to do.
//! Why:
//!     Setup recognizes an older version and changes nothing about it,
//!     and only plans the items that are wrong.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SetupState = { ... };
//! export function planSetup(state: SetupState, folder: WindowsPath): SetupPlan;
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` carry the observed setup facts as plain values.
/// Why:
///     The raised part reports what it found back as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `wfwc_rule_core::screen::{ OlderTakeover, SetupPlan, SetupStep }` are the setup steps the screen lists.
/// Why:
///     The planner carries the seen take-over plan and the service fingerprint in its step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, SetupPlan, SetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    SetupPlan,
    SetupStep,
};
/// What:
///     `wfwc_rule_core::{ FileFingerprint, InstallMarker }` are the checked bytes of a service
///     program and the marker text left in the install folder.
/// Why:
///     The planner packs the service fingerprint into the take-over step and reads the marker
///     to decide whether an older wfwc is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, InstallMarker } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    FileFingerprint,
    InstallMarker,
};

/// What:
///     `SetupState` is what setup observed before doing anything:
///     which parts exist,
///     which are wrong,
///     and whether an older wfwc is installed.
/// Why:
///     The pure planner decides the steps from these plain facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupState = {
///   older_version: boolean; programs_present: boolean; service_installed: boolean;
///   service_running: boolean; recording: boolean; on_path: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SetupState {
    /// Whether another version of wfwc is installed,
    /// which setup leaves alone.
    pub older_version: bool,
    /// Whether both programs are already in the install folder with the right bytes.
    pub programs_present: bool,
    /// Whether the background service is installed.
    pub service_installed: bool,
    /// Whether the background service is running.
    pub service_running: bool,
    /// Whether Windows records refused connections.
    pub recording: bool,
    /// Whether the install folder is on the machine PATH.
    pub on_path: bool,
    /// Whether Windows Firewall is off for a network this PC is on.
    pub firewall_off: bool,
    /// Whether a policy of whoever manages this PC keeps the firewall off.
    pub firewall_kept_off_by_policy: bool,
    /// Whether wfwc is listed in Installed apps in Windows settings.
    #[serde(default = "entry_present_by_default")]
    pub install_entry_present: bool,
    /// Whether the install marker still says a take-over is in progress.
    #[serde(default)]
    pub marker_taking_over: bool,
}

/// What:
///     `entry_present_by_default` treats an unmentioned entry as present for older data.
/// Why:
///     Older saved setup states have no such field and should not ask for a repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryPresentByDefault(): boolean { return true; }
/// ```
fn entry_present_by_default() -> bool {
    return true;
}

/// What:
///     `Default` builds the state of a PC without wfwc.
/// Why:
///     A test names only the parts its case is about,
///     and nothing else counts as set up by accident.
impl Default for SetupState {
    /// Nothing is there yet.
    /// Only the Installed apps entry counts as present,
    /// so that a test about another part is not answered with an offer to add it.
    fn default() -> Self {
        return Self {
            older_version: false,
            programs_present: false,
            service_installed: false,
            service_running: false,
            recording: false,
            on_path: false,
            firewall_off: false,
            firewall_kept_off_by_policy: false,
            install_entry_present: true,
            marker_taking_over: false,
        };
    }
}

/// What:
///     `older_version_from_marker` decides whether setup met an older version from the marker and files.
/// Why:
///     Only the take-over marker text may start the service program for a closer look;
///     a healthy install never starts a second program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function olderVersionFromMarker(marker: InstallMarker, anyFile: boolean, serviceInstalled: boolean, planUnfinished: () => boolean): boolean {
///   if (marker === 'final') return false;
///   if (marker === 'taking_over') return planUnfinished();
///   if (marker === 'missing') return anyFile || serviceInstalled;
///   return false;
/// }
/// ```
pub fn older_version_from_marker(
    marker: InstallMarker,
    any_file: bool,
    service_installed: bool,
) -> bool {
    // `match` reads the marker state: the take-over marker alone names an unfinished take-over.
    return match marker {
        InstallMarker::Final => false,
        InstallMarker::TakingOver => true,
        InstallMarker::Missing | InstallMarker::Other => any_file || service_installed,
    };
}

/// What:
///     `setup_marker_text` says what ordinary setup writes into the install marker.
/// Why:
///     Setup must never write the final marker while the record still says a take-over is unfinished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupMarkerText(existing: InstallMarker): string | undefined {
///   return existing === 'taking_over' ? undefined : 'design-g';
/// }
/// ```
pub fn setup_marker_text(existing: InstallMarker) -> Option<&'static str> {
    if existing == InstallMarker::TakingOver {
        // `None` leaves the take-over marker so the next run still finishes the take-over.
        return None;
    }
    return Some(wfwc_rule_core::INSTALL_LAYOUT_MARKER_TEXT);
}

/// What:
///     `older_version_installed` says whether setup met another version of wfwc.
/// Why:
///     Taking over the older version is not part of this build,
///     so setup stops before planning any step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function olderVersionInstalled(state: SetupState): boolean { return state.older_version; }
/// ```
pub fn older_version_installed(state: &SetupState) -> bool {
    return state.older_version;
}

/// What:
///     `plan_takeover_setup` plans taking the older version's place first,
///     then the setup repairs still wrong beside it.
/// Why:
///     The offer screen lists those steps and the confirmed plan carries the numbers the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planTakeoverSetup(state: SetupState, folder: WindowsPath, seen: OlderTakeover): SetupPlan {
///   const steps = [{ kind: 'take_over_older', plan: seen }];
///   if (state.firewall_off && !state.firewall_kept_off_by_policy) steps.push({ kind: 'switch_on_firewall' });
///   if (!state.recording) steps.push({ kind: 'switch_on_recording' });
///   if (!state.on_path) steps.push({ kind: 'put_on_path', folder });
///   if (!state.install_entry_present) steps.push({ kind: 'register_installed_app' });
///   return { steps };
/// }
/// ```
pub fn plan_takeover_setup(
    state: &SetupState,
    folder: &wfwc_rule_core::WindowsPath,
    seen: OlderTakeover,
    service_fingerprint: FileFingerprint,
) -> SetupPlan {
    if seen.rolling_back {
        // `SetupStep::PutOlderBack` is the only step;
        // the ordinary offer plans any repairs after the older version is back.
        return SetupPlan {
            steps: Vec::from([SetupStep::PutOlderBack {
                plan: seen,
                service_fingerprint,
            }]),
        };
    }
    // `Vec::from` starts the plan with the take-over step carrying the seen plan and checked service bytes.
    let mut steps: Vec<SetupStep> = Vec::from([SetupStep::TakeOverOlder {
        plan: seen,
        service_fingerprint,
    }]);
    if state.firewall_off && !state.firewall_kept_off_by_policy {
        steps.push(SetupStep::SwitchOnFirewall);
    }
    if !state.recording {
        steps.push(SetupStep::SwitchOnRecording);
    }
    if !state.on_path {
        steps.push(SetupStep::PutOnPath {
            folder: folder.clone(),
        });
    }
    if !state.install_entry_present {
        steps.push(SetupStep::RegisterInstalledApp);
    }
    return SetupPlan {
        steps,
    };
}

/// What:
///     `has_takeover_step` says whether the confirmed steps include taking over an older wfwc or putting it back.
/// Why:
///     Setup decides from this whether to draw progress lines and how to read the ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasTakeoverStep(steps: SetupStep[]): boolean {
///   return steps.some((s) => s.kind === 'take_over_older' || s.kind === 'put_older_back');
/// }
/// ```
pub(crate) fn has_takeover_step(steps: &[SetupStep]) -> bool {
    return steps.iter().any(|step| {
        return matches!(
            step,
            SetupStep::TakeOverOlder { .. } | SetupStep::PutOlderBack { .. }
        );
    });
}

/// What:
///     `is_first_setup` says whether the confirmed steps put the programs in place for the first time,
///     on a PC without `wfwc` or in the place of an older one.
/// Why:
///     Only then the long end screen with every item that holds is shown.
///     After taking over it would otherwise begin with one of the small steps at the end,
///     and the person would look for what became of the big one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFirstSetup(steps: SetupStep[]): boolean {
///   return steps.some(step => step.kind === 'put_programs' || step.kind === 'take_over_older');
/// }
/// ```
pub(crate) fn is_first_setup(steps: &[SetupStep]) -> bool {
    return steps.iter().any(|step| {
        return matches!(
            step,
            SetupStep::PutPrograms { .. } | SetupStep::TakeOverOlder { .. }
        );
    });
}

/// What:
///     `recording_state_from_observations` picks the first known recording state,
///     from Windows,
///     then the service,
///     then the saved state.
/// Why:
///     A stopped service cannot report its saved flag,
///     and the non-elevated prompt may not read Windows' audit policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordingStateFromObservations(observed: boolean | undefined, service: boolean | undefined, saved: boolean | undefined): boolean { ... }
/// ```
#[cfg(any(windows, test))]
pub(crate) fn recording_state_from_observations(
    observed: Option<bool>,
    service: Option<bool>,
    saved: Option<bool>,
) -> bool {
    // `or` takes the first present option and `unwrap_or(false)` treats all absence as off.
    return observed.or(service).or(saved).unwrap_or(false);
}

/// What:
///     `takeover_plan_in_steps` borrows the plan the person saw when the steps include a take-over.
/// Why:
///     The done screen reads the kept and left-alone counts from that one plan value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPlanInSteps(steps: SetupStep[]): OlderTakeover | undefined { ... }
/// ```
pub(crate) fn takeover_plan_in_steps(steps: &[SetupStep]) -> Option<&OlderTakeover> {
    for step in steps {
        if let SetupStep::TakeOverOlder {
            plan,
            ..
        }
        | SetupStep::PutOlderBack {
            plan,
            ..
        } = step
        {
            return Some(plan);
        }
    }
    return None;
}

/// What:
///     `takeover_putting_back_in_steps` says whether the take-over step puts the older version back.
/// Why:
///     Progress and raised handling name the put-back from the plan's own field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPuttingBackInSteps(steps: SetupStep[]): boolean {
///   const plan = takeoverPlanInSteps(steps);
///   return plan !== undefined && plan.rolling_back;
/// }
/// ```
pub fn takeover_putting_back_in_steps(steps: &[SetupStep]) -> bool {
    return match takeover_plan_in_steps(steps) {
        Some(plan) => plan.rolling_back,
        None => false,
    };
}

/// What:
///     `takeover_fingerprint_in_steps` borrows the service bytes the take-over step carries.
/// Why:
///     The console sends them as the one resource the raised part checks before starting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverFingerprintInSteps(steps: SetupStep[]): FileFingerprint | undefined { ... }
/// ```
pub fn takeover_fingerprint_in_steps(steps: &[SetupStep]) -> Option<&FileFingerprint> {
    for step in steps {
        if let SetupStep::TakeOverOlder {
            service_fingerprint,
            ..
        }
        | SetupStep::PutOlderBack {
            service_fingerprint,
            ..
        } = step
        {
            return Some(service_fingerprint);
        }
    }
    return None;
}

/// What:
///     `plan_setup` turns the observed setup state into the ordered steps still needed.
/// Why:
///     Setup lists and runs only the repairs that are wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planSetup(state: SetupState, folder: WindowsPath): SetupPlan {
///   const steps = [];
///   if (!state.programs_present) steps.push({ kind: 'put_programs', folder });
///   if (!state.service_installed) steps.push({ kind: 'install_service' });
///   if (!state.service_running) steps.push({ kind: 'start_service' });
///   if (!state.recording) steps.push({ kind: 'switch_on_recording' });
///   if (!state.on_path) steps.push({ kind: 'put_on_path', folder });
///   return { steps };
/// }
/// ```
pub fn plan_setup(
    state: &SetupState,
    folder: &wfwc_rule_core::WindowsPath,
) -> SetupPlan {
    // `Vec::new()` starts the list of needed steps empty.
    let mut steps: Vec<SetupStep> = Vec::new();
    if state.firewall_off && !state.firewall_kept_off_by_policy {
        steps.push(SetupStep::SwitchOnFirewall);
    }
    if !state.programs_present {
        if state.service_installed {
            steps.push(SetupStep::ReplacePrograms {
                folder: folder.clone(),
            });
        } else {
            steps.push(SetupStep::PutPrograms {
                folder: folder.clone(),
            });
        }
    }
    if !state.service_installed {
        steps.push(SetupStep::InstallService);
    }
    if !state.service_running {
        steps.push(SetupStep::StartService);
    }
    if !state.recording {
        steps.push(SetupStep::SwitchOnRecording);
    }
    if !state.on_path {
        steps.push(SetupStep::PutOnPath {
            folder: folder.clone(),
        });
    }
    if !state.install_entry_present {
        steps.push(SetupStep::RegisterInstalledApp);
    }
    // `SetupPlan { steps }` wraps the ordered steps as the value the screen lists.
    return SetupPlan {
        steps,
    };
}

/// What:
///     `mod tests` declares the sidecar setup marker decision controls.
/// Why:
///     Marker cuts and the no-look healthy case are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `setup_plan_tests.rs` beside `setup_plan.rs`.
/// ```
#[cfg(test)]
#[path = "setup_plan_tests.rs"]
mod tests;
