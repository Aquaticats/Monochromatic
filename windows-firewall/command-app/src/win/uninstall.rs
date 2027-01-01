//! What:
//!     The Windows work of removing wfwc:
//!     reading how many decisions exist,
//!     saying whether anything is on the PC,
//!     then stopping the service,
//!     deleting the right firewall rules,
//!     restoring recording,
//!     removing registry entries,
//!     PATH,
//!     data folder and programs.
//! Why:
//!     The command decides and writes screens while this file performs the whole idempotent removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function inventory(): Result<UninstallInventory, string>
//! export function removeEverything(keepDecisions: boolean): Result<UninstallSummary, string>
//! ```

/// What:
///     `std::path::PathBuf` owns the state and data folder paths removal reads.
/// Why:
///     Removal reads stored answers before deleting the folder that holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///     `crate::environment::ReadAnswer` is the command-side read reply kind.
/// Why:
///     The inventory tries the service's read channel first when it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadAnswer } from './environment.ts';
/// ```
use crate::environment::ReadAnswer;
/// What:
///     `crate::uninstall_plan::{ kind_counts, rule_belongs_to_ending_answer, rule_is_unknown_wfwc, rule_is_wfwc_own,
///     split_answers }` decide which rules go,
///     which are wfwc's own or unknown,
///     which answers last,
///     and which kinds of answers exist.
/// Why:
///     These choices are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { kindCounts, ruleBelongsToEndingAnswer, ruleIsUnknownWfwc, ruleIsWfwcOwn, splitAnswers } from './uninstall_plan.ts';
/// ```
use crate::uninstall_plan::{
    kind_counts,
    rule_belongs_to_ending_answer,
    rule_is_unknown_wfwc,
    rule_is_wfwc_own,
    split_answers,
};
/// What:
///     `crate::uninstall_types::{ DecisionsChoice, UninstallInventory }` are the inventory values.
/// Why:
///     The command reads one plain inventory value from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionsChoice, UninstallInventory } from './uninstall_types.ts';
/// ```
use crate::uninstall_types::{
    DecisionsChoice,
    UninstallInventory,
};
/// What:
///     `wfwc_rule_core::Rule` is one stored answer read from state or kept file.
/// Why:
///     Removal counts and splits stored answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Rule;
/// What:
///     `wfwc_service_messages::{ Request, Reply }` read the stored answers when the service runs.
/// Why:
///     An ordinary person asks the service rather than the protected state file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    Reply,
    Request,
};
/// What:
///     `wfwc_windows_access::{ FirewallRule, apply_firewall_changes, firewall_rules }`
///     read and change Windows Firewall rules.
/// Why:
///     Removal deletes only rules wfwc owns and never touches another rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, applyFirewallChanges, firewallRules } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    apply_firewall_changes,
    firewall_rules,
};

/// What:
///     `data_folder_path` returns `%ProgramData%\wfwc` from Windows' known-folder call.
/// Why:
///     Removal reads answers from the state file and checks whether the data folder exists,
///     and Windows names ProgramData rather than a user environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolderPath(): string
/// ```
fn data_folder_path() -> PathBuf {
    return crate::win::program_data_folder().join("wfwc");
}

/// What:
///     `data_folder_is_trusted` says whether only trusted accounts can change the given data folder.
/// Why:
///     Ordinary users may create a folder there that only looks like wfwc's,
///     so callers check the exact folder they read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolderIsTrusted(folder: string): boolean
/// ```
fn data_folder_is_trusted(folder: &std::path::Path) -> bool {
    return wfwc_windows_access::path_is_admin_only_folder(folder).unwrap_or(false);
}

/// What:
///     `state_file_path_in` returns the versioned state file inside one given data folder.
/// Why:
///     Production and each test read the state file from the folder they named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateFilePathIn(folder: string): string
/// ```
fn state_file_path_in(folder: &std::path::Path) -> PathBuf {
    return folder.join("service-state.json");
}

/// What:
///     `rules_from_state_text` pulls the rules array out of one state file text.
/// Why:
///     Only the answers are needed and other state fields may change between builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesFromStateText(text: string): Rule[]
/// ```
fn rules_from_state_text(text: &str) -> Vec<Rule> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(array) = value.get("rules").and_then(|rules| return rules.as_array()) else {
        return Vec::new();
    };
    let mut rules: Vec<Rule> = Vec::new();
    for item in array {
        let Ok(rule) = serde_json::from_value::<Rule>(item.clone()) else {
            continue;
        };
        rules.push(rule);
    }
    return rules;
}

