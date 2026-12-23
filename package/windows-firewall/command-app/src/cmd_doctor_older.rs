//! What:
//!     The older-wfwc doctor cause and its one check.
//! Why:
//!     One unsettled older version causes several checks to be impossible,
//!     so this file names that cause once and blocks only the dependent checks.

/// What:
///     `crate::cmd_doctor::{ fine, trouble, unknown }` build the three doctor check result shapes.
/// Why:
///     The older-version check uses the same result shape as every other doctor check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fine, trouble, unknown } from './cmd_doctor.ts';
/// ```
use crate::cmd_doctor::{
    fine,
    trouble,
    unknown,
};
/// What:
///     `crate::environment::Environment` reads the trusted take-over plan.
/// Why:
///     The plan says whether the older version is untouched,
///     half done or being put back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `crate::setup_plan::SetupState` is the setup state doctor already inspected.
/// Why:
///     `older_version` says whether an older wfwc is present before the plan is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState } from './setup_plan.ts';
/// ```
use crate::setup_plan::SetupState;
/// What:
///     `wfwc_rule_core::screen::DoctorCheck` is one doctor check result.
/// Why:
///     `check_older` returns this one shape for the doctor screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoctorCheck } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::DoctorCheck;

/// What:
///     `DoctorOlderState` is the one cause doctor sees around an older wfwc.
///     Its sibling is several separate check booleans,
///     which would let one cause look like many troubles.
/// Why:
///     Every dependent check names this one cause as why it could not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoctorOlderState = 'not_older' | 'unknown_setup' | 'unreadable' | 'untouched' | 'half_done' | 'put_back';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DoctorOlderState {
    /// No older wfwc is installed.
    NotOlder,
    /// Setup inspection itself failed.
    UnknownSetup,
    /// An older wfwc exists and its plan could not be read.
    Unreadable,
    /// An older wfwc is installed and no take-over was begun.
    Untouched,
    /// A take-over began and has not finished.
    HalfDone,
    /// The older version is being put back after a cut-off take-over.
    PutBack,
}

/// What:
///     `doctor_older_state` reads the one older-wfwc cause from setup state and the trusted plan.
/// Why:
///     Doctor calls the plan once and every dependent check uses the same cause and reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorOlderState(env: Environment, state: SetupState | undefined): DoctorOlderState
/// ```
pub(crate) fn doctor_older_state(
    env: &mut dyn Environment,
    state: &Option<SetupState>,
) -> DoctorOlderState {
    // `let Some(current)` reads the inspected state or reports that inspection failed.
    let Some(current) = state else {
        return DoctorOlderState::UnknownSetup;
    };
    if !current.older_version {
        return DoctorOlderState::NotOlder;
    }
    // `match env.takeover_plan()` reads the trusted plan or marks the cause unreadable.
    return match env.takeover_plan() {
        Err(_) => DoctorOlderState::Unreadable,
        Ok(plan) => {
            if plan.rolling_back {
                DoctorOlderState::PutBack
            } else if plan.trusted && plan.older && plan.unfinished {
                DoctorOlderState::HalfDone
            } else {
                DoctorOlderState::Untouched
            }
        }
    };
}

/// What:
///     `older_blocks_check` gives the cause reason that stops a dependent check,
///     when one exists.
/// Why:
///     Dependent checks report `not checked` with the one cause instead of false trouble or service noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function olderBlocksCheck(state: DoctorOlderState): string | undefined
/// ```
pub(crate) fn older_blocks_check(state: DoctorOlderState) -> Option<String> {
    // `match` maps each blocking cause to its shared reason and the other states to no block.
    return match state {
        DoctorOlderState::NotOlder | DoctorOlderState::UnknownSetup => None,
        DoctorOlderState::Unreadable => {
            Some(wfwc_rule_core::screen::takeover_doctor_unreadable_reason())
        }
        DoctorOlderState::Untouched => {
            Some(wfwc_rule_core::screen::takeover_untouched_doctor_reason())
        }
        DoctorOlderState::HalfDone => {
            Some(wfwc_rule_core::screen::takeover_half_done_doctor_reason())
        }
        DoctorOlderState::PutBack => {
            Some(wfwc_rule_core::screen::takeover_put_back_doctor_reason())
        }
    };
}

/// What:
///     `check_older` reports the one cause around an older wfwc with what to do.
/// Why:
///     Doctor names the cause first and keeps dependent checks unchecked with that reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOlder(state: DoctorOlderState, inspectError: string | undefined): DoctorCheck
/// ```
pub(super) fn check_older(
    state: DoctorOlderState,
    inspect_error: &Option<String>,
) -> DoctorCheck {
    // `match` turns each cause into its doctor result or its plain passing check.
    return match state {
        DoctorOlderState::UnknownSetup => unknown(
            "Older wfwc",
            inspect_error
                .as_deref()
                .unwrap_or("setup state could not be read"),
        ),
        DoctorOlderState::NotOlder => fine("Older wfwc", "no older wfwc was found"),
        DoctorOlderState::Unreadable => unknown(
            "Older wfwc",
            wfwc_rule_core::screen::takeover_doctor_unreadable_reason().as_str(),
        ),
        DoctorOlderState::Untouched => trouble(
            "Older wfwc",
            wfwc_rule_core::screen::takeover_untouched_doctor_reason().as_str(),
            Vec::from([wfwc_rule_core::screen::takeover_untouched_doctor_detail()]),
        ),
        DoctorOlderState::HalfDone => trouble(
            "Older wfwc",
            wfwc_rule_core::screen::takeover_half_done_doctor_reason().as_str(),
            Vec::from([wfwc_rule_core::screen::takeover_half_done_doctor_detail()]),
        ),
        DoctorOlderState::PutBack => trouble(
            "Older wfwc",
            wfwc_rule_core::screen::takeover_put_back_doctor_reason().as_str(),
            Vec::from([wfwc_rule_core::screen::takeover_put_back_doctor_detail()]),
        ),
    };
}
