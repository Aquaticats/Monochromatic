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
///     `crate::environment::{ Environment, SetupOutcome }` are the machine boundary and the result
///     of running setup:
///     done,
///     permission denied,
///     failed,
///     or one of the take-over endings.
/// Why:
///     The offer asks the environment,
///     runs the steps through it and maps each outcome to its screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, SetupOutcome } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    SetupOutcome,
};
/// What:
///     `crate::output::{ ask_question, confirm_screen, show_screen }` print screens and read answers
///     through the environment.
/// Why:
///     The offer asks once with the confirmation rule,
///     asks the firewall question separately and prints every outcome screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askQuestion, confirmScreen, showScreen } from './output.ts';
/// ```
use crate::output::{
    ask_question,
    confirm_screen,
    show_screen,
};
/// What:
///     `crate::setup_plan::{ SetupState, is_first_setup, older_version_installed, plan_setup }` are the observed setup facts,
///     the first-setup check,
///     the older-version check and the pure planner.
/// Why:
///     The offer reads the facts from the environment,
///     hands older installs to takeover,
///     turns the remaining problems into steps and picks the matching end screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState, isFirstSetup, olderVersionInstalled, planSetup } from './setup_plan.ts';
/// ```
use crate::setup_plan::{
    SetupState,
    is_first_setup,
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
///     `wfwc_rule_core::WindowsPath` is the shared case-insensitive Windows folder path text.
/// Why:
///     The offer asks the environment where wfwc is installed before planning its steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_rule_core::screen::{ OlderTakeover, SetupHolds, SetupPlan, SetupStep }` are the seen
///     take-over plan,
///     what holds after setup,
///     the planned steps and one step.
/// Why:
///     The offer carries the plan and steps as plain values and checks the holds afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, SetupHolds, SetupPlan, SetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    SetupHolds,
    SetupPlan,
    SetupStep,
};
/// What:
///     `wfwc_rule_core::screen::{ Screen, firewall_needs_a_terminal_screen, setup_declined_again_screen,
///     setup_failed_screen, setup_holds_screen, setup_mend_screen, setup_needs_administrator_screen, setup_nonterminal_screen,
///     setup_offer_screen, switch_firewall_confirmation_screen, takeover_declined_screen, takeover_done_screen,
///     takeover_interrupted_screen, takeover_plan_changed_screen, takeover_run_failed_screen,
///     takeover_service_changed_screen, takeover_unknown_ending_screen }`
///     are every screen the offer can print and the type that holds them.
/// Why:
///     The wording of every question and outcome stays in the shared screen module,
///     so this file prints screens and never writes words of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen, firewallNeedsATerminalScreen, setupDeclinedAgainScreen, setupFailedScreen, setupHoldsScreen, setupMendScreen, setupNeedsAdministratorScreen, setupNonterminalScreen, setupOfferScreen, switchFirewallConfirmationScreen, takeoverDeclinedScreen, takeoverDoneScreen, takeoverInterruptedScreen, takeoverPlanChangedScreen, takeoverRunFailedScreen, takeoverServiceChangedScreen, takeoverUnknownEndingScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    Screen,
    firewall_needs_a_terminal_screen,
    setup_declined_again_screen,
    setup_failed_screen,
    setup_holds_screen,
    setup_mend_screen,
    setup_needs_administrator_screen,
    setup_nonterminal_screen,
    setup_offer_screen,
    switch_firewall_confirmation_screen_for,
    takeover_declined_screen,
    takeover_done_screen,
    takeover_interrupted_screen,
    takeover_plan_changed_screen,
    takeover_put_back_done_screen,
    takeover_put_back_failed_screen,
    takeover_run_failed_screen,
    takeover_service_changed_screen,
    takeover_unknown_ending_screen,
};