/// What:
///     `rules_from_state_file` reads the service state file inside the given data folder when it is trusted.
/// Why:
///     Removal reads its stored answers from the exact folder the caller named,
///     so tests use a folder of their own and never the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesFromStateFile(folder: string): Rule[]
/// ```
fn rules_from_state_file(folder: &std::path::Path) -> Vec<Rule> {
    if !data_folder_is_trusted(folder) {
        return Vec::new();
    }
    let path: PathBuf = state_file_path_in(folder);
    let Ok(text) = std::fs::read_to_string(path.as_path()) else {
        return Vec::new();
    };
    return rules_from_state_text(text.as_str());
}

/// What:
///     `answers_for_inventory` reads answers from the service,
///     else from the state file,
///     else from the registry key for kept answers.
/// Why:
///     An ordinary person sees the count while the service runs,
///     and a later removal after keeping still sees the kept answers in the protected key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersForInventory(): Rule[]
/// ```
fn answers_for_inventory() -> Vec<Rule> {
    let request: Request = Request::ReadAnswers;
    let answer = crate::win::pipe_client::send_read(&request);
    // `if let` uses the service's answers when they arrive; the files are read otherwise.
    if let ReadAnswer::Value(Reply::Answers {
        list,
    }) = answer
    {
        let mut rules: Vec<Rule> = Vec::new();
        for view in list.answers {
            rules.push(view.rule);
        }
        return rules;
    }
    let data_folder: PathBuf = data_folder_path();
    let from_state: Vec<Rule> = rules_from_state_file(data_folder.as_path());
    if !from_state.is_empty() {
        return from_state;
    }
    return crate::win::kept_answers::read_kept_answers();
}

/// What:
///     `install_folder_exists` says whether the program folder is still on the PC.
/// Why:
///     The inventory decides whether there is anything to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installFolderExists(): boolean
/// ```
fn install_folder_exists() -> bool {
    return std::path::Path::new(crate::win::INSTALL_FOLDER).exists();
}

/// What:
///     `path_has_install_folder` says whether machine PATH still names the wfwc folder.
/// Why:
///     A leftover PATH entry counts as something to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathHasInstallFolder(): boolean
/// ```
fn path_has_install_folder() -> bool {
    let Ok((value, _)) = crate::win::setup_registry::read_machine_path() else {
        return false;
    };
    return crate::win::setup::path_has_folder(value.as_str());
}

/// What:
///     `any_wfwc_rules_exist` says whether Windows Firewall still holds a rule of wfwc's group.
/// Why:
///     Kept decisions and half setup rules count as something to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyWfwcRulesExist(): boolean
/// ```
fn any_wfwc_rules_exist() -> bool {
    let Ok(rules) = firewall_rules() else {
        return false;
    };
    for rule in &rules {
        if wfwc_windows_access::is_wfwc_rule(rule) {
            return true;
        }
    }
    return false;
}

/// What:
///     `count_answer_ids_from_rules` counts distinct wfwc answer ids still in Windows Firewall.
/// Why:
///     After a kill the service is stopped and an ordinary user cannot read the protected state,
///     so the rules still count the decisions the person had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countAnswerIdsFromRules(rules: FirewallRule[]): number
/// ```
fn count_answer_ids_from_rules(rules: &[FirewallRule]) -> usize {
    // `BTreeSet::new()` starts the unique answer id set empty.
    let mut ids: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for rule in rules {
        if !wfwc_windows_access::is_wfwc_rule(rule) {
            continue;
        }
        if let Some(id) = crate::uninstall_plan::answer_id_from_rule_name(rule.name.as_str()) {
            ids.insert(id);
        }
    }
    return ids.len();
}

