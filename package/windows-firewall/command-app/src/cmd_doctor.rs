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
///     `crate::cmd_doctor_checks::{ check_installed_apps, check_path, check_programs, check_recording }`
///     are the checks kept in their sibling file.
/// Why:
///     This file stays under the line limit while doctor still runs one fixed list of checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkInstalledApps, checkPath, checkPrograms, checkRecording } from './cmd_doctor_checks.ts';
/// ```
use crate::cmd_doctor_checks::{
    check_installed_apps,
    check_path,
    check_programs,
    check_recording,
};
/// What:
///     `crate::cmd_doctor_older::{ DoctorOlderState, check_older, doctor_older_state }`
///     name and report the one cause around an older wfwc.
/// Why:
///     Doctor names that cause first and keeps dependent checks unchecked with its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoctorOlderState, checkOlder, doctorOlderState } from './cmd_doctor_older.ts';
/// ```
use crate::cmd_doctor_older::{
    DoctorOlderState,
    check_older,
    doctor_older_state,
};
/// What:
///     `crate::cmd_doctor_places::check_places` is the check of decided programs and folders that are gone.
/// Why:
///     It stands in the fixed list with all others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkPlaces } from './cmd_doctor_places.ts';
/// ```
use crate::cmd_doctor_places::check_places;
/// What:
///     `crate::cmd_doctor_rules::{ check_allowed_blocked, check_firewall, check_rules, check_service }`
///     are the checks over stored answers and Windows rules kept in that sibling file.
/// Why:
///     Those checks read answers and rules in their own file,
///     so this file stays under the line limit while doctor runs one fixed list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkAllowedBlocked, checkFirewall, checkRules, checkService } from './cmd_doctor_rules.ts';
/// ```
use crate::cmd_doctor_rules::{
    check_allowed_blocked,
    check_firewall,
    check_rules,
    check_service,
};
/// What:
///     `crate::environment::{ Environment, ReadAnswer }` are the machine boundary and the service's three-way reply.
/// Why:
///     Doctor inspects setup and asks the service through the trait,
///     and `answers_or_unknown` turns a refusal or silence into an error string.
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
///     `crate::output::show_screen` renders one screen and writes it to the person's output.
/// Why:
///     Doctor prints its whole report as one rendered screen at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showScreen } from './output.ts';
/// ```
use crate::output::show_screen;
/// What:
///     `crate::setup_plan::SetupState` is what setup found on this PC.
/// Why:
///     Doctor reads the machine once through `inspect_setup` and passes this state to every check,
///     or passes the error when inspection failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState } from './setup_plan.ts';
/// ```
use crate::setup_plan::SetupState;
/// What:
///     `wfwc_rule_core::screen::{ DoctorCheck, DoctorReport, DoctorResult, Screen, doctor_screen }`
///     are one check's result,
///     the whole report,
///     the three result kinds,
///     the screen type and the function that renders the report.
/// Why:
///     Doctor builds plain check values and one report,
///     and every word of the printed screen comes from the shared screen module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoctorCheck, DoctorReport, DoctorResult, Screen, doctorScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    DoctorCheck,
    DoctorReport,
    DoctorResult,
    Screen,
    doctor_screen,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, OtherRule }` are one stored answer with who gave it,
///     the list of answers with the clock and boot id,
///     and one Windows or other-program rule.
/// Why:
///     `answers_or_unknown` gathers both lists for the rule checks,
///     and the test helper shapes one `AnswersView`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    OtherRule,
};

/// What:
///     `fine` builds one passing doctor check with its name and reason and no extra lines.
/// Why:
///     Every passing check uses the same shape,
///     so `run_doctor` can count results and print them in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fine(name: string, reason: string): DoctorCheck
/// ```
pub(super) fn fine(
    name: &str,
    reason: &str,
) -> DoctorCheck {
    // What:     `name.to_string()` and `reason.to_string()` copy the borrowed `&str`
    //           slices into owned `String` values.
    //           `Vec::new()` is an empty growable list and `None` means no mending command.
    // Why:      `DoctorCheck` owns its fields because the report outlives this function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: name, result: DoctorResult.Fine, reason: reason, details: [], mendCommand: undefined };
    // ```
    return DoctorCheck {
        name: name.to_string(),
        result: DoctorResult::Fine,
        reason: reason.to_string(),
        details: Vec::new(),
        mend_command: None,
    };
}

