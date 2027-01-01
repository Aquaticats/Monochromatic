//! What:
//!     Applying a batch of firewall rule changes,
//!     checking only the rules this call touched,
//!     and taking back only what this call changed when a step fails.
//! Why:
//!     Other programs may add,
//!     change or remove their own firewall rules at any moment,
//!     and wfwc must never report those changes as an error or undo them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyFirewallChanges(additions: FirewallRule[], removals: FirewallRule[]): void
//! ```

/// What:
///     `crate::com::ComApartment` and `create_in_process` make and release the COM objects.
/// Why:
///     Every batch change works inside one COM apartment with one firewall policy object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComApartment, createInProcess } from './com.ts';
/// ```
use crate::com::{
    ComApartment,
    create_in_process,
};
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A failed step keeps Windows' own message,
///     and taking back appends any rules left changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::firewall_change_check_windows::{ NameDeletionReport, take_back, verify_after_change }`
///     check touched rules and take back this call's own steps.
/// Why:
///     The batch orchestration delegates verification and rollback to one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NameDeletionReport, takeBack, verifyAfterChange } from './firewall_change_check_windows.ts';
/// ```
use crate::firewall_change_check_windows::{
    NameDeletionReport,
    select_present_indices,
    take_back,
    verify_after_change,
};
/// What:
///     `crate::firewall_netsh_windows::run_netsh_delete_script` runs netsh delete commands and returns their counts.
/// Why:
///     Planned name and exact netsh lines run in one call without a temporary file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runNetshDeleteScript } from './firewall_netsh_windows.ts';
/// ```
use crate::firewall_netsh_windows::run_netsh_delete_script;
/// What:
///     `crate::firewall_removal_plan::{ plan_removal, select_removal_indices, RemovalPlan }` choose name,
///     exact netsh or exact COM removal for each selected rule.
/// Why:
///     The planner groups by name and picks the fastest safe removal route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RemovalPlan, planRemoval, selectRemovalIndices } from './firewall_removal_plan.ts';
/// ```
use crate::firewall_removal_plan::{
    RemovalPlan,
    plan_removal,
    select_removal_indices,
};
/// What:
///     `crate::firewall_rollback::rollback_failure` extends the first error when taking back fails.
/// Why:
///     The error must keep the first Windows message and name any rule left changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollbackFailure } from './firewall_rollback.ts';
/// ```
use crate::firewall_rollback::rollback_failure;
/// What:
///     `crate::firewall_rule::FirewallRule` is the plain rule Windows stores.
/// Why:
///     Batch changes exchange plain rules with the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::FirewallRule;
/// What:
///     `crate::firewall_windows::{ add_rule_object, delete_rule_object, enumerate_objects, policy_rules }` read,
///     add and delete rule objects through COM.
/// Why:
///     The batch change reuses the one-rule COM helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addRuleObject, deleteRuleObject, enumerateObjects, policyRules } from './firewall_windows.ts';
/// ```
use crate::firewall_windows::{
    add_rule_object,
    delete_rule_object,
    enumerate_objects,
    policy_rules,
};
/// What:
///     `windows::Win32::NetworkManagement::WindowsFirewall::{ INetFwPolicy2, INetFwRules, NetFwPolicy2 }`
///     are the policy and rule collection COM types.
/// Why:
///     The batch change holds one policy and one rules collection across all steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows Firewall automation interfaces.
/// ```
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2,
    INetFwRules,
    NetFwPolicy2,
};

/// What:
///     `apply_firewall_changes` adds `additions` first and then removes `removals`,
///     checks only the rules it touched and takes back only what it changed on failure.
/// Why:
///     Foreign rules changed by other programs meanwhile are left alone and cause no error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyFirewallChanges(additions: FirewallRule[], removals: FirewallRule[]): void
/// ```
pub(crate) fn apply_firewall_changes(
    additions: &[FirewallRule],
    removals: &[FirewallRule],
) -> Result<(), AccessError> {
    return apply_firewall_changes_with_progress(additions, removals, &mut |_, _, _| {});
}

