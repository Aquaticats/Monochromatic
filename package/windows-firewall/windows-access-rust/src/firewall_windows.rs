//! What:
//!     Reading,
//!     adding,
//!     deleting and batch-changing Windows Firewall rules through COM.
//! Why:
//!     Windows addresses rules by a non-unique display name,
//!     so deleting exactly one rule renames that object to a temporary unique name first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function firewallRules(): FirewallRule[]
//! export function addFirewallRule(rule: FirewallRule): void
//! export function deleteFirewallRule(rule: FirewallRule): void
//! export function applyFirewallChanges(additions: FirewallRule[], removals: FirewallRule[]): void
//! ```

/// What:
///     `std::collections::HashMap` maps one value to a list,
///     without ordering.
///     Its sibling `BTreeMap` needs an order the rule type does not define.
/// Why:
///     Batch removal groups existing rule objects by their exact plain rule value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`.
/// ```
use std::collections::HashMap;
/// What:
///     `std::sync::atomic::{ AtomicU64, Ordering }` gives each temporary deleting name a new number.
/// Why:
///     Many deletions in one process must never reuse a rule name still on the PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextDeleteId = 0n;
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// What:
///     `crate::com::{ ComApartment, create_in_process, windows_error }` set up COM and map errors.
/// Why:
///     Every function here needs this thread's apartment and Windows' message on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComApartment, createInProcess, windowsError } from './com.ts';
/// ```
use crate::com::{
    ComApartment,
    create_in_process,
    windows_error,
};
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     Every COM failure keeps the operation and Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::firewall_properties_com::{ read_rule_object, write_rule_properties }`
///     read and write every property of one COM rule object.
/// Why:
///     Reading and writing all properties is shared by add,
///     delete and batch changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRuleObject, writeRuleProperties } from './firewall_properties_com.ts';
/// ```
use crate::firewall_properties_com::{
    read_rule_object,
    write_rule_properties,
};
/// What:
///     `crate::firewall_rollback::rollback_failure` extends the first error when taking back fails.
/// Why:
///     The caller must hear which rules Windows still holds changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollbackFailure } from './firewall_rollback.ts';
/// ```
use crate::firewall_rollback::rollback_failure;
/// What:
///     `crate::firewall_rule::FirewallRule` is the plain rule Windows stores.
/// Why:
///     Public functions exchange plain firewall rules with no COM object inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::FirewallRule;
/// What:
///     `windows::Win32::Foundation::{ S_OK }` is the success HRESULT `IEnumVARIANT::Next` returns for an item.
/// Why:
///     `Next` returns S_FALSE as success at the end,
///     so S_OK is the only "one item" result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S_OK = 0;
/// ```
use windows::Win32::Foundation::S_OK;
/// What:
///     `windows::Win32::NetworkManagement::WindowsFirewall::{ INetFwPolicy2, INetFwRule, INetFwRules, NetFwPolicy2, NetFwRule }`
///     are the firewall policy,
///     rule collection and rule coclasses.
/// Why:
///     The COM automation API reads and changes the local firewall policy through these objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows Firewall automation interfaces.
/// ```
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2,
    INetFwRule,
    INetFwRules,
    NetFwPolicy2,
    NetFwRule,
};
/// What:
///     `windows::Win32::System::Com::IDispatch` is the automation interface each rule variant holds.
/// Why:
///     `INetFwRule` is reached by querying IDispatch that `IEnumVARIANT::Next` fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to IDispatch.
/// ```
use windows::Win32::System::Com::IDispatch;
/// What:
///     `windows::Win32::System::Ole::IEnumVARIANT` walks the rule collection one variant at a time.
/// Why:
///     `INetFwRules` has no Rust iterator,
///     so enumeration drives IEnumVARIANT by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to OLE's variant enumerator.
/// ```
use windows::Win32::System::Ole::IEnumVARIANT;
/// What:
///     `windows::Win32::System::Variant::VARIANT` holds one rule interface from the enumerator.
/// Why:
///     `IEnumVARIANT::Next` writes into a VARIANT that is then queried for IDispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to the OLE VARIANT union.
/// ```
use windows::Win32::System::Variant::VARIANT;
/// What:
///     `windows::core::{ BSTR, Interface, IUnknown }` convert names and query interfaces.
/// Why:
///     Remove takes a BSTR name and the enumerator and rule interface need interface queries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI string and interface helpers.
/// ```
use windows::core::{
    BSTR,
    IUnknown,
    Interface,
};

/// What:
///     `NEXT_DELETE_ID` numbers temporary deleting names inside this process.
/// Why:
///     Two deletions in one process must never pick the same temporary name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextDeleteId = 0n;
/// ```
static NEXT_DELETE_ID: AtomicU64 = AtomicU64::new(0);