/// What:
///     `trouble` builds one failing doctor check with its name,
///     reason and detail lines.
/// Why:
///     Every failing check carries what to do about it in `details`,
///     and `run_doctor` later fills in the mending command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trouble(name: string, reason: string, details: string[]): DoctorCheck
/// ```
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
///     `unknown` builds one doctor check that could not be made and why.
/// Why:
///     A check that cannot run must look different from one that passed or found trouble,
///     so doctor can report it with exit code 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unknown(name: string, reason: string): DoctorCheck
/// ```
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
///     `reconcile_phrase` writes the wait before the service repairs missing rules.
/// Why:
///     The number comes from the shared constant,
///     so the words and the service wait cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconcilePhrase(): string
/// ```
pub(super) fn reconcile_phrase() -> String {
    // What:     `i64` is a signed 64-bit integer (its siblings are `i32`, `u32` and `u64`);
    //           dividing the shared interval in seconds by 60 gives minutes.
    // Why:      The service waits that many seconds before restoring a rule,
    //           so the sentence must count the same minutes it waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const minutes: number = RECONCILE_INTERVAL_SECONDS / 60;
    // ```
    let minutes: i64 = wfwc_service_messages::RECONCILE_INTERVAL_SECONDS / 60;
    // `match` maps small minute counts to their English words; `_` catches every other count.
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
///     `answers_or_unknown` reads the stored answers and all Windows rules in one result.
/// Why:
///     Every rule check needs both lists,
///     and a service that refused or stayed silent becomes one plain error string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersOrUnknown(env: Environment): { answers: AnswersView; rules: OtherRule[] } // or throws
/// ```
pub(super) fn answers_or_unknown(
    env: &mut dyn Environment
) -> Result<(AnswersView, Vec<OtherRule>), String> {
    // What:     `Result<T, String>` is Rust's success-or-failure return value:
    //           `Ok((answers, rules))` carries the pair and `Err(message)` the error.
    //           The match turns a refused reply or silence into `Err(...)`.
    // Why:      The checks treat a missing service reply as one error string,
    //           while the caller can still tell a service refusal apart by its text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers = env.serviceAnswers();
    // if (answers.kind === 'refused') return { ok: false, error: answers.reason };
    // if (answers.kind === 'no-answer') return { ok: false, error: 'the service did not answer' };
    // const rules = env.allOtherRules(); // throws on failure
    // return { ok: true, value: [answers.value, rules] };
    // ```
    let answers: AnswersView = match env.service_answers() {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => return Err(reason),
        ReadAnswer::StillWorking => {
            return Err("the service is still working on it".to_string());
        }
        ReadAnswer::NoAnswer => return Err("the service did not answer".to_string()),
    };
    // What:     The `?` after `env.all_other_rules()` returns the error early when it is `Err`,
    //           and otherwise unwraps the rules into this function's `Ok` path.
    // Why:      One failed Windows rule read should fail the whole check,
    //           not pair an error message with a half result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rules: OtherRule[] = env.allOtherRules();
    // ```
    let rules: Vec<OtherRule> = env.all_other_rules()?;
    // What:     `Ok((answers, rules))` wraps the tuple of both lists as the success value.
    // Why:      The caller receives both lists or one error,
    //           so it never inspects a result half loaded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ok: true, value: [answers, rules] };
    // ```
    return Ok((answers, rules));
}

/// What:
///     `run_doctor` runs every check in fixed order and returns 0,
///     1 or 2.
/// Why:
///     Doctor never offers setup and writes nothing;
///     trouble outranks could-not-check for the exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runDoctor(env: Environment): number
/// ```
pub fn run_doctor(env: &mut dyn Environment) -> i32 {
    // `program_path` is the full path the person started, named while an older version may be back.
    let program_path: String = env.program_path();
    let uninstall_pending: bool = env.uninstall_in_progress();
    let inspected = env.inspect_setup();
    // What:     `Option<T>` is Rust's "a value or nothing": `Some(value)` or `None`.
    //           This match turns `Result<SetupState, String>` into one optional state
    //           and one optional error text.
    // Why:      Every check receives both,
    //           so a failed inspection is shown as the reason a check could not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inspected = env.inspectSetup();
    // const [state, inspectError] = inspected.ok ? [inspected.value, undefined] : [undefined, inspected.error];
    // ```
    let (state, inspect_error): (Option<SetupState>, Option<String>) = match inspected {
        Ok(value) => (Some(value), None),
        Err(message) => (None, Some(message)),
    };
    // `older_state` reads the one older-wfwc cause once before every check runs.
    let older_state: DoctorOlderState = doctor_older_state(env, &state);
    // `older_is_cause` moves the older-version check first only when it blocks other checks.
    let older_is_cause: bool = !matches!(
        older_state,
        DoctorOlderState::NotOlder | DoctorOlderState::UnknownSetup
    );
    let older_check: DoctorCheck = check_older(older_state, &inspect_error, program_path.as_str());
    // `vec![...]` builds a growable `Vec<DoctorCheck>` from the listed calls directly,
    // the same as a TS array literal with function results in it.
    let mut checks: Vec<DoctorCheck> = vec![
        check_firewall(env),
        check_service(env, &state, &inspect_error, older_state),
        check_programs(env, &state, &inspect_error, older_state),
        check_recording(env, &state, &inspect_error, older_state),
        check_path(&state, &inspect_error, older_state),
        check_rules(env, older_state),
        check_places(env, older_state),
        check_allowed_blocked(env, older_state),
    ];
    if older_is_cause {
        // The one cause comes first in the printed report.
        checks.insert(0, older_check);
    } else {
        // Healthy PCs keep the older-version check in its usual place before Installed apps.
        checks.push(older_check);
    }
    checks.push(check_installed_apps(env, uninstall_pending, older_state));
    // What:     `&mut checks` borrows the list read-write so each loop pass can edit
    //           one check in place (`check.mend_command = ...`).
    // Why:      The mending command depends on the check's name and reason,
    //           which are already set by the check that built it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const check of checks) { if (check.result !== DoctorResult.Trouble) continue; ... }
    // ```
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
            "What you decided on" => Some("wfwc rules"),
            "Older wfwc" => {
                check.mend_command = Some(wfwc_rule_core::screen::program_invocation(
                    program_path.as_str(),
                    "",
                ));
                continue;
            }
            "Allowed programs still blocked" => None,
            "Installed apps" => Some("wfwc"),
            _ => None,
        };
        if let Some(text) = command {
            check.mend_command = Some(text.to_string());
        }
    }
    let service_is_trouble: bool = checks.iter().any(|check| {
        return check.name == "Background service" && check.result == DoctorResult::Trouble;
    });
    if service_is_trouble {
        // What:     `.iter()` walks the checks without moving them;
        //           `.filter(|check| ...)` keeps the closure's matches and `.count()`
        //           returns their number as `usize` (the unsigned index-and-length type,
        //           not `u32` or `u64`).
        // Why:      Doctor tells the person how many checks the stopped service blocked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dependent: number = checks.filter(check => check.result === DoctorResult.CouldNotCheck && check.reason === 'needs the service').length;
        // ```
        let dependent: usize = checks
            .iter()
            .filter(|check| {
                return check.result == DoctorResult::CouldNotCheck
                    && check.reason == "needs the service";
            })
            .count();
        if dependent > 0 {
            let noun: &str = if dependent == 1 { "check" } else { "checks" };
            for check in &mut checks {
                if check.name == "Background service" {
                    check.details.push(format!(
                        "{dependent} {noun} could not be done because the background service is not running."
                    ));
                }
            }
        }
    }
    let mut troubles: usize = 0;
    let mut unknowns: usize = 0;
    // `match` over the three result kinds adds one count; `Fine => {}` does nothing.
    for check in &checks {
        match check.result {
            DoctorResult::Trouble => troubles += 1,
            DoctorResult::CouldNotCheck => unknowns += 1,
            DoctorResult::Fine => {}
        }
    }
    // What:     `String` is the owner of its text bytes (`&str` only borrows them);
    //           `.to_string()` and `format!` each build one.
    // Why:      The report owns its closing line after this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastLine: string = troubles > 0 ? ... : unknowns > 0 ? ... : 'Nothing is wrong.';
    // ```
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerViews(views: AnswerView[]): AnswersView
/// ```
pub fn answer_views(views: Vec<AnswerView>) -> AnswersView {
    // Fixed clock and boot id make every test answer list comparable,
    // while `views` is the caller's own growable list.
    return AnswersView {
        now_unix_seconds: 1_000_000,
        current_boot_id: 7,
        answers: views,
    };
}
