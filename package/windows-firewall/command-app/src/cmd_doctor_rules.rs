//! What:
//!     Doctor checks for stored answers,
//!     Windows rules and folders.
//! Why:
//!     These checks read answers and rules in a sibling file below the line limit.

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_doctor::{
    answers_or_unknown,
    fine,
    reconcile_phrase,
    trouble,
    unknown,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::environment::ReadAnswer;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::environment::{
    Environment,
    FolderPresence,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::setup_plan::SetupState;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::screen::DoctorCheck;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::{
    Action,
    Target,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_service_messages::PROTOCOL_VERSION;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_service_messages::ServiceStateView;

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn check_rules(env: &mut dyn Environment) -> DoctorCheck {
    let (answers, rules) = match answers_or_unknown(env) {
        Ok(value) => value,
        Err(message) if message.contains("service") => {
            return unknown("Windows rules", "needs the service");
        }
        Err(message) => return unknown("Windows rules", message.as_str()),
    };
    let mut missing: Vec<String> = Vec::new();
    for view in &answers.answers {
        let id: &str = view.rule.id.as_str();
        let found: bool = rules.iter().any(|rule| return rule.name.contains(id));
        if !found && !id.is_empty() {
            missing.push(id.to_string());
        }
    }
    if !missing.is_empty() {
        return trouble(
            "Windows rules",
            &format!(
                "{} of your answers {} no Windows rule",
                missing.len(),
                if missing.len() == 1 { "has" } else { "have" }
            ),
            Vec::from([reconcile_phrase()]),
        );
    }
    return fine("Windows rules", "the rules your answers need are there");
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn check_folders(env: &mut dyn Environment) -> DoctorCheck {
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
        if let Target::Folder {
            path,
        } = &view.rule.target
        {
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
        for other in missing.iter().skip(1) {
            details.push(other.clone());
        }
        let mut check: DoctorCheck = trouble(
            "Folders you decided on",
            &format!("{count} {noun} not there now"),
            details,
        );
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
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn check_allowed_blocked(env: &mut dyn Environment) -> DoctorCheck {
    let (answers, rules) = match answers_or_unknown(env) {
        Ok(value) => value,
        Err(message) if message.contains("service") => {
            return unknown("Allowed programs still blocked", "needs the service");
        }
        Err(message) => return unknown("Allowed programs still blocked", message.as_str()),
    };
    let mut blocked: Vec<(String, String)> = Vec::new();
    for view in &answers.answers {
        if view.rule.action != Action::Allow {
            continue;
        }
        let Target::Program {
            path,
            ..
        } = &view.rule.target
        else {
            continue;
        };
        for rule in &rules {
            if rule.action != Action::Block || !rule.enabled {
                continue;
            }
            if rule
                .application_name
                .trim()
                .eq_ignore_ascii_case(path.as_str())
            {
                let name: String = path.file_name().unwrap_or(path.as_str()).to_string();
                blocked.push((name, rule.name.clone()));
                break;
            }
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
        details.push(format!(
            "{program} is allowed, but rule \"{rule}\" blocks it."
        ));
        for (other, _) in blocked.iter().skip(1) {
            details.push(other.clone());
        }
        let mut check: DoctorCheck = trouble(
            "Allowed programs still blocked",
            &format!("{count} {noun} still blocked"),
            details,
        );
        check.mend_command = Some(format!("wfwc rules {}", blocked[0].1));
        return check;
    }
    return fine(
        "Allowed programs still blocked",
        "no allowed program is blocked by another rule",
    );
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

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn check_firewall(env: &mut dyn Environment) -> DoctorCheck {
    let report = match env.firewall_report() {
        Ok(value) => value,
        Err(message) => return unknown("Windows Firewall", message.as_str()),
    };
    if !report.off_networks.is_empty() {
        let networks: String = report.off_networks.join(", ");
        let mut details: Vec<String> =
            Vec::from(["Nothing decided in wfwc has any effect until it is on.".to_string()]);
        if report.kept_off_by_policy {
            details.push("Only whoever manages this PC can mend it.".to_string());
        }
        return trouble("Windows Firewall", &format!("off for {networks}"), details);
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
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub(super) fn check_service(
    env: &mut dyn Environment,
    state: &Option<SetupState>,
    inspect_error: &Option<String>,
) -> DoctorCheck {
    let Some(current) = state else {
        return unknown(
            "Background service",
            inspect_error
                .as_deref()
                .unwrap_or("setup state could not be read"),
        );
    };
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