/// What:
///     `firewall_rules` reads every rule in the local firewall policy,
///     with every property,
///     in the order Windows yields them.
/// Why:
///     The service reads all rules once to tell wfwc's own rules from others and plan changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallRules(): FirewallRule[]
/// ```
pub fn firewall_rules() -> Result<Vec<FirewallRule>, AccessError> {
    // `ComApartment::new` initializes COM on this thread; its drop uninitializes it.
    let _com: ComApartment = ComApartment::new()?;
    let policy: INetFwPolicy2 = create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")?;
    // `enumerate_objects` returns each COM object beside its plain properties.
    let objects: Vec<(INetFwRule, FirewallRule)> = enumerate_objects(&policy)?;
    // `Vec::new()` starts an empty owned list of plain firewall rules.
    let mut rules: Vec<FirewallRule> = Vec::new();
    for (_, read) in objects {
        rules.push(read);
    }
    return Ok(rules);
}

/// What:
///     `add_firewall_rule` creates one rule object with every property and adds it to Windows.
///     `&FirewallRule` lends the wanted properties without taking ownership.
/// Why:
///     A new wfwc answer and a restored deleted rule both become one rule object here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addFirewallRule(rule: FirewallRule): void
/// ```
pub fn add_firewall_rule(rule: &FirewallRule) -> Result<(), AccessError> {
    let _com: ComApartment = ComApartment::new()?;
    let policy: INetFwPolicy2 = create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")?;
    // `rules_collection` is the live collection every add goes into.
    let rules: INetFwRules = policy_rules(&policy)?;
    return add_rule_object(&rules, rule);
}

/// What:
///     `delete_firewall_rule` removes exactly one rule whose every property equals `rule`,
///     even when another rule has the same display name.
///     `&FirewallRule` lends the matching properties.
/// Why:
///     Two rules can share a name,
///     and Windows' Remove by name cannot tell them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteFirewallRule(rule: FirewallRule): void
/// ```
pub fn delete_firewall_rule(rule: &FirewallRule) -> Result<(), AccessError> {
    let _com: ComApartment = ComApartment::new()?;
    let policy: INetFwPolicy2 = create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")?;
    let rules: INetFwRules = policy_rules(&policy)?;
    let objects: Vec<(INetFwRule, FirewallRule)> = enumerate_objects(&policy)?;
    // `find` picks the first COM object whose every property equals the wanted rule.
    let Some((object, _)) = objects.into_iter().find(|(_, read)| return *read == *rule) else {
        return Err(AccessError::new(
            "deleting a firewall rule",
            format!("no rule matches {:?}", rule.name),
        ));
    };
    return delete_rule_object(&rules, &object, rule.name.as_str());
}

/// What:
///     `apply_firewall_changes` removes `removals` and adds `additions` in one pass,
///     reading the rule list and fetching the collection once.
///     `&[FirewallRule]` lends both lists without taking ownership.
/// Why:
///     Many changes at once stay fast instead of re-reading thousands of rules for every removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyFirewallChanges(additions: FirewallRule[], removals: FirewallRule[]): void
/// ```
pub fn apply_firewall_changes(
    additions: &[FirewallRule],
    removals: &[FirewallRule],
) -> Result<(), AccessError> {
    let _com: ComApartment = ComApartment::new()?;
    let policy: INetFwPolicy2 = create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")?;
    let rules: INetFwRules = policy_rules(&policy)?;
    // Every removal is matched before any change so a missing rule fails with nothing changed.
    let compiled: Vec<(INetFwRule, String)> = if removals.is_empty() {
        Vec::new()
    } else {
        select_removals(&policy, removals)?
    };
    // Additions happen first, so an old block still exists while a replacement allow is added.
    let mut added: Vec<FirewallRule> = Vec::new();
    for addition in additions {
        match add_rule_object(&rules, addition) {
            Ok(()) => added.push(addition.clone()),
            Err(error) => {
                // Take back every addition that completed before the failing one.
                let left_added: Vec<FirewallRule> = undo_additions(&policy, &rules, &added);
                return Err(rollback_failure(error, &left_added, &[]));
            }
        }
    }
    // Removals happen after every addition completed.
    let mut removed: Vec<FirewallRule> = Vec::new();
    for (index, (object, original_name)) in compiled.into_iter().enumerate() {
        let removal: &FirewallRule = &removals[index];
        match delete_rule_object(&rules, &object, original_name.as_str()) {
            Ok(()) => removed.push(removal.clone()),
            Err(error) => {
                // Take back completed removals and every addition, keeping any leftover rule names.
                let mut left_removed: Vec<FirewallRule> = Vec::new();
                for done in removed.iter().rev() {
                    if add_rule_object(&rules, done).is_err() {
                        left_removed.push(done.clone());
                    }
                }
                let left_added: Vec<FirewallRule> = undo_additions(&policy, &rules, &added);
                return Err(rollback_failure(error, &left_added, &left_removed));
            }
        }
    }
    return Ok(());
}

