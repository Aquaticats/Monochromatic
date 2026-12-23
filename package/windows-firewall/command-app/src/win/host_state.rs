//! What:
//!     Loading and saving one person's state and copying Windows rules.
//! Why:
//!     The host reads and writes only this signed-in person's local file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function loadPersonState(): PersonState
//! export function savePersonState(state: PersonState): void
//! export function otherRuleFromFirewall(rule: FirewallRule): OtherRule
//! ```

/// What:
///     `crate::saved::{ PersonState, decode_person_state, encode_person_state }` are the saved person values.
/// Why:
///     The host loads and saves this person's list and last change as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PersonState, decodePersonState, encodePersonState } from './saved.ts';
/// ```
use crate::saved::{
    PersonState,
    decode_person_state,
    encode_person_state,
};
/// What:
///     `wfwc_service_messages::OtherRule` is the serializable message shape.
/// Why:
///     Rules read from Windows cross to the commands in the message shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;
/// What:
///     `wfwc_windows_access::FirewallRule` is one Windows firewall rule,
///     and `firewall_rules_with_policy` reads every local rule and policy rule with its flag.
/// Why:
///     Windows access returns rules in this shape before copying,
///     and commands need policy rules beside local rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, firewallRulesWithPolicy } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    firewall_rules_with_policy,
};

/// What:
///     `person_file` returns `%LOCALAPPDATA%\wfwc\person.json`.
/// Why:
///     Only this signed-in person can write under their own local application folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function personFile(): string { return path.join(knownFolder('LocalAppData'), 'wfwc', 'person.json'); }
/// ```
fn person_file() -> Option<std::path::PathBuf> {
    let folder: std::path::PathBuf = crate::win::local_app_data_folder()?;
    return Some(folder.join("wfwc").join("person.json"));
}

/// What:
///     `load_person_state` reads this person's saved state or starts empty.
/// Why:
///     A first command on a PC begins with no last shown list and no last change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadPersonState(): PersonState
/// ```
pub(super) fn load_person_state() -> PersonState {
    let Some(path) = person_file() else {
        return PersonState::default();
    };
    let text_result = std::fs::read_to_string(path.as_path());
    // `match` parses saved text or returns empty state.
    match text_result {
        Ok(text) => return decode_person_state(text.as_str()),
        Err(_) => return PersonState::default(),
    }
}

/// What:
///     `save_person_state` writes the person's state through a new file beside it and a rename.
/// Why:
///     A killed command leaves the old saved state whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function savePersonState(state: PersonState): void
/// ```
pub(super) fn save_person_state(state: &PersonState) {
    let Some(path) = person_file() else {
        return;
    };
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let Ok(text) = encode_person_state(state) else {
        return;
    };
    let new_path: std::path::PathBuf = path.with_extension("json.new");
    if std::fs::write(new_path.as_path(), text).is_err() {
        return;
    }
    let _ = std::fs::rename(new_path.as_path(), path.as_path());
}

/// What:
///     `other_rule_from_firewall` copies a Windows firewall rule into the serializable message shape.
/// Why:
///     The commands read and change other rules through the message shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleFromFirewall(rule: FirewallRule, managed: boolean): OtherRule
/// ```
pub(super) fn other_rule_from_firewall(
    rule: &FirewallRule,
    managed: bool,
) -> OtherRule {
    // `disk_case_path` spells the rule's program path as Windows writes it on disk.
    let application_name: String =
        wfwc_windows_access::disk_case_path(rule.application_name.as_str());
    return OtherRule {
        name: rule.name.clone(),
        description: rule.description.clone(),
        grouping: rule.grouping.clone(),
        managed,
        application_name,
        service_name: rule.service_name.clone(),
        protocol: rule.protocol,
        local_ports: rule.local_ports.clone(),
        remote_ports: rule.remote_ports.clone(),
        local_addresses: rule.local_addresses.clone(),
        remote_addresses: rule.remote_addresses.clone(),
        icmp_types_and_codes: rule.icmp_types_and_codes.clone(),
        interface_types: rule.interface_types.clone(),
        interfaces: rule.interfaces.clone(),
        direction: rule.direction,
        action: rule.action,
        networks: rule.networks,
        enabled: rule.enabled,
        edge_traversal: rule.edge_traversal,
        edge_traversal_options: rule.edge_traversal_options,
        package_id: rule.package_id.clone(),
        user_owner: rule.user_owner.clone(),
        user_authorized: rule.user_authorized.clone(),
        remote_users_authorized: rule.remote_users_authorized.clone(),
        remote_machines_authorized: rule.remote_machines_authorized.clone(),
        secure_flags: rule.secure_flags,
    };
}

/// What:
///     `all_other_rules` reads every local and policy rule and copies it into the message shape.
/// Why:
///     Commands see policy rules with their managed flag
///     while the host trait method stays one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allOtherRules(): OtherRule[]
/// ```
pub(super) fn all_other_rules() -> Result<Vec<OtherRule>, String> {
    let rules: Vec<(FirewallRule, bool)> =
        firewall_rules_with_policy().map_err(|error| return error.to_string())?;
    let mut converted: Vec<OtherRule> = Vec::new();
    for (rule, managed) in &rules {
        converted.push(other_rule_from_firewall(rule, *managed));
    }
    return Ok(converted);
}
