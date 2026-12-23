//! What:
//!     Turning raw planner messages about an older wfwc into plain alert kinds.
//! Why:
//!     Screens show plain words and advice and never leak words from inside the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function classifyTakeoverAlerts(messages: string[]): Alert[]
//! ```

/// What:
///     `crate::screen::command_values::Alert` is one plain problem kind a screen shows.
/// Why:
///     Refusal and unreadable screens choose their wording and advice by alert kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Alert } from './command_values.ts';
/// ```
use crate::screen::command_values::Alert;

/// What:
///     `classify_takeover_alerts` maps every raw planner message to its plain alert kind.
/// Why:
///     Screen wording and advice depend on alert kinds and never on service wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyTakeoverAlerts(messages: string[]): Alert[]
/// ```
pub fn classify_takeover_alerts(messages: &[String]) -> Vec<Alert> {
    // `Vec::new()` starts the distinct alerts empty.
    let mut alerts: Vec<Alert> = Vec::new();
    for message in messages {
        let lower: String = message.to_lowercase();
        // The service appends one advice sentence to untrusted-record problems;
        // the screen writes its own advice, so this raw sentence is skipped.
        if lower.contains("remove the untrusted") {
            continue;
        }
        let alert: Alert = classify_one_alert(message);
        if !alerts.contains(&alert) {
            alerts.push(alert);
        }
    }
    return alerts;
}

/// What:
///     `path_after_cannot` takes the path from a message starting with `cannot inspect` or `cannot read`.
/// Why:
///     The unreadable screen can name the exact file or folder Windows refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathAfterCannot(message: string): string {
///   for (const prefix of ['cannot inspect ', 'cannot read ']) {
///     if (message.startsWith(prefix)) return message.slice(prefix.length).split(': ')[0];
///   }
///   return '';
/// }
/// ```
fn path_after_cannot(message: &str) -> String {
    for prefix in ["cannot inspect ", "cannot read "] {
        // `strip_prefix` returns the text after the prefix when this message starts with it.
        let rest: Option<&str> = message.strip_prefix(prefix);
        let Some(found) = rest else {
            continue;
        };
        // `split` takes the path before the first colon-space error suffix.
        let cut: &str = found.split(": ").next().unwrap_or(found);
        // `.to_string()` owns the path text for the alert.
        return cut.trim().to_string();
    }
    // `String::new()` returns an empty path when none was named.
    return String::new();
}

/// What:
///     `service_program_path` takes the other program path out of a service refusal message.
/// Why:
///     The refusal screen names the program the Windows service really runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceProgramPath(message: string): string {
///   const start = message.indexOf('runs ');
///   const end = message.indexOf(', which is not this program');
///   return start >= 0 && end > start ? message.slice(start + 5, end).trim() : '';
/// }
/// ```
fn service_program_path(message: &str) -> String {
    let start: Option<usize> = message.find("runs ");
    let Some(position) = start else {
        return String::new();
    };
    let tail_start: usize = position + "runs ".len();
    let tail: &str = &message[tail_start..];
    let end: Option<usize> = tail.find(", which is not this program");
    let Some(offset) = end else {
        return String::new();
    };
    let path: &str = &tail[..offset];
    return path.trim().to_string();
}

/// What:
///     `classify_one_alert` maps one raw planner message to its plain alert kind.
/// Why:
///     One classifier keeps every screen from showing raw internal wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyOneAlert(message: string): Alert
/// ```
fn classify_one_alert(message: &str) -> Alert {
    let lower: String = message.to_lowercase();
    if lower.contains("which is not this program") {
        let path: String = service_program_path(message);
        // `Alert::AnotherServiceProgram` carries the path the service runs.
        return Alert::AnotherServiceProgram {
            path,
        };
    }
    let is_record: bool = lower.contains("takeover record");
    let is_folder: bool = lower.contains("data folder");
    let is_watch: bool = lower.contains("watch");
    if is_record {
        if lower.contains("link")
            || lower.contains("junction")
            || lower.contains("not a regular")
            || lower.contains("not a directory")
        {
            return Alert::NotOrdinaryFileRecord;
        }
        return Alert::UntrustedRecord;
    }
    if lower.contains("not valid json") || lower.contains("declares version") {
        return Alert::DamagedWatchList;
    }
    if lower.contains("link")
        || lower.contains("junction")
        || lower.contains("not a regular")
        || lower.contains("not a directory")
    {
        if is_folder {
            return Alert::NotOrdinaryFileFolder;
        }
        return Alert::NotOrdinaryFileWatchList;
    }
    if lower.contains("ordinary account")
        || lower.contains("untrusted account")
        || lower.contains("inherits permissions")
        || lower.contains("unexpected account")
        || lower.contains("grants no account access")
        || lower.contains("allows an unexpected")
        || lower.contains("owned by an untrusted")
    {
        if is_folder {
            return Alert::OtherAccountsCanChangeFolder;
        }
        return Alert::OtherAccountsCanChangeWatchList;
    }
    if lower.contains("access denied")
        || lower.contains("access is denied")
        || lower.contains("denied")
    {
        // `Alert::NeedsAdministrator` carries the refused path when one was named.
        return Alert::NeedsAdministrator {
            path: path_after_cannot(message),
        };
    }
    if lower.contains("cannot inspect")
        || lower.contains("cannot read")
        || lower.contains("cannot open")
        || lower.contains("could not be read")
    {
        // `Alert::CannotRead` carries the unreadable path when one was named.
        return Alert::CannotRead {
            path: path_after_cannot(message),
        };
    }
    if is_watch {
        return Alert::DamagedWatchList;
    }
    return Alert::Unknown;
}
