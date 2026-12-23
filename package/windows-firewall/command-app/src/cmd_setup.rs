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
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::WindowsPath;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::screen::{
    Screen,
    setup_declined_again_screen,
    setup_failed_screen,
    setup_holds_screen,
    setup_needs_administrator_screen,
    setup_nonterminal_screen,
    setup_offer_screen,
    setup_older_version_screen,
    switch_firewall_confirmation_screen,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::screen::{
    SetupHolds,
    SetupPlan,
    SetupStep,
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
        || state.firewall_kept_off_by_policy;
}

/// What:
///     `show_older_version` shows the older-version screen and changes nothing.
/// Why:
///     The old fixture screen remains for callers that only need the refusal wording.
pub fn show_older_version(env: &mut dyn Environment) -> i32 {
    let screen: Screen = setup_older_version_screen();
    show_screen(env, &screen);
    return 1;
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
    let has_firewall: bool = plan
        .steps
        .iter()
        .any(|step| return matches!(step, SetupStep::SwitchOnFirewall));
    if !env.is_terminal() {
        let offer: Screen = setup_offer_screen(reason, &plan);
        show_screen(env, &offer);
        let note: Screen = setup_nonterminal_screen(has_firewall);
        show_screen(env, &note);
        if !yes {
            return SetupOffer::Exit {
                code: 1,
            };
        }
        let mut steps: Vec<SetupStep> = plan.steps.clone();
        steps.retain(|step| return !matches!(step, SetupStep::SwitchOnFirewall));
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
    let mut steps: Vec<SetupStep> = plan.steps.clone();
    let only_firewall: bool = has_firewall && steps.len() == 1;
    if has_firewall && !only_firewall {
        let firewall_screen: Screen = switch_firewall_confirmation_screen();
        let meaning = ask_question(env, &firewall_screen);
        if meaning != wfwc_rule_core::screen::AnswerMeaning::Confirm {
            steps.retain(|step| return !matches!(step, SetupStep::SwitchOnFirewall));
        }
    }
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
    // `Vec::new()` is not needed; a loop records whether one confirmed step is the takeover.
    let mut has_takeover: bool = false;
    for step in steps {
        if matches!(step, SetupStep::TakeOverOlder { .. }) {
            has_takeover = true;
        }
    }
    let performed: SetupOutcome = env.perform_setup(steps);
    if has_takeover {
        // What:
        //     The confirmed takeover step is not carried out by this build yet.
        // Why:
        //     Carrying it out is the next piece;
        //     this one branch is the place to replace with the real step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // env.finishSetup();
        // showScreen(env, takeoverNotBuiltScreen());
        // return { kind: 'exit', code: 1 };
        // ```
        env.finish_setup();
        let screen: Screen = wfwc_rule_core::screen::takeover_not_built_screen();
        show_screen(env, &screen);
        return SetupOffer::Exit {
            code: 1,
        };
    }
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
    };
    let holds_screen: Screen = setup_holds_screen(&holds);
    show_screen(env, &holds_screen);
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
