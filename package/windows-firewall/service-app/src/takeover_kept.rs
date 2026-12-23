//! What:
//!     Reading the trusted takeover report into the plain reasons the service hands over the read pipe.
//! Why:
//!     Only administrators and the service may read the data folder,
//!     so an ordinary signed-in person gets these values from the service instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function parseTakeoverKept(text: string): TakeoverKeptView | null
//! export function trustedTakeoverKept(trust: WatchFileTrust, text: string | null): TakeoverKeptView
//! ```

/// What:
///     `serde::Deserialize` turns the report JSON into the report entries after trust passed.
/// Why:
///     A missing or made-up report must become no reasons rather than stop the service or a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` with a schema.
/// ```
use serde::Deserialize;
/// What:
///     `crate::other_rule::other_rule_from_firewall` copies a plain Windows rule into the message shape.
/// Why:
///     The report stores the rule in its plain JSON fields and the read reply carries the shared rule shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherRuleFromFirewall } from './other_rule.ts';
/// ```
use crate::other_rule::other_rule_from_firewall;
/// What:
///     `crate::takeover_coverage::{ RULE_DIFFERS_REASON, RULE_DISABLED_REASON, RULE_IN_ONLY_REASON, RULE_NETWORKS_REASON, RULE_NOT_COVERED_REASON, RULE_NOT_PROGRAM_REASON, RULE_ORPHAN_WATCH_REASON, RULE_SERVICE_REASON, RULE_UNEXPRESSIBLE_REASON }`
///     are the rule reasons the take-over writes into its report.
/// Why:
///     One mapping from those report words to plain reason kinds keeps the service and screens agreeing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RULE_SERVICE_REASON, ... } from './takeover_coverage.ts';
/// ```
use crate::takeover_coverage::{
    RULE_DIFFERS_REASON,
    RULE_DISABLED_REASON,
    RULE_IN_ONLY_REASON,
    RULE_NETWORKS_REASON,
    RULE_NOT_COVERED_REASON,
    RULE_NOT_PROGRAM_REASON,
    RULE_ORPHAN_WATCH_REASON,
    RULE_SERVICE_REASON,
    RULE_UNEXPRESSIBLE_REASON,
};
/// What:
///     `crate::takeover_origin::{ RULE_UNREADABLE_DESCRIPTION_REASON, RULE_UNREADABLE_NAME_REASON }`
///     are the reasons for an older rule whose identity could not be read.
/// Why:
///     Those report words also become plain sentences on the command screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RULE_UNREADABLE_DESCRIPTION_REASON, RULE_UNREADABLE_NAME_REASON } from './takeover_origin.ts';
/// ```
use crate::takeover_origin::{
    RULE_UNREADABLE_DESCRIPTION_REASON,
    RULE_UNREADABLE_NAME_REASON,
};
/// What:
///     `crate::takeover_plan_folders::{ FOLDER_DEPTH_REASON, FOLDER_DUPLICATE_REASON, FOLDER_EXCLUDES_REASON, FOLDER_EXT_REASON, FOLDER_FLAT_REASON, FOLDER_IN_ONLY_REASON, FOLDER_NETWORKS_REASON, FOLDER_NO_DIRECTIONS_REASON, FOLDER_NO_ID_REASON, FOLDER_OFF_REASON }`
///     are the folder reasons the take-over writes into its report.
/// Why:
///     The folder words map to their own plain reason kinds so a folder sentence names the folder's problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_OFF_REASON, ... } from './takeover_plan_folders.ts';
/// ```
use crate::takeover_plan_folders::{
    FOLDER_DEPTH_REASON,
    FOLDER_DUPLICATE_REASON,
    FOLDER_EXCLUDES_REASON,
    FOLDER_EXT_REASON,
    FOLDER_FLAT_REASON,
    FOLDER_IN_ONLY_REASON,
    FOLDER_NETWORKS_REASON,
    FOLDER_NO_DIRECTIONS_REASON,
    FOLDER_NO_ID_REASON,
    FOLDER_OFF_REASON,
};
/// What:
///     `crate::takeover_programs::PROGRAM_MULTIPLE_REASON` is the reason for conflicting older program decisions.
/// Why:
///     Those rules stay and show why both were left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROGRAM_MULTIPLE_REASON } from './takeover_programs.ts';
/// ```
use crate::takeover_programs::PROGRAM_MULTIPLE_REASON;
/// What:
///     `crate::takeover_report::{ KeptFolderReport, KeptRuleReport }` are the report entry types.
/// Why:
///     The trusted report text is parsed into these entries before mapping to message values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeptFolderReport, KeptRuleReport } from './takeover_report.ts';
/// ```
use crate::takeover_report::{
    KeptFolderReport,
    KeptRuleReport,
};
/// What:
///     `crate::takeover_stored_rule::StoredFirewallRule` converts back to a plain Windows rule.
/// Why:
///     The kept rule's exact fields become the shared message rule for matching.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredFirewallRule } from './takeover_stored_rule.ts';
/// ```
use crate::takeover_stored_rule::StoredFirewallRule;
/// What:
///     `crate::takeover_trust::{ WatchFileTrust, check_takeover_record_trust }` are the pure trust facts and decision.
/// Why:
///     The report counts only when its owner,
///     rights and links pass the same check the take-over uses for its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchFileTrust, checkTakeoverRecordTrust } from './takeover_trust.ts';
/// ```
use crate::takeover_trust::{
    WatchFileTrust,
    check_takeover_record_trust,
};
/// What:
///     `wfwc_rule_core::left_alone::LeftAloneReason` is the plain reason kind the command screens render.
/// Why:
///     The report's inside words never cross the pipe to the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneReason } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::left_alone::LeftAloneReason;
/// What:
///     `wfwc_service_messages::{ KeptFolderView, KeptRuleView, TakeoverKeptView }` are the read reply values.
/// Why:
///     The service core stores and sends exactly these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeptFolderView, KeptRuleView, TakeoverKeptView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    KeptFolderView,
    KeptRuleView,
    TakeoverKeptView,
};
/// What:
///     `wfwc_windows_access::FirewallRule` is the plain Windows rule shape for conversion.
/// Why:
///     Stored report rules convert through this shape into the shared message rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

