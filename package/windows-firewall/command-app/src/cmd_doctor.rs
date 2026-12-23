//! What:
//!     `wfwc doctor`:
//!     reports every check in the same order and changes nothing.
//! Why:
//!     A person can see what is wrong,
//!     what it means and the exact command that mends it,
//!     without doctor writing anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runDoctor(env: Environment): number
//! ```

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_doctor_rules::{
    check_allowed_blocked,
    check_firewall,
    check_folders,
    check_older,
    check_rules,
    check_service,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::environment::{
    Environment,
    ReadAnswer,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::output::show_screen;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::setup_plan::SetupState;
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
    DoctorCheck,
    DoctorReport,
    DoctorResult,
    Screen,
    doctor_screen,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    OtherRule,
};

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn fine(
    name: &str,
    reason: &str,
) -> DoctorCheck {
    return DoctorCheck {
        name: name.to_string(),
        result: DoctorResult::Fine,
        reason: reason.to_string(),
        details: Vec::new(),
        mend_command: None,
    };
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn trouble(
    name: &str,
    reason: &str,
    details: Vec<String>,
) -> DoctorCheck {
    return DoctorCheck {
        name: name.to_string(),
        result: DoctorResult::Trouble,
        reason: reason.to_string(),
        details,
        mend_command: None,
    };
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn unknown(
    name: &str,
    reason: &str,
) -> DoctorCheck {
    return DoctorCheck {
        name: name.to_string(),
        result: DoctorResult::CouldNotCheck,
        reason: reason.to_string(),
        details: Vec::new(),
        mend_command: None,
    };
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
fn check_programs(
    env: &mut dyn Environment,
    state: &Option<SetupState>,
    inspect_error: &Option<String>,
) -> DoctorCheck {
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
        return trouble(
            "Programs folder",
            &format!("the programs are not in {}", folder.as_str()),
            Vec::from(["wfwc.exe, wfwc-svc.exe and wfwc-popup.exe must all be there.".to_string()]),
        );
    }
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
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
fn check_recording(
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
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
fn check_path(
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
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
/// What:
///     `reconcile_phrase` writes the wait before the service repairs missing rules.
/// Why:
///     The number comes from the shared constant,
///     so the words and the service wait cannot drift apart.
pub(super) fn reconcile_phrase() -> String {
    let minutes: i64 = wfwc_service_messages::RECONCILE_INTERVAL_SECONDS / 60;
    let word: &str = match minutes {
        1 => "one",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        6 => "six",
        7 => "seven",
        8 => "eight",
        9 => "nine",
        10 => "ten",
        11 => "eleven",
        12 => "twelve",
        _ => {
            return format!(
                "The background service puts its rules back by itself within {minutes} minutes."
            );
        }
    };
    return format!("The background service puts its rules back by itself within {word} minutes.");
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn answers_or_unknown(
    env: &mut dyn Environment
) -> Result<(AnswersView, Vec<OtherRule>), String> {
    let answers: AnswersView = match env.service_answers() {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => return Err(reason),
        ReadAnswer::NoAnswer => return Err("the service did not answer".to_string()),
    };
    let rules: Vec<OtherRule> = env.all_other_rules()?;
    return Ok((answers, rules));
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
fn check_installed_apps(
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
///     `run_doctor` runs every check in fixed order and returns 0,
///     1 or 2.
/// Why:
///     Doctor never offers setup and writes nothing;
///     trouble outranks could-not-check for the exit code.
pub fn run_doctor(env: &mut dyn Environment) -> i32 {
    let uninstall_pending: bool = env.uninstall_in_progress();
    let inspected = env.inspect_setup();
    let (state, inspect_error): (Option<SetupState>, Option<String>) = match inspected {
        Ok(value) => (Some(value), None),
        Err(message) => (None, Some(message)),
    };
    let mut checks: Vec<DoctorCheck> = vec![
        check_firewall(env),
        check_service(env, &state, &inspect_error),
        check_programs(env, &state, &inspect_error),
        check_recording(env, &state, &inspect_error),
        check_path(&state, &inspect_error),
        check_rules(env),
        check_folders(env),
        check_allowed_blocked(env),
        check_older(env, &state, &inspect_error),
        check_installed_apps(env, uninstall_pending),
    ];
    for check in &mut checks {
        if check.result != DoctorResult::Trouble {
            continue;
        }
        if uninstall_pending {
            if check.name == "Installed apps" {
                check.mend_command = Some("wfwc uninstall".to_string());
            }
            continue;
        }
        let command: Option<&str> = match check.name.as_str() {
            "Windows Firewall" => {
                if check.reason.contains("policy") {
                    None
                } else {
                    Some("wfwc")
                }
            }
            "Background service" => Some("wfwc"),
            "Programs folder" => Some("wfwc"),
            "What Windows stops" => Some("wfwc"),
            "The word wfwc" => Some("wfwc"),
            "Folders you decided on" => Some("wfwc rules"),
            "Older wfwc" => Some("wfwc"),
            "Allowed programs still blocked" => None,
            "Installed apps" => Some("wfwc"),
            _ => None,
        };
        if let Some(text) = command {
            check.mend_command = Some(text.to_string());
        }
    }
    if checks.len() > 1 && checks[1].result == DoctorResult::Trouble {
        let dependent: usize = checks
            .iter()
            .filter(|check| {
                return check.result == DoctorResult::CouldNotCheck
                    && check.reason == "needs the service";
            })
            .count();
        if dependent > 0 {
            let noun: &str = if dependent == 1 { "check" } else { "checks" };
            checks[1].details.push(format!(
                "{dependent} {noun} could not be done because the background service is not running."
            ));
        }
    }
    let mut troubles: usize = 0;
    let mut unknowns: usize = 0;
    for check in &checks {
        match check.result {
            DoctorResult::Trouble => troubles += 1,
            DoctorResult::CouldNotCheck => unknowns += 1,
            DoctorResult::Fine => {}
        }
    }
    let last_line: String = if troubles > 0 {
        if troubles == 1 {
            "1 thing needs your attention.".to_string()
        } else {
            format!("{troubles} things need your attention.")
        }
    } else if unknowns > 0 {
        if unknowns == 1 {
            "1 check could not be checked.".to_string()
        } else {
            format!("{unknowns} checks could not be checked.")
        }
    } else {
        "Nothing is wrong.".to_string()
    };
    let report: DoctorReport = DoctorReport {
        checks,
        last_line,
    };
    let screen: Screen = doctor_screen(&report);
    show_screen(env, &screen);
    if troubles > 0 {
        return 1;
    }
    if unknowns > 0 {
        return 2;
    }
    return 0;
}

/// What:
///     `answer_views` is used only by tests to build fake answers.
/// Why:
///     Doctor tests need one place to shape answer views.
pub fn answer_views(views: Vec<AnswerView>) -> AnswersView {
    return AnswersView {
        now_unix_seconds: 1_000_000,
        current_boot_id: 7,
        answers: views,
    };
}
