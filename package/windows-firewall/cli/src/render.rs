//! Turning engine types into terminal output.
//!
//! Two output modes, everywhere: a human table and `--json`. The JSON shapes are
//! declared here as their own structs rather than by deriving `Serialize` on the
//! engine types, so that refactoring an internal type cannot silently change a
//! documented output format that someone is parsing.

use serde::Serialize;
use wfwc_core::backend::{ModifyState, ProfilePolicy};
use wfwc_core::model::Rule;

/// A rule as it appears in `--json` output. Field names are the contract.
#[derive(Serialize)]
pub struct RuleJson<'a> {
    pub id: Option<&'a str>,
    pub name: &'a str,
    pub direction: &'a str,
    pub action: &'a str,
    pub profiles: String,
    pub enabled: bool,
    pub program: Option<&'a str>,
    pub service: Option<&'a str>,
    pub group: &'a str,
    /// True when wfwc created this rule, i.e. when it is safe to modify.
    pub managed: bool,
}

pub fn rule_json(r: &Rule) -> RuleJson<'_> {
    RuleJson {
        id: r.id.as_deref(),
        name: &r.name,
        direction: r.direction.token(),
        action: r.action.token(),
        profiles: r.profiles.label(),
        enabled: r.enabled,
        program: r.program.as_deref(),
        service: r.service.as_deref(),
        group: &r.grouping,
        managed: r.is_wfwc_grouped(),
    }
}

#[derive(Serialize)]
pub struct PolicyJson {
    pub profile: String,
    pub enabled: bool,
    pub default_inbound: String,
    pub default_outbound: String,
}

pub fn policy_json(p: &ProfilePolicy) -> PolicyJson {
    PolicyJson {
        profile: p.profile.label(),
        enabled: p.enabled,
        default_inbound: p.default_inbound.token().to_lowercase(),
        default_outbound: p.default_outbound.token().to_lowercase(),
    }
}

/// Render rules as an aligned table.
///
/// Column widths are computed from the data rather than fixed, because a fixed
/// width either truncates real rule names or wastes half the terminal on a
/// machine whose names are all short.
pub fn rules_table(rules: &[Rule], show_group: bool) -> String {
    if rules.is_empty() {
        return "no rules matched".to_string();
    }

    let mut rows: Vec<Vec<String>> = Vec::with_capacity(rules.len() + 1);
    let mut header = vec![
        "ID".to_string(),
        "NAME".to_string(),
        "DIR".to_string(),
        "ACTION".to_string(),
        "PROFILES".to_string(),
        "ON".to_string(),
    ];
    if show_group {
        header.push("GROUP".to_string());
    }
    header.push("PROGRAM".to_string());
    rows.push(header);

    for r in rules {
        let mut row = vec![
            r.id.clone().unwrap_or_else(|| "-".to_string()),
            r.name.clone(),
            r.direction.token().to_string(),
            r.action.token().to_string(),
            r.profiles.label(),
            if r.enabled { "yes" } else { "no" }.to_string(),
        ];
        if show_group {
            // An empty group is extremely common on third-party rules; render it
            // as a dash so the column does not look like a rendering bug.
            row.push(if r.grouping.is_empty() {
                "-".to_string()
            } else {
                r.grouping.clone()
            });
        }
        row.push(match (&r.program, &r.service) {
            (Some(p), _) => p.clone(),
            // A rule with no program but a service name is service-scoped, which
            // is what `policy bootstrap` writes. Showing the service explains an
            // otherwise blank PROGRAM cell.
            (None, Some(s)) => format!("(service: {s})"),
            (None, None) => "(any)".to_string(),
        });
        rows.push(row);
    }

    align(&rows)
}

pub fn policy_table(policies: &[ProfilePolicy]) -> String {
    let mut rows = vec![vec![
        "PROFILE".to_string(),
        "FIREWALL".to_string(),
        "DEFAULT IN".to_string(),
        "DEFAULT OUT".to_string(),
    ]];
    for p in policies {
        rows.push(vec![
            p.profile.label(),
            if p.enabled { "on" } else { "OFF" }.to_string(),
            p.default_inbound.token().to_lowercase(),
            p.default_outbound.token().to_lowercase(),
        ]);
    }
    align(&rows)
}

pub fn modify_state_label(st: ModifyState) -> &'static str {
    match st {
        ModifyState::Ok => "local rule changes apply normally",
        ModifyState::GroupPolicyOverride => {
            "Group Policy controls this firewall — locally added rules will NOT be applied"
        }
        ModifyState::InboundBlocked => {
            "inbound is force-blocked by policy — inbound allow rules will NOT be applied"
        }
    }
}

/// Public wrapper so other commands can render their own tables with the same
/// column alignment.
pub fn align_rows(rows: &[Vec<String>]) -> String {
    align(rows)
}

/// Pad every column to the width of its widest cell, two spaces between.
///
/// Note this measures `chars()`, not display width, so a rule name containing
/// CJK or emoji will align slightly loosely. Correct handling means a
/// grapheme/width table, which is not worth a dependency for a column of
/// firewall rule names.
fn align(rows: &[Vec<String>]) -> String {
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut widths = vec![0usize; cols];
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.chars().count());
        }
    }

    let mut out = String::new();
    for row in rows {
        let last = row.len().saturating_sub(1);
        for (i, cell) in row.iter().enumerate() {
            if i == last {
                // Never pad the final column; trailing whitespace is noise when
                // the output is piped or copied.
                out.push_str(cell);
            } else {
                let pad = widths[i].saturating_sub(cell.chars().count());
                out.push_str(cell);
                out.push_str(&" ".repeat(pad + 2));
            }
        }
        out.push('\n');
    }
    out.pop();
    out
}
