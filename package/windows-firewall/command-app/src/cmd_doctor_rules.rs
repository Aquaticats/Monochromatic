//! What:
//!     Doctor checks for stored answers,
//!     Windows rules and folders.
//! Why:
//!     These checks read answers and rules in a sibling file below the line limit.

/// What:
///     `crate::cmd_doctor::{ answers_or_unknown, fine, reconcile_phrase, trouble, unknown }`
///     read stored answers with the Windows rules and build the three doctor check results.
/// Why:
///     Every check in this file asks the service once for answers and rules,
///     and builds its result with the same three constructors as `cmd_doctor.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersOrUnknown, fine, reconcilePhrase, trouble, unknown } from './cmd_doctor.ts';
/// ```
use crate::cmd_doctor::{
    answers_or_unknown,
    fine,
    reconcile_phrase,
    trouble,
    unknown,
};
/// What:
///     `crate::cmd_doctor_older::{ DoctorOlderState, older_blocks_check }` name the one older-wfwc cause.
/// Why:
///     A dependent check reports `not checked` with that cause instead of a false trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoctorOlderState, olderBlocksCheck } from './cmd_doctor_older.ts';
/// ```
use crate::cmd_doctor_older::{
    DoctorOlderState,
    older_blocks_check,
};
/// What:
///     `crate::environment::ReadAnswer` is the three-way reply from the service:
///     a value,
///     a refusal with its reason,
///     or no answer at all.
/// Why:
///     The protocol check distinguishes a running service that answers from one
///     that refuses or cannot be reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadAnswer } from './environment.ts';
/// ```
use crate::environment::ReadAnswer;
/// What:
///     `crate::environment::{ Environment, FolderPresence }` are the machine boundary and the
///     three answers about one decided folder:
///     present,
///     missing,
///     or on an unplugged drive.
/// Why:
///     The folder check asks the environment rather than opening Windows paths itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, FolderPresence } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    FolderPresence,
};
/// What:
///     `crate::other_rules::whole_program_blocking_rules` finds the rules that keep a program
///     off the internet as a whole.
/// Why:
///     Allowing a program asks the same question,
///     so doctor and `wfwc allow` cannot say different things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wholeProgramBlockingRules } from './other_rules.ts';
/// ```
use crate::other_rules::whole_program_blocking_rules;
/// What:
///     `crate::setup_plan::SetupState` is what setup found on this PC.
/// Why:
///     The older-version and background-service checks read its flags without
///     inspecting the machine again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState } from './setup_plan.ts';
/// ```
use crate::setup_plan::SetupState;
/// What:
///     `wfwc_rule_core::screen::{ DoctorCheck, program_invocation }` are one doctor result:
///     a check name,
///     a result kind,
///     a reason,
///     detail lines and an optional mending command,
///     and the way a path is written so that it can be typed.
/// Why:
///     Every check returns this one shape for the doctor screen to print,
///     and a path with spaces in the mending command needs quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DoctorCheck, programInvocation } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    DoctorCheck,
    program_invocation,
};
/// What:
///     `wfwc_rule_core::{ Action, Target, WindowsPath }` are the allow/block action,
///     the program or folder a stored rule applies to and a path.
/// Why:
///     The folder check reads folder targets,
///     and the blocked-program check looks for rules about the path of an allowed program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::OtherRule` is a rule of Windows or another program.
/// Why:
///     The blocked-program check gets the ones that are in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;
/// What:
///     `wfwc_service_messages::PROTOCOL_VERSION` is the one service message version this build
///     reads and writes.
/// Why:
///     A running service built from another version refuses or answers differently,
///     so the service check compares its reply against this constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_VERSION } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::PROTOCOL_VERSION;
/// What:
///     `wfwc_service_messages::ServiceStateView` is one service reply:
///     its record state and its protocol version.
/// Why:
///     The service check reads the protocol version from this view to spot a stale service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceStateView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::ServiceStateView;