/// What:
///     `undo_additions` removes one exact copy of each rule an earlier step added.
///     `&[FirewallRule]` lends the completed additions without taking ownership.
/// Why:
///     Taking back its own additions restores the rules Windows held before the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undoAdditions(policy: INetFwPolicy2, rules: INetFwRules, added: FirewallRule[]): FirewallRule[]
/// ```
fn undo_additions(
    policy: &INetFwPolicy2,
    rules: &INetFwRules,
    added: &[FirewallRule],
) -> Vec<FirewallRule> {
    // `Vec::new()` starts an empty list of additions that could not be removed.
    let mut left: Vec<FirewallRule> = Vec::new();
    for rule in added.iter().rev() {
        if delete_exact_rule(policy, rules, rule).is_err() {
            left.push(rule.clone());
        }
    }
    return left;
}

/// What:
///     `delete_exact_rule` removes one rule whose every property equals `rule`.
///     `&FirewallRule` lends the matching properties.
/// Why:
///     Taking back an addition removes only the exact rule value that was added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteExactRule(policy: INetFwPolicy2, rules: INetFwRules, rule: FirewallRule): void
/// ```
fn delete_exact_rule(
    policy: &INetFwPolicy2,
    rules: &INetFwRules,
    rule: &FirewallRule,
) -> Result<(), AccessError> {
    let objects: Vec<(INetFwRule, FirewallRule)> = enumerate_objects(policy)?;
    // `find` picks the first COM object whose every property equals the wanted rule.
    let Some((object, _)) = objects.into_iter().find(|(_, read)| return *read == *rule) else {
        return Err(AccessError::new(
            "undoing a firewall rule change",
            format!("no rule matches {:?}", rule.name),
        ));
    };
    return delete_rule_object(rules, &object, rule.name.as_str());
}

/// What:
///     `select_removals` reads all existing rule objects once and matches every wanted removal
///     to a distinct object by exact property equality.
///     It returns each matched COM object with its original name before any deletion changes it.
/// Why:
///     Batch removal must find every object before the first delete changes the collection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectRemovals(policy: INetFwPolicy2, removals: FirewallRule[]): [INetFwRule, string][]
/// ```
fn select_removals(
    policy: &INetFwPolicy2,
    removals: &[FirewallRule],
) -> Result<Vec<(INetFwRule, String)>, AccessError> {
    let objects: Vec<(INetFwRule, FirewallRule)> = enumerate_objects(policy)?;
    // `HashMap::new()` starts an empty map from exact rule value to its COM objects.
    let mut available: HashMap<FirewallRule, Vec<INetFwRule>> = HashMap::new();
    for (object, read) in objects {
        available.entry(read).or_default().push(object);
    }
    // `Vec::new()` starts an empty owned list of matched objects to delete.
    let mut selected: Vec<(INetFwRule, String)> = Vec::new();
    for removal in removals {
        let Some(mut list) = available.remove(removal) else {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("no rule matches the removal {:?}", removal.name),
            ));
        };
        let Some(object) = list.pop() else {
            return Err(AccessError::new(
                "applying firewall changes",
                format!("no rule matches the removal {:?}", removal.name),
            ));
        };
        if !list.is_empty() {
            available.insert(removal.clone(), list);
        }
        selected.push((object, removal.name.clone()));
    }
    return Ok(selected);
}

/// What:
///     `policy_rules` fetches the live rule collection from one firewall policy object.
/// Why:
///     Every add,
///     delete and enumeration starts from the same collection getter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function policyRules(policy: INetFwPolicy2): INetFwRules
/// ```
fn policy_rules(policy: &INetFwPolicy2) -> Result<INetFwRules, AccessError> {
    // SAFETY: property getter on the live firewall policy object.
    return unsafe { policy.Rules() }
        .map_err(|error| return windows_error("INetFwPolicy2::Rules", &error));
}

