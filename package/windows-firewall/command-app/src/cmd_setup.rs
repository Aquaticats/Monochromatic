//! What:
//!     `wfwc setup`:
//!     saying what is wrong,
//!     asking once,
//!     repairing it and saying what holds at the end.
//! Why:
//!     A new PC becomes ready with one command,
//!     and an older wfwc is recognized and left alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runSetup(env: Environment, yes: boolean): number
//! ```

/// What:
///     `crate::environment::Environment` is the machine access setup works through.
/// Why:
///     Setup observes,
///     plans and repairs through one trait that Linux tests fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    SetupOutcome,
};
/// What:
///     `crate::output::{ confirm_screen, show_screen }` print and ask through the environment.
/// Why:
///     Setup asks once and shows its plan and outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmScreen, showScreen } from './output.ts';
/// ```
use crate::output::{
    confirm_screen,
    show_screen,
};
/// What:
///     `crate::setup_plan::{ SetupState, older_version_installed, plan_setup }` decides the steps.
/// Why:
///     Setup changes nothing about an older version and repairs only what is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState, olderVersionInstalled, planSetup } from './setup_plan.ts';
/// ```
use crate::setup_plan::{
    SetupState,
    older_version_installed,
    plan_setup,
};
/// What:
///     `wfwc_rule_core::{ SetupHolds, SetupPlan, SetupStep, WindowsPath }` are the setup values.
/// Why:
///     The pure planner and the screen builders take these shared values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds, SetupPlan, SetupStep, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_rule_core::screen::{ Screen, change_failed_screen, permission_window_screen,
///     setup_holds_screen, setup_older_version_screen, setup_plan_screen }` are the setup screens.
/// Why:
///     Every word of setup comes from the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen, ... } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    Screen,
    change_failed_screen,
    firewall_kept_off_screen,
    permission_window_screen,
    setup_holds_screen,
    setup_older_version_screen,
    setup_plan_screen,
    switch_firewall_confirmation_screen,
};
/// What:
///     This import brings the names below into this file.
/// Why:
///     The file uses those names directly.
use wfwc_rule_core::screen::{
    SetupHolds,
    SetupPlan,
    SetupStep,
};

/// What:
///     `all_hold` says whether every setup item holds after setup ran.
/// Why:
///     Setup exits 0 only when every item holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allHold(holds: SetupHolds): boolean
/// ```
fn all_hold(holds: &SetupHolds) -> bool {
    return holds.programs_present
        && holds.service_installed
        && holds.service_running
        && holds.recording
        && holds.on_path
        && (holds.firewall_on || holds.firewall_kept_off_by_policy);
}

/// What:
///     `run_setup` inspects the PC,
///     shows the plan,
///     asks once and runs the raised setup,
///     then says what holds.
/// Why:
///     Setup repairs each wrong item and never claims an item that did not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSetup(env: Environment, yes: boolean): number
/// ```
pub fn run_setup(
    env: &mut dyn Environment,
    yes: bool,
) -> i32 {
    let inspected: Result<SetupState, String> = env.inspect_setup();
    let state: SetupState = match inspected {
        Ok(value) => value,
        Err(message) => {
            let screen: Screen = change_failed_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
    };
    if older_version_installed(&state) {
        let screen: Screen = setup_older_version_screen();
        show_screen(env, &screen);
        return 1;
    }
    if state.firewall_off && state.firewall_kept_off_by_policy {
        let policy: Screen = firewall_kept_off_screen();
        show_screen(env, &policy);
    }
    let folder: WindowsPath = env.install_folder();
    let plan: SetupPlan = plan_setup(&state, &folder);
    let plan_screen: Screen = setup_plan_screen(&plan);
    if plan.steps.is_empty() {
        show_screen(env, &plan_screen);
        return 0;
    }
    if !confirm_screen(env, &plan_screen, yes) {
        return 1;
    }
    let mut steps: Vec<SetupStep> = plan.steps.clone();
    if steps
        .iter()
        .any(|step| return matches!(step, SetupStep::SwitchOnFirewall))
    {
        let firewall_screen: Screen = switch_firewall_confirmation_screen();
        if confirm_screen(env, &firewall_screen, yes) {
            // The firewall step stays in the list.
        } else {
            steps.retain(|step| return !matches!(step, SetupStep::SwitchOnFirewall));
            if steps.is_empty() {
                return 0;
            }
        }
    }
    if !env.is_elevated() {
        let permission: Screen = permission_window_screen();
        show_screen(env, &permission);
    }
    let performed: SetupOutcome = env.perform_setup(steps.as_slice());
    let holds: SetupHolds = match performed {
        SetupOutcome::Done(value) => value,
        SetupOutcome::PermissionDenied => {
            let screen: Screen = wfwc_rule_core::screen::permission_denied_screen();
            show_screen(env, &screen);
            return 1;
        }
        SetupOutcome::Failed(message) => {
            let screen: Screen = change_failed_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
    };
    let holds_screen: Screen = setup_holds_screen(&holds);
    show_screen(env, &holds_screen);
    if all_hold(&holds) {
        return 0;
    }
    return 1;
}