/// What:
///     `check_rules` reports stored answers whose Windows rule name is missing.
/// Why:
///     A missing rule makes an answer do nothing,
///     and the check names how long the service waits before restoring it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkRules(env: Environment): DoctorCheck
/// ```
pub(super) fn check_rules(
    env: &mut dyn Environment,
    older_state: DoctorOlderState,
) -> DoctorCheck {
    if let Some(reason) = older_blocks_check(older_state) {
        return unknown("Windows rules", reason.as_str());
    }
    // What:     `answers_or_unknown` returns `Result<...>`: `Ok(value)` holds the loaded
    //           answers and rules, `Err(message)` holds why they could not be read.
    //           `match` picks one arm; the second `Err` arm has a `if` guard.
    // Why:      A service that cannot answer gets the short `needs the service` line,
    //           while any other read failure is shown verbatim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = answersOrUnknown(env);
    // if (!result.ok) return unknown('Windows rules', result.error.includes('service') ? 'needs the service' : result.error);
    // const { answers, rules } = result.value;
    // ```
    let (answers, rules) = match answers_or_unknown(env) {
        Ok(value) => value,
        Err(message) if message.contains("service") => {
            return unknown("Windows rules", "needs the service");
        }
        Err(message) => return unknown("Windows rules", message.as_str()),
    };
    // `Vec<String>` is the growable owned list whose sibling is the borrowed `&[String]`.
    // `Vec::new()` starts it empty before the loop fills it.
    let mut missing: Vec<String> = Vec::new();
    for view in &answers.answers {
        if view.folder_program_count == Some(0) {
            // A folder without programs, or one that is gone, needs no rule until a program appears in it.
            continue;
        }
        let id: &str = view.rule.id.as_str();
        // `|rule| return ...` is a closure, the same as a TS arrow function `rule => ...`.
        // `.any()` stops at the first rule whose name contains the answer id.
        let found: bool = rules.iter().any(|rule| return rule.name.contains(id));
        if !found && !id.is_empty() {
            // `.to_string()` copies the borrowed id into an owned `String` for the list.
            missing.push(id.to_string());
        }
    }
    if !missing.is_empty() {
        return trouble(
            "Windows rules",
            // `format!` builds a new `String` from a template, like a TS template literal.
            &format!(
                "{} of your answers {} no Windows rule",
                missing.len(),
                if missing.len() == 1 { "has" } else { "have" }
            ),
            // `Vec::from([item])` makes a one-element list from a fixed array.
            Vec::from([reconcile_phrase()]),
        );
    }
    return fine("Windows rules", "the rules your answers need are there");
}

/// What:
///     `check_folders` reports decided folders that are missing now.
/// Why:
///     A folder answer does nothing while the folder is gone,
///     and a folder on an unplugged drive is harmless because its rules are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkFolders(env: Environment): DoctorCheck
/// ```
pub(super) fn check_folders(
    env: &mut dyn Environment,
    older_state: DoctorOlderState,
) -> DoctorCheck {
    if let Some(reason) = older_blocks_check(older_state) {
        return unknown("Folders you decided on", reason.as_str());
    }
    // The rules half is unused here, so `_` discards it.
    let (answers, _) = match answers_or_unknown(env) {
        Ok(value) => value,
        Err(message) if message.contains("service") => {
            return unknown("Folders you decided on", "needs the service");
        }
        Err(message) => return unknown("Folders you decided on", message.as_str()),
    };
    let mut missing: Vec<String> = Vec::new();
    let mut unplugged: Vec<String> = Vec::new();
    for view in &answers.answers {
        // `if let Target::Folder { path } = ...` runs only for folder targets and lends the path.
        if let Target::Folder {
            path,
        } = &view.rule.target
        {
            // `.clone()` duplicates the owned path; `&` lends the copy to the environment,
            // which is why the original stays in the rule.
            match env.folder_presence(&path.clone()) {
                FolderPresence::Present => {}
                FolderPresence::Missing => missing.push(path.as_str().to_string()),
                FolderPresence::DriveNotThere => unplugged.push(path.as_str().to_string()),
            }
        }
    }
    if !missing.is_empty() {
        let count: usize = missing.len();
        let noun: &str = if count == 1 {
            "folder is"
        } else {
            "folders are"
        };
        let mut details: Vec<String> = Vec::new();
        let first: String = missing[0].clone();
        details.push(format!(
            "{first} is not there, so its answer has no effect."
        ));
        // `.iter().skip(1)` walks the list after the first item, like `list.slice(1)`.
        for other in missing.iter().skip(1) {
            details.push(other.clone());
        }
        let mut check: DoctorCheck = trouble(
            "Folders you decided on",
            &format!("{count} {noun} not there now"),
            details,
        );
        // `Option::Some(...)` means the check has a mending command to show.
        check.mend_command = Some("wfwc rules".to_string());
        return check;
    }
    if !unplugged.is_empty() {
        return fine(
            "Folders you decided on",
            &format!(
                "{} is on a drive that is not plugged in; its rules are kept, which is harmless",
                unplugged[0]
            ),
        );
    }
    return fine(
        "Folders you decided on",
        "every folder you decided on is there",
    );
}