/// What:
///     `inventory` observes what wfwc left on this PC before removal asks anything.
/// Why:
///     The command shows the count,
///     the ending answers and the blocked-outbound warning from this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inventory(): UninstallInventory
/// ```
pub fn inventory() -> UninstallInventory {
    let answers: Vec<Rule> = answers_for_inventory();
    let mut decisions_from_rules: usize = 0;
    if answers.is_empty()
        && let Ok(rules) = firewall_rules()
    {
        decisions_from_rules = count_answer_ids_from_rules(rules.as_slice());
    }
    let split = split_answers(answers.as_slice());
    let outbound_blocked: bool = wfwc_windows_access::firewall_policy_state()
        .map(|state| return !state.outbound_allows_without_rule)
        .unwrap_or(false);
    if answers.is_empty()
        && let Some(snapshot) = crate::win::uninstall_marker::read_removal_snapshot()
    {
        let decisions: usize = snapshot.decisions.max(decisions_from_rules);
        return UninstallInventory {
            decisions,
            ending: snapshot.ending,
            outbound_blocked: snapshot.outbound_blocked,
            kinds: snapshot.kinds,
            ending_kinds: snapshot.ending_kinds,
            has_anything: true,
        };
    }
    let has_anything: bool = install_folder_exists()
        || crate::win::uninstall_service::has_service()
        || crate::win::installed_apps::install_entry_exists()
        || path_has_install_folder()
        || crate::win::uninstall_service::event_source_exists()
        || data_folder_is_trusted(data_folder_path().as_path())
        || crate::win::uninstall_marker::is_removal_pending()
        || crate::win::kept_answers::kept_answers_present()
        || any_wfwc_rules_exist();
    let decisions: usize = if answers.is_empty() {
        decisions_from_rules
    } else {
        answers.len()
    };
    return UninstallInventory {
        decisions,
        ending: split.ending.len(),
        outbound_blocked,
        kinds: kind_counts(answers.as_slice()),
        ending_kinds: kind_counts(split.ending.as_slice()),
        has_anything,
    };
}

/// What:
///     `leftover_sentence_for_count` names older wfwc rules in one plain sentence.
/// Why:
///     These rules go on working after the removal,
///     and nobody else would tell the person about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverSentenceForCount(count: number): string
/// ```
fn leftover_sentence_for_count(count: usize) -> String {
    if count == 1 {
        return "1 older wfwc rule stays in Windows Firewall; wfwc can no longer change it."
            .to_string();
    }
    return format!(
        "{count} older wfwc rules stay in Windows Firewall; wfwc can no longer change them."
    );
}

/// What:
///     `remove_rules` deletes exactly the selected Windows rules and touches no other.
/// Why:
///     Deleted decisions are gone and rules wfwc did not make are never removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeRules(removals: FirewallRule[]): Result<void, string>
/// ```
fn remove_rules(removals: &[FirewallRule]) -> Result<(), String> {
    if removals.is_empty() {
        return Ok(());
    }
    apply_firewall_changes(&[], removals)
        .map_err(|error| return format!("cannot delete the wfwc firewall rules: {error}"))?;
    return Ok(());
}