/// What:
///     `TakeoverKeptFile` is the two report lists this service reads from the whole report JSON.
/// Why:
///     Deserializing only these fields ignores the other plan numbers while keeping unknown fields harmless.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverKeptFile = { kept?: KeptRuleReport[]; kept_folders?: KeptFolderReport[] };
/// ```
#[derive(Deserialize)]
struct TakeoverKeptFile {
    /// Every older rule the take-over left alone.
    #[serde(default)]
    kept: Vec<KeptRuleReport>,
    /// Every older folder the take-over left alone.
    #[serde(default)]
    kept_folders: Vec<KeptFolderReport>,
}

/// What:
///     `left_alone_reason_from_report` maps one report reason sentence to its plain reason kind.
/// Why:
///     Both current report words and the short inside names a made-up or older report may use become safe sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneReasonFromReport(reason: string): LeftAloneReason
/// ```
pub fn left_alone_reason_from_report(reason: &str) -> LeftAloneReason {
    // `trim` ignores surrounding spaces from hand-edited or legacy report text.
    let text: &str = reason.trim();
    // `match` maps each exact report wording and its short alias to one reason kind.
    match text {
        RULE_SERVICE_REASON | "service-tied" | "service_tied" => {
            return LeftAloneReason::ServiceTied;
        }
        RULE_DISABLED_REASON | "rule-disabled" | "rule_disabled" => {
            return LeftAloneReason::SwitchedOff;
        }
        RULE_NETWORKS_REASON | "some-networks" | "some_networks" => {
            return LeftAloneReason::SomeNetworks;
        }
        RULE_IN_ONLY_REASON | "incoming-only" | "incoming_only" => {
            return LeftAloneReason::IncomingOnly;
        }
        RULE_UNEXPRESSIBLE_REASON | "unexpressible" => {
            return LeftAloneReason::Unexpressible;
        }
        RULE_NOT_PROGRAM_REASON | "not-program" | "not_program" => {
            return LeftAloneReason::NotSingleProgram;
        }
        RULE_NOT_COVERED_REASON | "not-covered" | "not_covered" => {
            return LeftAloneReason::NotCovered;
        }
        RULE_DIFFERS_REASON | "differs" | "changed" => {
            return LeftAloneReason::ChangedInWindows;
        }
        RULE_ORPHAN_WATCH_REASON | "orphan-watch" | "orphan_watch" => {
            return LeftAloneReason::OrphanFolder;
        }
        PROGRAM_MULTIPLE_REASON | "multiple-decisions" | "multiple_decisions" => {
            return LeftAloneReason::ConflictingDecisions;
        }
        RULE_UNREADABLE_NAME_REASON | "unreadable-name" | "unreadable_name" => {
            return LeftAloneReason::UnreadableName;
        }
        RULE_UNREADABLE_DESCRIPTION_REASON | "unreadable-description" | "unreadable_description" => {
            return LeftAloneReason::UnreadableDescription;
        }
        FOLDER_OFF_REASON | "folder-off" | "folder_off" => {
            return LeftAloneReason::FolderSwitchedOff;
        }
        FOLDER_EXCLUDES_REASON | "folder-excludes" | "folder_excludes" => {
            return LeftAloneReason::FolderExceptions;
        }
        FOLDER_DEPTH_REASON | "folder-depth" | "folder_depth" => {
            return LeftAloneReason::FolderDepthLimit;
        }
        FOLDER_FLAT_REASON | "folder-flat" | "folder_flat" => {
            return LeftAloneReason::FolderTopOnly;
        }
        FOLDER_EXT_REASON | "folder-ext" | "folder_ext" => {
            return LeftAloneReason::FolderOtherFiles;
        }
        FOLDER_NETWORKS_REASON | "folder-networks" | "folder_networks" => {
            return LeftAloneReason::FolderSomeNetworks;
        }
        FOLDER_IN_ONLY_REASON | "folder-in-only" | "folder_in_only" => {
            return LeftAloneReason::FolderIncomingOnly;
        }
        FOLDER_NO_DIRECTIONS_REASON | "folder-no-directions" | "folder_no_directions" => {
            return LeftAloneReason::FolderNoDirection;
        }
        FOLDER_DUPLICATE_REASON | "folder-duplicate" | "folder_duplicate" => {
            return LeftAloneReason::FolderDuplicate;
        }
        FOLDER_NO_ID_REASON | "folder-no-id" | "folder_no_id" => {
            return LeftAloneReason::FolderNoId;
        }
        _ => return LeftAloneReason::Unknown,
    }
}