/// What:
///     `enumerate_objects` walks the rule collection and returns each COM object beside every property read from it.
/// Why:
///     One enumeration lets callers find a rule by all its properties without re-reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enumerateObjects(policy: INetFwPolicy2): [INetFwRule, FirewallRule][]
/// ```
fn enumerate_objects(
    policy: &INetFwPolicy2
) -> Result<Vec<(INetFwRule, FirewallRule)>, AccessError> {
    let rules: INetFwRules = policy_rules(policy)?;
    // SAFETY: Count is advisory; it only sizes the list and never bounds the loop.
    let hint: usize = unsafe { rules.Count() }.unwrap_or(0).max(0) as usize;
    // `Vec::with_capacity` reserves room for the hinted number of rule objects.
    let mut objects: Vec<(INetFwRule, FirewallRule)> = Vec::with_capacity(hint);
    // SAFETY: _NewEnum returns the collection's enumerator as IUnknown.
    let unknown: IUnknown = unsafe { rules._NewEnum() }
        .map_err(|error| return windows_error("INetFwRules::_NewEnum", &error))?;
    let enumerator: IEnumVARIANT = unknown
        .cast()
        .map_err(|error| return windows_error("QueryInterface(IEnumVARIANT)", &error))?;
    loop {
        // `[VARIANT::default()]` gives Next one empty variant slot to fill.
        let mut items: [VARIANT; 1] = [VARIANT::default()];
        let mut fetched: u32 = 0;
        // SAFETY: one slot and `fetched` receive the count Next actually filled.
        let result = unsafe { enumerator.Next(&mut items, &mut fetched) };
        if result != S_OK || fetched == 0 {
            if result.is_err() {
                return Err(windows_error(
                    "IEnumVARIANT::Next",
                    &windows::core::Error::from_hresult(result),
                ));
            }
            break;
        }
        // `IDispatch::try_from` borrows the variant's dispatch pointer and clones the interface.
        let dispatch: IDispatch = IDispatch::try_from(&items[0])
            .map_err(|error| return windows_error("VARIANT -> IDispatch", &error))?;
        let rule: INetFwRule = dispatch
            .cast()
            .map_err(|error| return windows_error("QueryInterface(INetFwRule)", &error))?;
        let read: FirewallRule = read_rule_object(&rule)?;
        objects.push((rule, read));
    }
    return Ok(objects);
}

/// What:
///     `add_rule_object` creates one fresh COM rule object,
///     writes every property and adds it.
/// Why:
///     Adding a rule in a batch and adding one rule use the same property writer and add call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addRuleObject(rules: INetFwRules, wanted: FirewallRule): void
/// ```
fn add_rule_object(
    rules: &INetFwRules,
    wanted: &FirewallRule,
) -> Result<(), AccessError> {
    let rule: INetFwRule = create_in_process(&NetFwRule, "CoCreateInstance(NetFwRule)")?;
    write_rule_properties(&rule, wanted)?;
    // SAFETY: the fresh rule object is live and Rules.Add copies it into the policy.
    return unsafe { rules.Add(&rule) }
        .map_err(|error| return windows_error("INetFwRules::Add", &error));
}

/// What:
///     `delete_rule_object` renames one rule object to a unique temporary name and removes that name,
///     restoring its name if the removal fails.
/// Why:
///     Measured on Windows Server 2025,
///     renaming one object and removing that name deletes only it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteRuleObject(rules: INetFwRules, object: INetFwRule, originalName: string): void
/// ```
fn delete_rule_object(
    rules: &INetFwRules,
    object: &INetFwRule,
    original_name: &str,
) -> Result<(), AccessError> {
    let temporary: String = unique_deleting_name(rules)?;
    // `BSTR::from` copies the temporary name into the COM string the API takes.
    let temporary_bstr: BSTR = BSTR::from(temporary.as_str());
    // SAFETY: property setter on the live rule object.
    unsafe { object.SetName(&temporary_bstr) }
        .map_err(|error| return windows_error("INetFwRule::SetName", &error))?;
    // SAFETY: removal by the unique name only this object now carries.
    let removed = unsafe { rules.Remove(&temporary_bstr) };
    if let Err(error) = removed {
        let original_bstr: BSTR = BSTR::from(original_name);
        // SAFETY: restore the name changed just above before reporting the removal failure.
        let restored = unsafe { object.SetName(&original_bstr) };
        if let Err(restore_error) = restored {
            return Err(windows_error(
                "INetFwRule::SetName (restore)",
                &restore_error,
            ));
        }
        return Err(windows_error("INetFwRules::Remove", &error));
    }
    return Ok(());
}

/// What:
///     `unique_deleting_name` builds a temporary rule name no rule on this PC currently carries.
/// Why:
///     `INetFwRules::Remove` deletes by name,
///     so the name must be unique at the moment of removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uniqueDeletingName(rules: INetFwRules): string
/// ```
fn unique_deleting_name(rules: &INetFwRules) -> Result<String, AccessError> {
    loop {
        // `fetch_add` gives this call its own number even when other threads delete at once.
        let number: u64 = NEXT_DELETE_ID.fetch_add(1, Ordering::Relaxed);
        let candidate: String = format!("wfwc-deleting-{}-{number}", std::process::id());
        let candidate_bstr: BSTR = BSTR::from(candidate.as_str());
        // SAFETY: Item only probes whether a rule with this name exists.
        if unsafe { rules.Item(&candidate_bstr) }.is_err() {
            return Ok(candidate);
        }
    }
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the Windows firewall controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `firewall_windows_tests.rs` beside `firewall_windows.rs`.
/// ```
#[cfg(test)]
#[path = "firewall_windows_tests.rs"]
mod tests;