/// What:
///     `SetupOffer` is what offering setup ended in.
/// Why:
///     A command goes on after successful setup and stops after a decline or failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupOffer = { kind: 'continue' } | { kind: 'exit'; code: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetupOffer {
    /// Setup finished and the command goes on.
    Continue,
    /// Putting the older version back finished and the take-over offer comes next.
    ContinueAfterPutBack,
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allHold(holds: SetupHolds): boolean { return holds.programsPresent && ...; }
/// ```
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceSetupReason(state: SetupState): string | undefined
/// ```
pub fn service_setup_reason(state: &SetupState) -> Option<&'static str> {
    // `Option<&'static str>` is either `Some(text)` where the text lives for the whole
    // program, or `None`. Each `Some(...)` below names one broken service state.
    // In TS this is `string | undefined`.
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasOtherMissing(state: SetupState): boolean { return !state.recording || ...; }
/// ```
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
    // What:     `steps` is a borrowed slice `&[SetupStep]` (the sibling of the owned `Vec`).
    //           `.iter().any(|step| ...)` runs the closure over the steps and stops at the
    //           first match; `matches!` tests the enum variant without destructuring it.
    // Why:      Every caller asks only whether switching on the firewall is one of the steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return steps.some(step => step.kind === 'SwitchOnFirewall');
    // ```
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
    // `.to_vec()` copies the borrowed slice into a new owned growable `Vec`,
    // and `.retain(...)` keeps only the steps whose closure returns true.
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
        // Nothing to ask about, or the single step was already the question.
        return steps.to_vec();
    }
    let report = env.firewall_report().unwrap_or_default();
    let networks: String = if report.all_networks_off {
        String::new()
    } else if report.off_networks.is_empty() {
        "a network this PC is on".to_string()
    } else {
        report.off_networks.join(", ")
    };
    let firewall_screen: Screen = switch_firewall_confirmation_screen_for(networks.as_str());
    let meaning = ask_question(env, &firewall_screen);
    // Equality on the answer meaning: only `Confirm` keeps the firewall step.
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerSetup(env: Environment, state: SetupState, reason: string, yes: boolean): SetupOffer
/// ```
pub fn offer_setup(
    env: &mut dyn Environment,
    state: &SetupState,
    reason: &str,
    yes: bool,
) -> SetupOffer {
    if older_version_installed(state) {
        // An older wfwc has its own take-over offer instead of ordinary setup.
        return crate::cmd_takeover::offer_takeover(env, state, yes);
    }
    let folder: WindowsPath = env.install_folder();
    let plan: SetupPlan = plan_setup(state, &folder);
    if plan.steps.is_empty() {
        return SetupOffer::Continue;
    }
    // `.as_slice()` borrows the `Vec<SetupStep>` as a read-only `&[SetupStep]`.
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performAndReport(env: Environment, steps: SetupStep[]): SetupOffer
/// ```
pub(crate) fn perform_and_report(
    env: &mut dyn Environment,
    steps: &[SetupStep],
) -> SetupOffer {
    // `takeover_plan_in_steps` keeps the plan the person saw when the steps include the take-over.
    let takeover_plan: Option<OlderTakeover> = takeover_plan_in_steps(steps).cloned();
    // `has_takeover_step` says whether progress and take-over end screens belong to this run.
    let has_takeover: bool = has_takeover_step(steps);
    // `program` is the full path the person started, named after an older version may be back.
    let program: String = env.program_path();
    let performed: SetupOutcome = env.perform_setup(steps);
    // `put_back` says whether a put-back finished, so the ordinary offer comes next.
    let put_back: bool = matches!(&performed, SetupOutcome::TakeoverPutBack { .. });
    // `done_plan` is the plan the done screen shows, from the offer or from the raised part.
    let mut done_plan: Option<OlderTakeover> = takeover_plan.clone();
    // `match` turns each raised outcome into the screen the person reads next.
    let holds: SetupHolds = match performed {
        SetupOutcome::Done(value) => value,
        SetupOutcome::TakeoverDone {
            holds,
            plan,
        } => {
            // `Some(plan)` gives the done screen the real numbers read after a plan-less offer.
            done_plan = Some(plan);
            holds
        }
        SetupOutcome::PermissionDenied => {
            let screen: Screen = wfwc_rule_core::screen::permission_denied_screen();
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::Failed(message) => {
            // `.lines()` splits the message into one borrowed `&str` per line;
            // `.map(...).collect()` copies each line into an owned `Vec<String>`.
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
            let screen: Screen = takeover_plan_changed_screen(program.as_str());
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverServiceChanged => {
            let screen: Screen = takeover_service_changed_screen(program.as_str());
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverInterrupted => {
            let screen: Screen = takeover_interrupted_screen(program.as_str());
            show_screen(env, &screen);
            env.finish_setup();
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverDeclined => {
            let screen: Screen = takeover_declined_screen(program.as_str());
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverUnknownEnding {
            older,
        } => {
            let screen: Screen = takeover_unknown_ending_screen(older, program.as_str());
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
            return SetupOffer::ContinueAfterPutBack;
        }
        SetupOutcome::TakeoverPutBackFailed {
            older,
            old_was_running,
        } => {
            let screen: Screen =
                takeover_put_back_failed_screen(older, old_was_running, program.as_str());
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        SetupOutcome::TakeoverFailed {
            report,
        } => {
            let screen: Screen = takeover_run_failed_screen(&report, program.as_str());
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
    };
    let holds_screen: Screen = if is_first_setup(steps) {
        setup_holds_screen(&holds)
    } else {
        setup_mend_screen(&holds, steps)
    };
    show_screen(env, &holds_screen);
    // `&& let Some(plan) = ...` asks for the optional plan only when a take-over ran;
    // `.as_ref()` borrows the plan without taking it out of the option.
    if has_takeover && let Some(plan) = done_plan.as_ref() {
        let done_screen: Screen = takeover_done_screen(plan);
        show_screen(env, &done_screen);
    }
    if all_hold(&holds) {
        let blank: Screen = wfwc_rule_core::screen::blank_line_screen();
        show_screen(env, &blank);
        if put_back {
            return SetupOffer::ContinueAfterPutBack;
        }
        return SetupOffer::Continue;
    }
    env.finish_setup();
    return SetupOffer::Exit {
        code: 1,
    };
}
