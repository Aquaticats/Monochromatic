//! What:
//!     Offering to take the place of an older wfwc when any command meets one.
//! Why:
//!     The person sees what is kept,
//!     what stays,
//!     how long it takes and one question before anything changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function offerTakeover(env: Environment, state: SetupState, yes: boolean): SetupOffer
//! ```

/// What:
///     `crate::cmd_setup::{ SetupOffer, has_firewall_step, perform_and_report, steps_after_firewall_question,
///     steps_without_firewall }` bring what setting up already does:
///     asking about the firewall,
///     performing the steps and reporting them.
/// Why:
///     Taking over is setting up with one more step,
///     so a person meets the same questions and outcomes in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupOffer, hasFirewallStep, performAndReport, stepsAfterFirewallQuestion, stepsWithoutFirewall } from './cmd_setup.ts';
/// ```
use crate::cmd_setup::{
    SetupOffer,
    has_firewall_step,
    perform_and_report,
    steps_after_firewall_question,
    steps_without_firewall,
};
/// What:
///     `crate::environment::Environment` is the machine and terminal every command works through.
/// Why:
///     The plan,
///     elevation and answers are read through the trait for Linux tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `crate::output::{ confirm_screen, show_screen }` print screens and ask their question.
/// Why:
///     The offer uses the same Enter-leaves and non-terminal rules as every other screen.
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
///     `crate::setup_plan::{ SetupState, plan_takeover_setup }` are what setup observed and the
///     builder of the confirmed take-over setup plan.
/// Why:
///     The plan holds the take-over step with the numbers the person saw and the other missing repairs,
///     planned from the observed state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState, planTakeoverSetup } from './setup_plan.ts';
/// ```
use crate::setup_plan::{
    SetupState,
    plan_takeover_setup,
};
/// What:
///     `crate::takeover_plan::to_older_takeover` maps the service report into the plain screen value.
/// Why:
///     The screens and setup step read one plain record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { toOlderTakeover } from './takeover_plan.ts';
/// ```
use crate::takeover_plan::to_older_takeover;
/// What:
///     `wfwc_rule_core::FileFingerprint` is the checked bytes of wfwc-svc.exe beside wfwc.
/// Why:
///     The confirmed step carries it so the raised part starts only that service program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::FileFingerprint;
/// What:
///     `wfwc_rule_core::WindowsPath` is the case-insensitive Windows path type the install folder uses.
/// Why:
///     The extra setup steps carry the install folder they repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_rule_core::screen::{ OlderTakeover, Screen, SetupPlan, SetupStep, firewall_needs_a_terminal_screen,
///     takeover_declined_screen, takeover_failed_screen, takeover_no_older_screen, takeover_nonterminal_screen,
///     takeover_offer_screen, takeover_refusal_screen, takeover_unreadable_screen }`
///     are the seen take-over plan,
///     the plan and its steps,
///     the Screen type and every take-over screen.
/// Why:
///     Every word a person reads about taking an older version's place comes from the screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, Screen, SetupPlan, SetupStep, firewallNeedsATerminalScreen, takeoverDeclinedScreen, takeoverFailedScreen, takeoverNoOlderScreen, takeoverNonterminalScreen, takeoverOfferScreen, takeoverRefusalScreen, takeoverUnreadableScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    Screen,
    SetupPlan,
    SetupStep,
    firewall_needs_a_terminal_screen,
    takeover_declined_screen,
    takeover_failed_screen,
    takeover_no_older_screen,
    takeover_nonterminal_screen,
    takeover_offer_screen,
    takeover_put_back_declined_screen,
    takeover_put_back_nonterminal_screen,
    takeover_put_back_screen,
    takeover_refusal_screen,
    takeover_unreadable_screen,
};

