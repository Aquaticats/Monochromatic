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
///     `crate::cmd_setup::{ SetupOffer, perform_and_report }` share the perform-and-report path.
/// Why:
///     A confirmed takeover uses the same steps,
///     permission window and outcome screens as setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupOffer, performAndReport } from './cmd_setup.ts';
/// ```
use crate::cmd_setup::{
    SetupOffer,
    perform_and_report,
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
///     `crate::setup_plan::{ plan_takeover_setup }` builds the confirmed setup plan.
/// Why:
///     The plan holds the takeover step with the numbers the person saw and the other missing repairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planTakeoverSetup } from './setup_plan.ts';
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
///     `wfwc_rule_core::screen::{ OlderTakeover, SetupPlan, SetupStep, Screen, ... }`
///     are the takeover screens and plan values.
/// Why:
///     Every word a person reads about taking an older version's place comes from the screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, SetupPlan, SetupStep, Screen, ... } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    Screen,
    SetupPlan,
    SetupStep,
    takeover_declined_screen,
    takeover_failed_screen,
    takeover_no_older_screen,
    takeover_nonterminal_screen,
    takeover_offer_screen,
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
    // `match` turns a failed plan read into the plain failed screen.
    let plan = match env.takeover_plan() {
        Ok(value) => value,
        Err(message) => {
            let screen: Screen = takeover_failed_screen(message.as_str());
            show_screen(env, &screen);
            return SetupOffer::Exit {
                code: 1,
            };
        }
    };
    let offer: OlderTakeover = to_older_takeover(&plan);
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
    let setup_plan: SetupPlan = plan_takeover_setup(state, &folder, offer);
    let elevated: bool = env.is_elevated();
    let offer_screen: Screen = takeover_offer_screen(&setup_plan, elevated);
    if !env.is_terminal() {
        show_screen(env, &offer_screen);
        let note: Screen = takeover_nonterminal_screen();
        show_screen(env, &note);
        if !yes {
            return SetupOffer::Exit {
                code: 1,
            };
        }
        // `Vec::new()` starts the steps without the firewall switch that --yes never does.
        let mut steps: Vec<SetupStep> = Vec::new();
        for step in &setup_plan.steps {
            if !matches!(step, SetupStep::SwitchOnFirewall) {
                steps.push(step.clone());
            }
        }
        return perform_and_report(env, steps.as_slice());
    }
    if !confirm_screen(env, &offer_screen, yes) {
        let screen: Screen = takeover_declined_screen();
        show_screen(env, &screen);
        return SetupOffer::Exit {
            code: 1,
        };
    }
    return perform_and_report(env, setup_plan.steps.as_slice());
}