/// What:
///     `parse_takeover_kept` turns report JSON text into the read reply values.
/// Why:
///     A malformed or made-up report yields `None` so the caller shows nothing instead of failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTakeoverKept(text: string): TakeoverKeptView | null
/// ```
pub fn parse_takeover_kept(text: &str) -> Option<TakeoverKeptView> {
    // `serde_json::from_str` returns the parsed lists or a plain parse error.
    let parsed: TakeoverKeptFile = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => return None,
    };
    // `Vec::new()` starts the reply's rule list empty.
    let mut rules: Vec<KeptRuleView> = Vec::new();
    for entry in parsed.kept {
        let rule: Option<wfwc_service_messages::OtherRule> = match entry.rule {
            Some(stored) => {
                let plain: FirewallRule = FirewallRule::from(&stored);
                // `Some(...)` wraps the converted rule for exact comparison in the command.
                Some(other_rule_from_firewall(&plain))
            }
            None => None,
        };
        rules.push(KeptRuleView {
            name: entry.name,
            program: entry.program,
            reason: left_alone_reason_from_report(entry.reason.as_str()),
            rule,
        });
    }
    // `Vec::new()` starts the reply's folder list empty.
    let mut folders: Vec<KeptFolderView> = Vec::new();
    for entry in parsed.kept_folders {
        folders.push(KeptFolderView {
            id: entry.id,
            root: entry.root,
            reason: left_alone_reason_from_report(entry.reason.as_str()),
        });
    }
    // `Some(...)` wraps the parsed reply when the report was valid JSON of this shape.
    return Some(TakeoverKeptView {
        rules,
        folders,
    });
}

/// What:
///     `trusted_takeover_kept` returns the report values only when trust passes and the text parses.
/// Why:
///     A missing,
///     unreadable or made-up report never breaks the service and never shows reasons,
///     and a report ordinary accounts could change never counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trustedTakeoverKept(trust: WatchFileTrust, text: string | null): TakeoverKeptView
/// ```
pub fn trusted_takeover_kept(
    trust: &WatchFileTrust,
    text: Option<&str>,
) -> TakeoverKeptView {
    // `!problems.is_empty()` treats any failed owner, rights or link fact as no report.
    if !check_takeover_record_trust(trust).is_empty() {
        return TakeoverKeptView::default();
    }
    let Some(report_text) = text else {
        return TakeoverKeptView::default();
    };
    // `unwrap_or_default` turns a malformed report into empty lists rather than an error.
    return parse_takeover_kept(report_text).unwrap_or_default();
}

/// Declares the sidecar tests for trusted report parsing.
#[cfg(test)]
#[path = "takeover_kept_tests.rs"]
mod tests;