/// What:
///     `perform_removal` runs every removal step in crash-safe order and reports what stayed.
/// Why:
///     Each step tolerates what is already gone,
///     so running `wfwc uninstall` again finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performRemoval(keepDecisions: boolean): Result<UninstallSummary, string>
/// ```
fn perform_removal(
    keep_decisions: bool
) -> Result<wfwc_rule_core::screen::UninstallSummary, String> {
    crate::win::uninstall_marker::mark_removal_started()?;
    let answers_before: Vec<Rule> = {
        let data_folder: PathBuf = data_folder_path();
        let from_state: Vec<Rule> = rules_from_state_file(data_folder.as_path());
        if data_folder_is_trusted(data_folder.as_path())
            && (!from_state.is_empty() || state_file_path_in(data_folder.as_path()).exists())
        {
            from_state
        } else {
            crate::win::kept_answers::read_kept_answers()
        }
    };
    let split_before = split_answers(answers_before.as_slice());
    let outbound_blocked: bool = wfwc_windows_access::firewall_policy_state()
        .map(|state| return !state.outbound_allows_without_rule)
        .unwrap_or(false);
    let kinds_before: wfwc_rule_core::screen::DecisionKinds =
        kind_counts(answers_before.as_slice());
    let ending_kinds_before: wfwc_rule_core::screen::DecisionKinds =
        kind_counts(split_before.ending.as_slice());
    crate::win::uninstall_marker::write_removal_snapshot(
        crate::win::uninstall_marker::RemovalSnapshot {
            decisions: answers_before.len(),
            ending: split_before.ending.len(),
            outbound_blocked,
            kinds: kinds_before,
            ending_kinds: ending_kinds_before,
        },
    );
    crate::win::uninstall_service::stop_and_delete_service()?;
    let answers: Vec<Rule> = answers_before;
    let existing: Vec<FirewallRule> = firewall_rules()
        .map_err(|error| return format!("cannot read Windows Firewall rules: {error}"))?;
    let split = split_answers(answers.as_slice());
    // `..UninstallSummary::default()` starts every other count at zero and without leftovers.
    let mut summary: wfwc_rule_core::screen::UninstallSummary =
        wfwc_rule_core::screen::UninstallSummary {
            had_decisions: !answers.is_empty(),
            outbound_blocked,
            ..wfwc_rule_core::screen::UninstallSummary::default()
        };
    if keep_decisions {
        let removals: Vec<FirewallRule> = existing
            .iter()
            .filter(|rule| {
                return rule_belongs_to_ending_answer(
                    rule.grouping.as_str(),
                    rule.name.as_str(),
                    split.ending.as_slice(),
                );
            })
            .cloned()
            .collect();
        remove_rules(removals.as_slice())?;
        crate::win::kept_answers::write_kept_answers(split.lasting.as_slice())?;
        summary.kept = split.lasting.len();
        summary.kept_folders =
            crate::uninstall_plan::count_folder_answers(split.lasting.as_slice());
        summary.ending_removed = split.ending.len();
        summary.ending_kinds = kind_counts(split.ending.as_slice());
        let unknown: Vec<FirewallRule> = existing
            .iter()
            .filter(|rule| {
                return rule_is_unknown_wfwc(
                    rule.grouping.as_str(),
                    rule.name.as_str(),
                    answers.as_slice(),
                );
            })
            .cloned()
            .collect();
        if !unknown.is_empty() {
            summary
                .leftovers
                .push(leftover_sentence_for_count(unknown.len()));
        }
    } else {
        let removals: Vec<FirewallRule> = existing
            .iter()
            .filter(|rule| return rule_is_wfwc_own(rule.grouping.as_str()))
            .cloned()
            .collect();
        remove_rules(removals.as_slice())?;
        crate::win::kept_answers::remove_kept_answers()?;
        summary.deleted = answers.len();
        summary.deleted_kinds = kind_counts(answers.as_slice());
        summary.kept = 0;
        summary.ending_removed = 0;
    }
    if let Some(note) = crate::win::uninstall_recording::restore_recording_after_removal() {
        summary.leftovers.push(note);
    }
    crate::win::uninstall_service::remove_event_source()?;
    crate::win::installed_apps::remove_install_entry()?;
    crate::win::uninstall_path::remove_install_folder_from_path()?;
    crate::win::uninstall_files::remove_data_folder()?;
    let files = crate::win::uninstall_files::remove_install_folder()?;
    summary.restart_copy = files.restart_copy;
    for note in files.leftovers {
        summary.leftovers.push(note);
    }
    crate::win::uninstall_marker::clear_removal_marker()?;
    return Ok(summary);
}

/// What:
///     `perform_uninstall` maps the removal result into the command's outcome kinds.
/// Why:
///     The raised copy and an already raised prompt share this one Windows removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performUninstall(keepDecisions: boolean): UninstallOutcome
/// ```
pub fn perform_uninstall(keep_decisions: bool) -> crate::uninstall_types::UninstallOutcome {
    // `match` wraps the summary or the failure text as the command's outcome.
    match perform_removal(keep_decisions) {
        Ok(summary) => return crate::uninstall_types::UninstallOutcome::Done(summary),
        Err(message) => return crate::uninstall_types::UninstallOutcome::Failed(message),
    }
}

/// What:
///     `choice_from_flag` turns removal's keep flag into the shared choice value.
/// Why:
///     One value names the choice across the command and the Windows file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choiceFromFlag(keep: boolean): DecisionsChoice
/// ```
pub fn choice_from_flag(keep: bool) -> DecisionsChoice {
    if keep {
        return DecisionsChoice::Keep;
    }
    return DecisionsChoice::Delete;
}

/// What:
///     `mod tests` declares the Windows controls for paths removal derives without the environment.
/// Why:
///     A person can set ProgramData for their own processes,
///     so removal must ask Windows for the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `uninstall_data_path_tests.rs` beside `uninstall.rs`.
/// ```
#[cfg(all(test, windows))]
#[path = "uninstall_data_path_tests.rs"]
mod tests;
