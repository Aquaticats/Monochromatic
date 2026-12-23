//! What:
//!     The program,
//!     recording,
//!     path and installed-apps checks of `wfwc doctor`.
//! Why:
//!     Keeping these checks in a sibling file leaves `cmd_doctor.rs` under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function checkPrograms(...): DoctorCheck;
//! export function checkRecording(...): DoctorCheck;
//! export function checkPath(...): DoctorCheck;
//! export function checkInstalledApps(...): DoctorCheck;
//! ```

/// What:
///     `crate::cmd_doctor::{ fine, trouble, unknown }` build the three check result shapes.
/// Why:
///     Every doctor check uses the one set of constructors.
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
///     `crate::environment::{ Environment, ReadAnswer }` read service state through the environment.
/// Why:
///     The recording check asks the service without touching Windows directly.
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
///     `crate::setup_plan::SetupState` is the setup state these checks read.
/// Why:
///     Program and path checks use the state doctor already inspected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState } from './setup_plan.ts';
/// ```
use crate::setup_plan::SetupState;
/// What:
///     `wfwc_rule_core::{ WindowsPath, screen::DoctorCheck }` are the folder path and check result shapes.
/// Why:
///     The checks return plain doctor results naming the install folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath, DoctorCheck } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_rule_core::screen::DoctorCheck` is the check result shape doctor checks return.
/// Why:
///     Every check names its result,
///     reason and details in one plain value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoctorCheck } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::DoctorCheck;

/// What:
///     `check_programs` reports whether the three programs are in the install folder and
///     whether ordinary users can change them.
/// Why:
///     A missing program or a writable install folder would let another person replace wfwc;
///     doctor names which of the two is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkPrograms(env: Environment, state: SetupState | undefined, inspectError: string | undefined): DoctorCheck
/// ```
pub(super) fn check_programs(
    env: &mut dyn Environment,
    state: &Option<SetupState>,
    inspect_error: &Option<String>,
) -> DoctorCheck {
    // What:     `let Some(current) = state else { ... }` takes the present state or returns
    //           the `unknown` result from the `else` block.
    //           `.as_deref().unwrap_or(...)` borrows the optional error text or uses the fallback.
    // Why:      A failed inspection is reported as a check that could not be made,
    //           not as a missing program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = state;
    // if (current === undefined) return unknown('Programs folder', inspectError ?? 'setup state could not be read');
    // ```
    let Some(current) = state else {
        return unknown(
            "Programs folder",
            inspect_error
                .as_deref()
                .unwrap_or("setup state could not be read"),
        );
    };
    let folder: WindowsPath = env.install_folder();
    if !current.programs_present {
        // `format!` formats the borrowed folder text into the reason,
        // and `Vec::from([...])` builds the one-line details list.
        return trouble(
            "Programs folder",
            &format!("the programs are not in {}", folder.as_str()),
            Vec::from(["wfwc.exe, wfwc-svc.exe and wfwc-popup.exe must all be there.".to_string()]),
        );
    }
    // What:     `install_folder_protected()` returns `Result<bool, String>`:
    //           `Ok(true)` means only administrators can write there.
    // Why:      A writable install folder lets an ordinary user replace the programs,
    //           and a read failure is reported instead of guessed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let protected: boolean;
    // try { protected = env.installFolderProtected(); } catch (message) { return unknown('Programs folder', message); }
    // if (protected) return fine(...);
    // return trouble('Programs folder', 'ordinary users can change the programs', []);
    // ```
    match env.install_folder_protected() {
        Ok(true) => return fine("Programs folder", "others cannot change the programs"),
        Ok(false) => {
            return trouble(
                "Programs folder",
                "ordinary users can change the programs",
                Vec::new(),
            );
        }
        Err(message) => return unknown("Programs folder", message.as_str()),
    }
}

