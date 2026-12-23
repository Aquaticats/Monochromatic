//! What:
//!     The file names of the older and new wfwc share,
//!     and the names old files keep after takeover.
//! Why:
//!     Takeover renames every older file it replaces so going back is possible,
//!     and the plan names those kept names before anything changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function keptOlderName(name: string): string
//! export const OLD_FILES_KEPT: string[]
//! ```

/// What:
///     `OLD_WATCHES_FILE` is the older version's folder watch list inside the data folder.
/// Why:
///     The older service read this version 1 JSON file and created its folder rules from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_WATCHES_FILE = "watches.json";
/// ```
pub const OLD_WATCHES_FILE: &str = "watches.json";
/// What:
///     `OLD_POLICY_BACKUP_FILE` is the older version's backup of the firewall defaults.
/// Why:
///     Going back to the older version needs its backup kept beside the watch list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_POLICY_BACKUP_FILE = "policy-backup.json";
/// ```
pub const OLD_POLICY_BACKUP_FILE: &str = "policy-backup.json";
/// What:
///     `OLD_LOGS_FOLDER` is the older version's log folder inside the data folder.
/// Why:
///     Its logs are kept renamed rather than deleted when the new version uses the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_LOGS_FOLDER = "logs";
/// ```
pub const OLD_LOGS_FOLDER: &str = "logs";
/// What:
///     `NEW_SERVICE_STATE_FILE` is the new service's one versioned state file.
/// Why:
///     Takeover writes the answers,
///     present files and wanted Windows rules into this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEW_SERVICE_STATE_FILE = "service-state.json";
/// ```
pub const NEW_SERVICE_STATE_FILE: &str = "service-state.json";
/// What:
///     `TAKEOVER_JOURNAL_FILE` records which takeover phase reached the disk.
/// Why:
///     A killed takeover reads this journal and continues from the phase it reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEOVER_JOURNAL_FILE = "takeover-state.json";
/// ```
pub const TAKEOVER_JOURNAL_FILE: &str = "takeover-state.json";
/// What:
///     `TAKEOVER_REPORT_FILE` holds what stayed and why after takeover.
/// Why:
///     The person can find every kept old rule and folder by name after takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEOVER_REPORT_FILE = "takeover-report.json";
/// ```
pub const TAKEOVER_REPORT_FILE: &str = "takeover-report.json";
/// What:
///     `SERVICE_PROGRAM_FILE` is the service executable name both versions use.
/// Why:
///     The service control manager stores this path and takeover replaces the file in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_PROGRAM_FILE = "wfwc-svc.exe";
/// ```
pub const SERVICE_PROGRAM_FILE: &str = "wfwc-svc.exe";
/// What:
///     `COMMAND_PROGRAM_FILE` is the command executable name both versions use.
/// Why:
///     Both versions install it beside the service executable in the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_PROGRAM_FILE = "wfwc.exe";
/// ```
pub const COMMAND_PROGRAM_FILE: &str = "wfwc.exe";
/// What:
///     `POPUP_PROGRAM_FILE` is the pop-up program the new service starts for a question.
/// Why:
///     Takeover puts it beside the service and command programs so setup completes in one window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPUP_PROGRAM_FILE = "wfwc-popup.exe";
/// ```
pub const POPUP_PROGRAM_FILE: &str = "wfwc-popup.exe";
/// What:
///     `KEPT_OLDER_SUFFIX` is appended to every older file kept for going back.
/// Why:
///     One fixed suffix from rule-core makes every kept file easy for takeover and the console to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_OLDER_SUFFIX = wfwcRuleCore.KEPT_OLDER_SUFFIX;
/// ```
pub const KEPT_OLDER_SUFFIX: &str = wfwc_rule_core::KEPT_OLDER_SUFFIX;

/// What:
///     `OLD_DATA_FOLDER_SDDL` is the protected data folder ACL the older version wrote.
/// Why:
///     Rollback restores the old folder rights so the old CLI can read its watch list again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_DATA_FOLDER_SDDL = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FR;;;BU)";
/// ```
pub const OLD_DATA_FOLDER_SDDL: &str = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FR;;;BU)";

/// What:
///     `kept_older_name` computes the renamed name of one older file or folder.
/// Why:
///     Plan,
///     rename and going-back instructions all use the same kept names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptOlderName(name: string): string { return name + KEPT_OLDER_SUFFIX; }
/// ```
pub fn kept_older_name(name: &str) -> String {
    return format!("{name}{KEPT_OLDER_SUFFIX}");
}

/// What:
///     `old_kept_names` lists every older name takeover keeps,
///     in report order.
/// Why:
///     The person sees the exact kept names before saying yes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldKeptNames(): string[] { return [keptOlderName("watches.json"), ...]; }
/// ```
pub fn old_kept_names() -> Vec<String> {
    // `vec!` builds the fixed list in the order the plan reports it.
    return vec![
        kept_older_name(OLD_WATCHES_FILE),
        kept_older_name(OLD_POLICY_BACKUP_FILE),
        kept_older_name(OLD_LOGS_FOLDER),
        kept_older_name(COMMAND_PROGRAM_FILE),
        kept_older_name(SERVICE_PROGRAM_FILE),
    ];
}
