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
///     `wfwc_rule_core::{ SetupPlan, SetupStep }` are the setup steps the screen lists.
/// Why:
///     The planner returns the shared setup plan value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupPlan, SetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    SetupPlan,
    SetupStep,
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
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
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
///   return { steps };
/// }
/// ```
pub fn plan_takeover_setup(
    state: &SetupState,
    folder: &wfwc_rule_core::WindowsPath,
    seen: wfwc_rule_core::screen::OlderTakeover,
) -> SetupPlan {
    // `Vec::new()` starts the plan with the takeover step and adds only other wrong items.
    let mut steps: Vec<SetupStep> = Vec::from([SetupStep::TakeOverOlder {
        plan: seen,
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
    return SetupPlan {
        steps,
    };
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
    // `SetupPlan { steps }` wraps the ordered steps as the value the screen lists.
    return SetupPlan {
        steps,
    };
}