/// What:
///     `check_recording` reports whether Windows records refused connections and whether
///     the stopped list can be read.
/// Why:
///     Without recording the stopped list stays empty,
///     and a service that refuses or stays silent explains why the list cannot be checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkRecording(env: Environment, state: SetupState | undefined, inspectError: string | undefined): DoctorCheck
/// ```
pub(super) fn check_recording(
    env: &mut dyn Environment,
    state: &Option<SetupState>,
    inspect_error: &Option<String>,
) -> DoctorCheck {
    let Some(_current) = state else {
        return unknown(
            "What Windows stops",
            inspect_error
                .as_deref()
                .unwrap_or("setup state could not be read"),
        );
    };
    // What:     `ReadAnswer<bool>` is the service's three-way reply; `match` reads the
    //           recording flag or returns an unknown check with the refusal reason.
    // Why:      The service is the only place that knows the recording setting,
    //           and one unavailable service should not look like recording being off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reply = env.serviceState();
    // if (reply.kind === 'refused') return unknown('What Windows stops', `cannot read the service state: ${reply.reason}`);
    // if (reply.kind === 'no-answer') return unknown('What Windows stops', 'needs the service');
    // const recording: boolean = reply.value.recording;
    // ```
    let recording: bool = match env.service_state() {
        ReadAnswer::Value(view) => view.recording,
        ReadAnswer::Refused(reason) => {
            return unknown(
                "What Windows stops",
                &format!("cannot read the service state: {reason}"),
            );
        }
        ReadAnswer::NoAnswer => return unknown("What Windows stops", "needs the service"),
    };
    if !recording {
        return trouble(
            "What Windows stops",
            "Windows is not recording what it stops",
            Vec::new(),
        );
    }
    let stopped = env.service_stopped();
    // `ReadAnswer::Value(_)` accepts any stopped view: only its readability matters here.
    match stopped {
        ReadAnswer::Value(_) => return fine("What Windows stops", "recorded and can be read"),
        ReadAnswer::Refused(reason) => {
            return unknown(
                "What Windows stops",
                &format!("cannot read the stopped list: {reason}"),
            );
        }
        ReadAnswer::NoAnswer => return unknown("What Windows stops", "needs the service"),
    }
}

/// What:
///     `check_path` reports whether the `wfwc` word is on PATH and works in every terminal.
/// Why:
///     A program missing from PATH cannot be run from another terminal,
///     and doctor tells that apart from a failed inspection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkPath(state: SetupState | undefined, inspectError: string | undefined): DoctorCheck
/// ```
pub(super) fn check_path(
    state: &Option<SetupState>,
    inspect_error: &Option<String>,
) -> DoctorCheck {
    let Some(current) = state else {
        return unknown(
            "The word wfwc",
            inspect_error
                .as_deref()
                .unwrap_or("setup state could not be read"),
        );
    };
    if !current.on_path {
        return trouble(
            "The word wfwc",
            "wfwc does not work in every terminal",
            Vec::new(),
        );
    }
    return fine("The word wfwc", "works in every terminal");
}

/// What:
///     `check_installed_apps` checks that Installed apps lists wfwc and no unfinished removal remains.
/// Why:
///     A missing entry and an interrupted removal both mean wfwc is not whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkInstalledApps(env: Environment): DoctorCheck
/// ```
pub(super) fn check_installed_apps(
    env: &mut dyn Environment,
    uninstall_pending: bool,
) -> DoctorCheck {
    if uninstall_pending {
        return trouble("Installed apps", "removing wfwc did not finish", Vec::new());
    }
    // `match` maps the entry check to fine, trouble or could not check.
    match env.install_entry_present() {
        Ok(true) => return fine("Installed apps", "wfwc is listed in Windows settings"),
        Ok(false) => {
            return trouble(
                "Installed apps",
                "wfwc is not listed in Installed apps, or its entry is out of date",
                Vec::new(),
            );
        }
        Err(message) => return unknown("Installed apps", message.as_str()),
    }
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn check_older(
    env: &mut dyn Environment,
    state: &Option<SetupState>,
    inspect_error: &Option<String>,
) -> DoctorCheck {
    let Some(current) = state else {
        return unknown(
            "Older wfwc",
            inspect_error
                .as_deref()
                .unwrap_or("setup state could not be read"),
        );
    };
    if !current.older_version {
        return fine("Older wfwc", "no older wfwc was found");
    }
    // `let Ok(plan) = ... else` reads the plan or returns the plain unreadable answer.
    let Ok(plan) = env.takeover_plan() else {
        return unknown(
            "Older wfwc",
            wfwc_rule_core::screen::takeover_doctor_unreadable_reason().as_str(),
        );
    };
    if plan.rolling_back {
        return trouble(
            "Older wfwc",
            wfwc_rule_core::screen::takeover_put_back_doctor_reason().as_str(),
            Vec::from([wfwc_rule_core::screen::takeover_put_back_doctor_detail()]),
        );
    }
    if plan.trusted && plan.older && plan.unfinished {
        return trouble(
            "Older wfwc",
            wfwc_rule_core::screen::takeover_half_done_doctor_reason().as_str(),
            Vec::from([wfwc_rule_core::screen::takeover_half_done_doctor_detail()]),
        );
    }
    return fine(
        "Older wfwc",
        "an older wfwc is also installed; this is normal and harmless",
    );
}
