//! What:
//!     Offering setup when the background service cannot do its work,
//!     asking once,
//!     and reporting what holds after it ran.
//! Why:
//!     Setup is no command of its own:
//!     every command offers it when needed,
//!     and bare wfwc offers repairs after its list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function offerSetup(env: Environment, state: SetupState, reason: string, yes: boolean): SetupOffer
//! ```

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::environment::{
    Environment,
    SetupOutcome,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::output::{
    ask_question,
    confirm_screen,
    show_screen,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::setup_plan::{
    SetupState,
    older_version_installed,
    plan_setup,
};
/// What:
///     `crate::setup_plan::{ has_takeover_step, takeover_plan_in_steps }` read the confirmed take-over step.
/// Why:
///     Setup knows from the steps whether the person saw a take-over plan and how the run ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasTakeoverStep, takeoverPlanInSteps } from './setup_plan.ts';
/// ```
use crate::setup_plan::{
    has_takeover_step,
    takeover_plan_in_steps,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::WindowsPath;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::screen::{
    OlderTakeover,
    SetupHolds,
    SetupPlan,
    SetupStep,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::screen::{
    Screen,
    firewall_needs_a_terminal_screen,
    setup_declined_again_screen,
    setup_failed_screen,
    setup_holds_screen,
    setup_needs_administrator_screen,
    setup_nonterminal_screen,
    setup_offer_screen,
    switch_firewall_confirmation_screen,
    takeover_declined_screen,
    takeover_done_screen,
    takeover_interrupted_screen,
    takeover_plan_changed_screen,
    takeover_put_back_done_screen,
    takeover_run_failed_screen,
    takeover_service_changed_screen,
    takeover_unknown_ending_screen,
};

/// What:
///     `SetupOffer` is what offering setup ended in.
/// Why:
///     A command goes on after successful setup and stops after a decline or failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetupOffer {
    /// Setup finished and the command goes on.
    Continue,
    /// The command ends with this exit code.
    Exit {
        /// The exit code the command ends with.
        code: i32,
    },
}

/// What:
///     `all_hold` says whether every setup item holds after setup ran.
/// Why:
///     Setup counts as done only when every item holds or policy keeps the firewall off.
pub fn all_hold(holds: &SetupHolds) -> bool {
    return holds.programs_present
        && holds.service_installed
        && holds.service_running
        && holds.recording
        && holds.on_path
        && (holds.firewall_on || holds.firewall_kept_off_by_policy);
}

/// What:
///     `service_setup_reason` says why setup is offered first,
///     or nothing when the service works.
/// Why:
///     Missing,
///     stopped,
///     older or newer background parts stop every command before it can do its work.
pub fn service_setup_reason(state: &SetupState) -> Option<&'static str> {
    if older_version_installed(state) {
        return Some("An older version of wfwc is installed on this PC.");
    }
    if !state.service_installed {
        return Some("The background part of wfwc is not installed yet.");
    }
    if !state.service_running {
        return Some("The background part of wfwc is not running.");
    }
    if !state.programs_present {
        return Some("This is a newer wfwc than the one installed.");
    }
    return None;
}

/// What:
///     `has_other_missing` says whether something besides the service is missing while it works.
/// Why:
///     Every command says that first and only bare wfwc offers to mend it.
pub fn has_other_missing(state: &SetupState) -> bool {
    return !state.recording
        || !state.on_path
        || state.firewall_off
        || state.firewall_kept_off_by_policy
        || !state.install_entry_present;
}

/// What:
///     `has_firewall_step` says whether switching on Windows Firewall is among the steps.
/// Why:
///     That one step is never done without its own question,
///     so setting up and taking over both look for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasFirewallStep(steps: SetupStep[]): boolean
/// ```
pub(crate) fn has_firewall_step(steps: &[SetupStep]) -> bool {
    return steps
        .iter()
        .any(|step| return matches!(step, SetupStep::SwitchOnFirewall));
}

/// What:
///     `steps_without_firewall` copies the steps without switching on Windows Firewall.
/// Why:
///     Without a terminal nobody can be asked about the firewall,
///     so `--yes` leaves it as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepsWithoutFirewall(steps: SetupStep[]): SetupStep[]
/// ```
pub(crate) fn steps_without_firewall(steps: &[SetupStep]) -> Vec<SetupStep> {
    let mut kept: Vec<SetupStep> = steps.to_vec();
    kept.retain(|step| return !matches!(step, SetupStep::SwitchOnFirewall));
    return kept;
}

/// What:
///     `steps_after_firewall_question` asks about switching on Windows Firewall and drops that step after a no.
/// Why:
///     Switching the firewall on reaches further than anything else setup does,
///     so a yes to the list of steps is not yet a yes to it.
///     When it is the only step,
///     the first question was already about nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepsAfterFirewallQuestion(env: Environment, steps: SetupStep[]): SetupStep[]
/// ```
pub(crate) fn steps_after_firewall_question(
    env: &mut dyn Environment,
    steps: &[SetupStep],
) -> Vec<SetupStep> {
    if !has_firewall_step(steps) || steps.len() == 1 {
        return steps.to_vec();
    }
    let firewall_screen: Screen = switch_firewall_confirmation_screen();
    let meaning = ask_question(env, &firewall_screen);
    if meaning == wfwc_rule_core::screen::AnswerMeaning::Confirm {
        return steps.to_vec();
    }
    return steps_without_firewall(steps);
}

/// What:
///     `offer_setup` shows the reason and steps,
///     asks once,
///     asks about the firewall separately and performs setup.
/// Why:
///     A first run from Downloads,
///     a repair and a newer program all reach the service through this one offer.
pub fn offer_setup(
    env: &mut dyn Environment,
    state: &SetupState,
    reason: &str,
    yes: bool,
) -> SetupOffer {
    if older_version_installed(state) {
        return crate::cmd_takeover::offer_takeover(env, state, yes);
    }
    let folder: WindowsPath = env.install_folder();
    let plan: SetupPlan = plan_setup(state, &folder);
    if plan.steps.is_empty() {
        return SetupOffer::Continue;
    }
    let has_firewall: bool = has_firewall_step(plan.steps.as_slice());
    if !env.is_terminal() {
        let offer: Screen = setup_offer_screen(reason, &plan);
        show_screen(env, &offer);
        if !yes {
            let note: Screen = setup_nonterminal_screen(has_firewall);
            show_screen(env, &note);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        if has_firewall {
            let note: Screen = firewall_needs_a_terminal_screen();
            show_screen(env, &note);
        }
        let steps: Vec<SetupStep> = steps_without_firewall(plan.steps.as_slice());
        return perform_and_report(env, steps.as_slice());
    }
    let offer: Screen = setup_offer_screen(reason, &plan);
    if !confirm_screen(env, &offer, yes) {
        let screen: Screen = setup_declined_again_screen();
        show_screen(env, &screen);
        return SetupOffer::Exit {
            code: 1,
        };
    }
    let steps: Vec<SetupStep> = steps_after_firewall_question(env, plan.steps.as_slice());
    if !env.is_elevated() {
        let screen: Screen = setup_needs_administrator_screen();
        show_screen(env, &screen);
    }
    return perform_and_report(env, steps.as_slice());
}

/// What:
///     `perform_and_report` runs the confirmed steps and shows what holds.
/// Why:
///     Failed or partial setup stops with code 1 and shows Windows' message or what does not hold.
pub(crate) fn perform_and_report(
    env: &mut dyn Environment,
    steps: &[SetupStep],
) -> SetupOffer {
    // `takeover_plan_in_steps` keeps the plan the person saw when the steps include the take-over.
    let takeover_plan: Option<OlderTakeover> = takeover_plan_in_steps(steps).cloned();
    // `has_takeover_step` says whether progress and take-over end screens belong to this run.
    let has_takeover: bool = has_takeover_step(steps);
    let performed: SetupOutcome = env.perform_setup(steps);
    // `match` turns each raised outcome into the screen the person reads next.
    let holds: SetupHolds = match performed {
        SetupOutcome::Done(value) => value,
        SetupOutcome::PermissionDenied => {
            let screen: Screen = wfwc_rule_core::screen::permission_denied_screen();
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::Failed(message) => {
            let details: Vec<String> = message
                .lines()
                .map(|line| return line.to_string())
                .collect();
            let screen: Screen = setup_failed_screen(details.as_slice());
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverPlanChanged => {
            let screen: Screen = takeover_plan_changed_screen();
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverServiceChanged => {
            let screen: Screen = takeover_service_changed_screen();
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverInterrupted => {
            let screen: Screen = takeover_interrupted_screen();
            show_screen(env, &screen);
            env.finish_setup();
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverDeclined => {
            let screen: Screen = takeover_declined_screen();
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverUnknownEnding {
            older,
        } => {
            let screen: Screen = takeover_unknown_ending_screen(older);
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverPutBack {
            older,
        } => {
            let screen: Screen = takeover_put_back_done_screen(older);
            show_screen(env, &screen);
            return SetupOffer::Continue;
        }
        SetupOutcome::TakeoverFailed {
            report,
        } => {
            let screen: Screen = takeover_run_failed_screen(&report);
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
    };
    let holds_screen: Screen = setup_holds_screen(&holds);
    show_screen(env, &holds_screen);
    if has_takeover && let Some(plan) = takeover_plan.as_ref() {
        let done_screen: Screen = takeover_done_screen(plan);
        show_screen(env, &done_screen);
    }
    if all_hold(&holds) {
        let blank: Screen = wfwc_rule_core::screen::blank_line_screen();
        show_screen(env, &blank);
        return SetupOffer::Continue;
    }
    env.finish_setup();
    return SetupOffer::Exit {
        code: 1,
    };
}