/// What:
///     `offer_takeover` reads the plan,
///     shows refusal or offer,
///     asks once,
///     and performs the confirmed plan when the person says yes.
/// Why:
///     Every command met by an older wfwc reaches this one offer with one question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerTakeover(env: Environment, state: SetupState, yes: boolean): SetupOffer
/// ```
pub fn offer_takeover(
    env: &mut dyn Environment,
    state: &SetupState,
    yes: bool,
) -> SetupOffer {
    // `current_state` is read again after putting the older version back.
    let mut current_state: SetupState = state.clone();
    loop {
        // `offer` uses the plan when readable and the marker-only half-done offer otherwise.
        let offer: OlderTakeover = match env.takeover_plan() {
            Ok(plan) => to_older_takeover(&plan),
            Err(message) => {
                if current_state.marker_taking_over {
                    crate::takeover_plan::takeover_plan_without_numbers()
                } else {
                    let screen: Screen = takeover_failed_screen(message.as_str());
                    show_screen(env, &screen);
                    return SetupOffer::Exit {
                        code: 1,
                    };
                }
            }
        };
        if !offer.problems.is_empty() {
            let screen: Screen = takeover_refusal_screen(&offer);
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        if !offer.unreadable.is_empty() {
            let elevated: bool = env.is_elevated();
            let screen: Screen = takeover_unreadable_screen(&offer, elevated);
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        if !offer.trusted || !offer.older {
            let screen: Screen = takeover_no_older_screen();
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        let folder: WindowsPath = env.install_folder();
        // `takeover_service_fingerprint` reads the checked bytes of the service program beside wfwc.
        let service_fingerprint: FileFingerprint = match env.takeover_service_fingerprint() {
            Ok(value) => value,
            Err(message) => {
                let screen: Screen = takeover_failed_screen(message.as_str());
                show_screen(env, &screen);
                return SetupOffer::Exit {
                    code: 1,
                };
            }
        };
        let setup_plan: SetupPlan =
            plan_takeover_setup(&current_state, &folder, offer.clone(), service_fingerprint);
        let elevated: bool = env.is_elevated();
        // `program` is the full path the person started, named while the older version may be back.
        let program: String = env.program_path();
        let offer_screen: Screen = if offer.rolling_back {
            takeover_put_back_screen(elevated)
        } else {
            takeover_offer_screen(&setup_plan, elevated)
        };
        if !env.is_terminal() {
            // `Screen::new` drops the question because a script without a terminal is never asked.
            let lines_only: Screen = Screen::new(offer_screen.lines.clone(), None);
            show_screen(env, &lines_only);
            if has_firewall_step(setup_plan.steps.as_slice()) {
                let firewall_note: Screen = firewall_needs_a_terminal_screen();
                show_screen(env, &firewall_note);
            }
            if !yes {
                let note: Screen = if offer.rolling_back {
                    takeover_put_back_nonterminal_screen(program.as_str())
                } else {
                    takeover_nonterminal_screen(program.as_str())
                };
                show_screen(env, &note);
                return SetupOffer::Exit {
                    code: 1,
                };
            }
            let steps: Vec<SetupStep> = steps_without_firewall(setup_plan.steps.as_slice());
            let result: SetupOffer = perform_and_report(env, steps.as_slice());
            if result == SetupOffer::ContinueAfterPutBack
                && (offer.rolling_back || offer.plan_unknown)
            {
                current_state = env.inspect_setup().unwrap_or(current_state);
                continue;
            }
            return result;
        }
        if !confirm_screen(env, &offer_screen, yes) {
            let screen: Screen = if offer.rolling_back {
                takeover_put_back_declined_screen(program.as_str())
            } else {
                takeover_declined_screen(program.as_str())
            };
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
        let steps: Vec<SetupStep> = steps_after_firewall_question(env, setup_plan.steps.as_slice());
        let result: SetupOffer = perform_and_report(env, steps.as_slice());
        if result == SetupOffer::ContinueAfterPutBack && (offer.rolling_back || offer.plan_unknown)
        {
            current_state = env.inspect_setup().unwrap_or(current_state);
            continue;
        }
        return result;
    }
}
