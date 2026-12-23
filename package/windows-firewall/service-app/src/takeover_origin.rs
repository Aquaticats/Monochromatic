//! What:
//!     Reading which older folder or single-program decision one Windows rule came from.
//! Why:
//!     Every older `wfwc` rule is either tied to a folder watch id,
//!     to a manual program decision,
//!     or unreadable and therefore left alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function classifyOldOrigin(rule: FirewallRule): RuleOrigin
//! ```

/// What:
///     `crate::takeover_old::{ parse_old_meta, parse_old_rule_id }` read the older identity words.
/// Why:
///     The name carries the twelve-hex id and the description carries the folder id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseOldMeta, parseOldRuleId } from './takeover_old';
/// ```
use crate::takeover_old::{
    parse_old_meta,
    parse_old_rule_id,
};
/// What:
///     `wfwc_windows_access::{ FirewallRule, is_wfwc_rule }` are the plain rule and its group test.
/// Why:
///     Only rules in the wfwc group belong to the older version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, isWfwcRule } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    is_wfwc_rule,
};

/// What:
///     `RULE_UNREADABLE_NAME_REASON` says an older rule's name carries no twelve-hex id.
/// Why:
///     Coverage and the later reason translation name this same report reason.
pub const RULE_UNREADABLE_NAME_REASON: &str =
    "its display name does not carry an older wfwc id";
/// What:
///     `RULE_UNREADABLE_DESCRIPTION_REASON` says an older rule's description is not older metadata.
/// Why:
///     Coverage and the later reason translation name this same report reason.
pub const RULE_UNREADABLE_DESCRIPTION_REASON: &str =
    "its description is not readable older wfwc metadata";

/// What:
///     `RuleOrigin` says where one Windows rule came from in the older version.
/// Why:
///     Folder rules and single-program rules take different takeover paths and unreadable rules stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleOrigin =
///   | { kind: 'foreign' } | { kind: 'unreadable'; reason: string }
///   | { kind: 'watch'; id: string; watch_id: string } | { kind: 'manual'; id: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleOrigin {
    /// A rule from another program or Windows,
    /// never touched.
    Foreign,
    /// A wfwc-grouped rule whose name or description cannot be read as the older format.
    Unreadable {
        /// Why the older identity could not be read.
        reason: String,
    },
    /// A rule the older version made for one folder watch.
    Watch {
        /// The id written in the rule's display name.
        id: String,
        /// The folder watch id written in the rule's description.
        watch_id: String,
    },
    /// A rule a person made for one program or port in the older version.
    Manual {
        /// The id written in the rule's display name.
        id: String,
    },
}

/// What:
///     `classify_old_origin` reads one Windows rule's older identity without changing anything.
/// Why:
///     The classification is the first step for every old rule and needs no Windows call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyOldOrigin(rule: FirewallRule): RuleOrigin
/// ```
pub fn classify_old_origin(rule: &FirewallRule) -> RuleOrigin {
    if !is_wfwc_rule(rule) {
        return RuleOrigin::Foreign;
    }
    // `parse_old_rule_id` returns `Option`; `let Some` extracts the id or keeps an unreadable rule.
    let Some(id) = parse_old_rule_id(rule.name.as_str()) else {
        return RuleOrigin::Unreadable {
            reason: RULE_UNREADABLE_NAME_REASON.to_string(),
        };
    };
    // `parse_old_meta` extracts the JSON description or reports the rule as unreadable.
    let Some(meta) = parse_old_meta(rule.description.as_str()) else {
        return RuleOrigin::Unreadable {
            reason: RULE_UNREADABLE_DESCRIPTION_REASON.to_string(),
        };
    };
    if meta.k == "watch" {
        // `unwrap_or_default` keeps an empty owner id, which coverage treats as no matching watch.
        let watch_id: String = meta.w.unwrap_or_default();
        return RuleOrigin::Watch {
            id,
            watch_id,
        };
    }
    return RuleOrigin::Manual {
        id,
    };
}