/// What:
///     `check_allowed_blocked` reports programs the person allowed that an enabled block rule still blocks.
/// Why:
///     Both a stored allow answer and a Windows block rule can exist,
///     so doctor names the blocking rule and the command that takes it out of the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkAllowedBlocked(env: Environment): DoctorCheck
/// ```
pub(super) fn check_allowed_blocked(
    env: &mut dyn Environment,
    older_state: DoctorOlderState,
) -> DoctorCheck {
    if let Some(reason) = older_blocks_check(older_state) {
        return unknown("Allowed programs still blocked", reason.as_str());
    }
    let (answers, rules) = match answers_or_unknown(env) {
        Ok(value) => value,
        Err(message) if message.contains("service") => {
            return unknown("Allowed programs still blocked", "needs the service");
        }
        Err(message) => return unknown("Allowed programs still blocked", message.as_str()),
    };
    // `(WindowsPath, String)` is a tuple,
    // a fixed pair of the program and the name of the rule that blocks it.
    let mut blocked: Vec<(WindowsPath, String)> = Vec::new();
    for view in &answers.answers {
        if view.rule.action != Action::Allow {
            continue;
        }
        // `let ... else` reads the program target or skips to the next answer.
        // `..` ignores the other fields of `Target::Program`.
        let Target::Program {
            path,
            ..
        } = &view.rule.target
        else {
            continue;
        };
        // A rule for one port or address leaves the program working,
        // and so does one about visitors.
        // Neither is a trouble.
        let real_path: WindowsPath = env.program_real_path(path);
        let in_the_way: Vec<OtherRule> =
            whole_program_blocking_rules(rules.as_slice(), path, &real_path);
        if let Some(rule) = in_the_way.first() {
            blocked.push((path.clone(), rule.name.clone()));
        }
    }
    if !blocked.is_empty() {
        let count: usize = blocked.len();
        let noun: &str = if count == 1 {
            "allowed program is"
        } else {
            "allowed programs are"
        };
        let mut details: Vec<String> = Vec::new();
        let (program, rule) = &blocked[0];
        // `file_name()` is `None` only for a path that ends in nothing,
        // and then the whole path is shown.
        let name: &str = program.file_name().unwrap_or(program.as_str());
        details.push(format!("{name} is allowed, but rule \"{rule}\" blocks it."));
        for (other, _) in blocked.iter().skip(1) {
            details.push(other.as_str().to_string());
        }
        let mut check: DoctorCheck = trouble(
            "Allowed programs still blocked",
            &format!("{count} {noun} still blocked"),
            details,
        );
        // Allowing it once more names the rule and deletes it with one yes.
        check.mend_command = Some(format!(
            "wfwc allow {}",
            program_invocation(program.as_str(), "")
        ));
        return check;
    }
    return fine(
        "Allowed programs still blocked",
        "no allowed program is blocked by another rule",
    );
}