/// What:
///     `apply_firewall_changes_with_progress` does the same batch change and reports counts as values.
/// Why:
///     A long change shows how many rules were added or removed so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyFirewallChangesWithProgress(additions, removals, onProgress): void
/// ```
pub(crate) fn apply_firewall_changes_with_progress(
    additions: &[FirewallRule],
    removals: &[FirewallRule],
    on_progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), AccessError> {
    let _com: ComApartment = ComApartment::new()?;
    let policy: INetFwPolicy2 = create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")?;
    let rules: INetFwRules = policy_rules(&policy)?;
    let initial_objects = enumerate_objects(&policy)?;
    let initial_rules: Vec<FirewallRule> = initial_objects
        .iter()
        .map(|(_, read)| return read.clone())
        .collect();
    // Every removal is matched before any change so a missing rule fails with nothing changed.
    let selected_initial: Vec<usize> = if removals.is_empty() {
        Vec::new()
    } else {
        select_removal_indices(initial_rules.as_slice(), removals)?
    };
    let removal_values: Vec<FirewallRule> = selected_initial
        .iter()
        .map(|index| return initial_rules[*index].clone())
        .collect();
    // Additions happen first, so an old block still exists while a replacement allow is added.
    if !additions.is_empty() {
        on_progress("adding", 0, additions.len());
    }
    let mut added: Vec<FirewallRule> = Vec::new();
    for addition in additions {
        match add_rule_object(&rules, addition) {
            Ok(()) => {
                added.push(addition.clone());
                on_progress("added", added.len(), additions.len());
            }
            Err(error) => {
                let (left_added, left_removed) = take_back(
                    &policy,
                    &rules,
                    initial_rules.as_slice(),
                    added.as_slice(),
                    &[],
                );
                return Err(rollback_failure(error, &left_added, &left_removed));
            }
        }
    }
    let mut removed: Vec<FirewallRule> = Vec::new();
    let mut pre_rules: Vec<FirewallRule> = Vec::new();
    let mut selected_pre: Vec<usize> = Vec::new();
    let mut reports: Vec<NameDeletionReport> = Vec::new();
    if !removal_values.is_empty() {
        on_progress("removing", 0, removal_values.len());
        let pre_objects = match enumerate_objects(&policy) {
            Ok(found) => found,
            Err(error) => {
                let (left_added, left_removed) = take_back(
                    &policy,
                    &rules,
                    initial_rules.as_slice(),
                    added.as_slice(),
                    &[],
                );
                return Err(rollback_failure(error, &left_added, &left_removed));
            }
        };
        pre_rules = pre_objects
            .iter()
            .map(|(_, read)| return read.clone())
            .collect();
        selected_pre = select_present_indices(pre_rules.as_slice(), removal_values.as_slice());
        if !selected_pre.is_empty()
            && let Err(error) = remove_selected_rules(
                &rules,
                pre_rules.as_slice(),
                &pre_objects,
                selected_pre.as_slice(),
                &mut removed,
                &mut reports,
                &mut |gone| on_progress("removed", gone, removal_values.len()),
            )
        {
            let (left_added, left_removed) = take_back(
                &policy,
                &rules,
                initial_rules.as_slice(),
                added.as_slice(),
                removed.as_slice(),
            );
            return Err(rollback_failure(error, &left_added, &left_removed));
        }
        if removed.len() < removal_values.len() {
            // Somebody else removed the others meanwhile; they are gone all the same.
            on_progress("removed", removal_values.len(), removal_values.len());
        }
    }
    if let Err(error) = verify_after_change(
        &policy,
        &rules,
        initial_rules.as_slice(),
        removal_values.as_slice(),
        added.as_slice(),
        pre_rules.as_slice(),
        selected_pre.as_slice(),
        reports.as_slice(),
    ) {
        let (left_added, left_removed) = take_back(
            &policy,
            &rules,
            initial_rules.as_slice(),
            added.as_slice(),
            removed.as_slice(),
        );
        return Err(rollback_failure(error, &left_added, &left_removed));
    }
    return Ok(());
}

/// What:
///     `NETSH_DELETES_AT_ONCE` is how many delete commands one start of netsh gets.
/// Why:
///     Nothing can be counted while netsh works,
///     and with all 1856 commands of a taking over in one start the person saw "0 of 1856" for over a minute.
///     Removing 300 rules of one command each took about two seconds on a Windows Server 2025 guest on 2026-12-23,
///     so a portion of this size moves the count about every second,
///     and netsh starts seldom enough to cost little.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NETSH_DELETES_AT_ONCE = 100;
/// ```
const NETSH_DELETES_AT_ONCE: usize = 100;

/// What:
///     `remove_selected_rules` plans and runs the selected existing rules' removals.
///     `removed` receives every intended rule this call removed;
///     reports hold netsh name line counts;
///     `on_removed` hears after each portion how many rules are gone.
/// Why:
///     One entry point executes exact COM deletions and the netsh commands for the rest,
///     and a long removal can be followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeSelectedRules(rules, allRules, objects, selected, removed, reports,
///   onRemoved: (gone: number) => void): void
/// ```
pub(crate) fn remove_selected_rules(
    rules: &INetFwRules,
    all_rules: &[FirewallRule],
    objects: &[(
        windows::Win32::NetworkManagement::WindowsFirewall::INetFwRule,
        FirewallRule,
    )],
    selected: &[usize],
    removed: &mut Vec<FirewallRule>,
    reports: &mut Vec<NameDeletionReport>,
    on_removed: &mut dyn FnMut(usize),
) -> Result<(), AccessError> {
    let plan: RemovalPlan = plan_removal(all_rules, selected);
    for index in &plan.exact_indices {
        let Some((object, _)) = objects.get(*index) else {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("rule position {index} has no COM object"),
            ));
        };
        delete_rule_object(rules, object, all_rules[*index].name.as_str())?;
        removed.push(all_rules[*index].clone());
        on_removed(removed.len());
    }
    // `chunks` splits the commands into portions, so that the caller can count between them.
    for portion in plan.netsh_deletes().chunks(NETSH_DELETES_AT_ONCE) {
        let lines: Vec<String> = portion
            .iter()
            .map(|delete| return delete.line.clone())
            .collect();
        run_netsh_delete_script(lines.as_slice())?;
        for delete in portion {
            for index in &delete.indices {
                removed.push(all_rules[*index].clone());
            }
        }
        on_removed(removed.len());
    }
    for delete in &plan.name_deletes {
        reports.push(NameDeletionReport {
            name: delete.name.clone(),
        });
    }
    return Ok(());
}
