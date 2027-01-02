//! What:
//!     The plain `wfwc` command:
//!     today's stopped programs,
//!     most often first,
//!     with any service warning first.
//! Why:
//!     This is the first screen a person meets and the list typed numbers point at.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runStopped(env: Environment): number
//! ```

/// What:
///     `crate::environment::{ Environment, ReadAnswer }` are the service and machine access.
/// Why:
///     The command reads the service through the environment trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::output::show_screen` writes one screen through the environment.
/// Why:
///     Every answer screen goes through the one output path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showScreen } from './output.ts';
/// ```
use crate::output::show_screen;
/// What:
///     `crate::stopped_build::build_stopped_list` groups service rows into the stopped list.
/// Why:
///     The service counts per port while `wfwc` shows one line per program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildStoppedList } from './stopped_build.ts';
/// ```
use crate::stopped_build::build_stopped_list;
/// What:
///     `wfwc_rule_core::RefusedProgram` is one refused line the person last saw.
/// Why:
///     Showing the list saves these lines per person for the next typed number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusedProgram } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::RefusedProgram;
/// What:
///     `wfwc_rule_core::screen::{ Screen, change_failed_screen, service_not_answering_screen, service_not_running_screen, stopped_list_screen }`
///     are the screens plain `wfwc` can show.
/// Why:
///     The stopped list and every failure around it come from the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen, changeFailedScreen, serviceNotAnsweringScreen, serviceNotRunningScreen, stoppedListScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    Screen,
    change_failed_screen,
    service_not_answering_screen,
    service_not_running_screen,
    service_still_working_screen,
    stopped_list_screen,
};
/// What:
///     `wfwc_service_messages::{ ServiceStateView, StoppedView }` are the two service read replies.
/// Why:
///     Recording state comes with the state reply and the rows with the stopped reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceStateView, StoppedView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    ServiceStateView,
    StoppedView,
};

/// What:
///     `run_stopped` reads the service state and stopped list,
///     shows the list and saves its order for typed numbers.
/// Why:
///     Plain `wfwc` answers within a second without reading Windows rules,
///     and needs no permission window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runStopped(env: Environment): number {
///   const state = env.serviceState(); if (!state.Value) return failure;
///   const stopped = env.serviceStopped(); ...
///   const [list, refused] = buildStoppedList(stopped.Value, env, now);
///   env.saveLastShown(refused); showScreen(env, stoppedListScreen(list, now)); return 0;
/// }
/// ```
pub fn run_stopped(env: &mut dyn Environment) -> i32 {
    let state_answer: ReadAnswer<ServiceStateView> = env.service_state();
    let state: ServiceStateView = match state_answer {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(_) => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::StillWorking => {
            let screen: Screen = service_still_working_screen();
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_running_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    let stopped_answer: ReadAnswer<StoppedView> = env.service_stopped();
    let stopped: StoppedView = match stopped_answer {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::StillWorking => {
            let screen: Screen = service_still_working_screen();
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    let now: i64 = if state.now_unix_seconds != 0 {
        state.now_unix_seconds
    } else {
        env.now_unix_seconds()
    };
    let (list, refused): (wfwc_rule_core::screen::StoppedList, Vec<RefusedProgram>) =
        build_stopped_list(&stopped, env, now);
    env.save_last_shown(refused.as_slice());
    let screen: Screen = stopped_list_screen(&list, now);
    show_screen(env, &screen);
    return 0;
}