/// What:
///     `check_firewall` reports whether Windows Firewall is on and whether policy overrules local rules.
/// Why:
///     Nothing wfwc stores has any effect while the firewall is off or policy ignores local rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkFirewall(env: Environment): DoctorCheck
/// ```
pub(super) fn check_firewall(env: &mut dyn Environment) -> DoctorCheck {
    let report = match env.firewall_report() {
        Ok(value) => value,
        Err(message) => return unknown("Windows Firewall", message.as_str()),
    };
    if !report.off_networks.is_empty() {
        let networks: String = report.off_networks.join(", ");
        let summary: String = if report.all_networks_off {
            "off".to_string()
        } else {
            format!("off for {networks}")
        };
        let mut details: Vec<String> =
            Vec::from(["Nothing decided in wfwc has any effect until it is on.".to_string()]);
        if report.kept_off_by_policy {
            details.push("Only whoever manages this PC can mend it.".to_string());
        }
        return trouble("Windows Firewall", summary.as_str(), details);
    }
    if report.local_rules_overruled {
        return trouble(
            "Windows Firewall",
            "a policy of whoever manages this PC overrules local rules",
            Vec::from([
                "Nothing decided in wfwc has any effect while policy overrules local rules."
                    .to_string(),
                "Only whoever manages this PC can mend it.".to_string(),
            ]),
        );
    }
    return fine("Windows Firewall", "on for the networks this PC is on");
}

/// What:
///     `check_service` reports whether the background service is installed,
///     running and answering with this build's protocol version.
/// Why:
///     Every command needs the service,
///     so doctor distinguishes a missing install,
///     a stopped service,
///     a wrong version,
///     a refusal and silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkService(env: Environment, state: SetupState | undefined, inspectError: string | undefined): DoctorCheck
/// ```
pub(super) fn check_service(
    env: &mut dyn Environment,
    state: &Option<SetupState>,
    inspect_error: &Option<String>,
    older_state: DoctorOlderState,
) -> DoctorCheck {
    let Some(current) = state else {
        return unknown(
            "Background service",
            inspect_error
                .as_deref()
                .unwrap_or("setup state could not be read"),
        );
    };
    if let Some(reason) = older_blocks_check(older_state) {
        return unknown("Background service", reason.as_str());
    }
    if !current.service_installed {
        return trouble(
            "Background service",
            "not installed",
            Vec::from([
                "No command can do its work until the background service works.".to_string(),
            ]),
        );
    }
    if !current.service_running {
        return trouble(
            "Background service",
            "not running",
            Vec::from([
                "No command can do its work until the background service works.".to_string(),
            ]),
        );
    }
    // What:     `ReadAnswer<ServiceStateView>` is an enum with three variants:
    //           `Value(view)` when the service answered,
    //           `Refused(reason)` when it refused,
    //           and `NoAnswer` when nothing came back.
    // Why:      Doctor tells a running service that answers the wrong version apart
    //           from one that refuses or does not answer at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = env.serviceState();
    // if (answer.kind === 'value') { ... } else if (answer.kind === 'refused') { ... } else { ... }
    // ```
    let answer: ReadAnswer<ServiceStateView> = env.service_state();
    match answer {
        ReadAnswer::Value(view) => {
            if view.protocol_version != PROTOCOL_VERSION {
                return trouble(
                    "Background service",
                    "another version than this wfwc",
                    Vec::from([
                        "No command can do its work until the background service works."
                            .to_string(),
                    ]),
                );
            }
            return fine("Background service", "installed, running and answers");
        }
        ReadAnswer::Refused(reason) => {
            return trouble(
                "Background service",
                &format!("answers with a refusal: {reason}"),
                Vec::from([
                    "No command can do its work until the background service works.".to_string(),
                ]),
            );
        }
        ReadAnswer::NoAnswer => {
            return trouble(
                "Background service",
                "does not answer",
                Vec::from([
                    "No command can do its work until the background service works.".to_string(),
                ]),
            );
        }
    }
}
