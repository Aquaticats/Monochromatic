//! Controls for the Windows firewall rule store on a real Windows machine.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// `crate::firewall_rule` translates between exact Windows rules and firewall rules.
use crate::firewall_rule::{
    firewall_rule_from_windows_rule,
    firewall_rule_matches_windows_rule,
    is_wfwc_rule,
    windows_rule_from_firewall_rule,
};
/// `wfwc_rule_core` holds the exact rule value the plan logic decides on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks, Protocol, WindowsPath, WindowsRule } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Networks,
    Protocol,
    WindowsPath,
    WindowsRule,
};

/// `GetAdaptersAddresses` lists this PC's network adapters by friendly name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to the adapter address table.
/// ```
use windows::Win32::Foundation::{
    ERROR_BUFFER_OVERFLOW,
    NO_ERROR,
};

/// `IP_ADAPTER_ADDRESSES_LH` holds one linked-list entry of adapter names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI adapter entry.
/// ```
use windows::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_SKIP_ANYCAST,
    GAA_FLAG_SKIP_DNS_SERVER,
    GAA_FLAG_SKIP_MULTICAST,
    GetAdaptersAddresses,
    IP_ADAPTER_ADDRESSES_LH,
};

/// `AF_UNSPEC` asks for adapters of every address family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AF_UNSPEC = 0;
/// ```
use windows::Win32::Networking::WinSock::AF_UNSPEC;

/// `BATCH_RULE_COUNT` is the number of rules the batch test adds in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BATCH_RULE_COUNT = 120;
/// ```
const BATCH_RULE_COUNT: usize = 120;

/// The system tests serialise their rule changes through this lock.
fn system_lock() -> std::sync::MutexGuard<'static, ()> {
    return crate::SYSTEM_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// Deletes the rules this test created when the test ends or panics.
struct RuleCleanup {
    /// Rules the test added and expects the guard to remove.
    rules: Vec<FirewallRule>,
}

impl RuleCleanup {
    /// Holds one rule the test added.
    fn one(rule: FirewallRule) -> Self {
        return Self {
            rules: vec![rule],
        };
    }

    /// Holds several rules the test added.
    fn many(rules: Vec<FirewallRule>) -> Self {
        return Self {
            rules,
        };
    }
}

impl Drop for RuleCleanup {
    fn drop(&mut self) {
        // Only rules still present are removed, so a rule the test already
        // deleted does not stop the guard from removing the rest.
        let Ok(present) = firewall_rules() else {
            return;
        };
        let remaining: Vec<FirewallRule> = self
            .rules
            .iter()
            .filter(|rule| return present.iter().any(|candidate| return candidate == *rule))
            .cloned()
            .collect();
        if !remaining.is_empty() {
            let _result = apply_firewall_changes(&[], &remaining);
        }
    }
}

/// Makes a name no other test or process uses for this rule.
fn unique_rule_name(label: &str) -> String {
    return format!("wfwc-build4-{label}-{}", crate::com::next_counter());
}

/// Builds one outgoing block rule for a program file.
fn block_rule(
    name: &str,
    program: &str,
    remote_port: Option<u16>,
) -> FirewallRule {
    let wanted: WindowsRule = WindowsRule {
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(program)),
        action: Action::Block,
        protocol: Protocol::Tcp,
        local_port: None,
        remote_port,
        address: None,
        networks: Networks::ALL,
    };
    return firewall_rule_from_windows_rule(&wanted, name, "");
}

/// Reads the first network adapter's friendly name from Windows.
fn first_adapter_name() -> Option<String> {
    let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size: u32 = 0;
    // SAFETY: the first call only reports the buffer size in `size`.
    let probe: u32 =
        unsafe { GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, None, &mut size) };
    if probe != ERROR_BUFFER_OVERFLOW.0 {
        return None;
    }
    // `Vec<u64>` gives the buffer alignment the adapter structures need.
    let mut storage: Vec<u64> = vec![0u64; usize::try_from(size).ok()?.div_ceil(8)];
    // SAFETY: storage has at least `size` bytes and `size` receives the used count.
    let code: u32 = unsafe {
        GetAdaptersAddresses(
            AF_UNSPEC.0 as u32,
            flags,
            None,
            Some(storage.as_mut_ptr().cast()),
            &mut size,
        )
    };
    if code != NO_ERROR.0 {
        return None;
    }
    let mut current: *const IP_ADAPTER_ADDRESSES_LH = storage.as_ptr().cast();
    while !current.is_null() {
        let adapter = unsafe { &*current };
        let name = unsafe { adapter.FriendlyName.to_string().ok() };
        if let Some(text) = name
            && !text.is_empty()
        {
            return Some(text);
        }
        current = adapter.Next;
    }
    return None;
}

/// Reading all rules tells wfwc's rules from foreign rules and round-trips one added rule.
#[test]
fn firewall_rules_distinguish_group_and_round_trip() {
    let _guard = system_lock();
    let name = unique_rule_name("read");
    let program = r"C:\Apps\wfwc-build4-read.exe";
    let rule = block_rule(&name, program, Some(443));
    add_firewall_rule(&rule).expect("adding the test rule");
    let _cleanup = RuleCleanup::one(rule.clone());
    let all = firewall_rules().expect("reading every firewall rule");
    assert!(!all.is_empty());
    let found = all
        .iter()
        .find(|candidate| return candidate.name == name)
        .expect("the added rule is in the list");
    assert!(is_wfwc_rule(found));
    assert_eq!(found, &rule);
    let expected: WindowsRule = WindowsRule {
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(program)),
        action: Action::Block,
        protocol: Protocol::Tcp,
        local_port: None,
        remote_port: Some(443),
        address: None,
        networks: Networks::ALL,
    };
    let back = windows_rule_from_firewall_rule(found).expect("the rule is expressible");
    assert_eq!(back, expected);
    let matches =
        firewall_rule_matches_windows_rule(found, &expected).expect("the rule is expressible");
    assert!(matches);
    assert!(all.iter().any(|candidate| return !is_wfwc_rule(candidate)));
}

/// Deleting one of two same-named rules removes exactly the requested one.
#[test]
fn delete_removes_exactly_one_duplicate_name() {
    let _guard = system_lock();
    let name = unique_rule_name("duplicate");
    let first = block_rule(&name, r"C:\Apps\wfwc-build4-a.exe", Some(444));
    let second = block_rule(&name, r"C:\Apps\wfwc-build4-b.exe", Some(445));
    add_firewall_rule(&first).expect("adding the first rule");
    add_firewall_rule(&second).expect("adding the second rule");
    let _cleanup = RuleCleanup::many(vec![first.clone(), second.clone()]);
    delete_firewall_rule(&first).expect("deleting the first rule");
    let all = firewall_rules().expect("reading every firewall rule");
    let remaining: Vec<&FirewallRule> = all
        .iter()
        .filter(|candidate| return candidate.name == name)
        .collect();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0], &second);
    assert!(!all.iter().any(|candidate| return candidate == &first));
}

/// A named adapter survives a delete and restore unchanged,
/// and equality refuses it.
#[test]
fn named_adapter_rule_survives_delete_and_restore() {
    let _guard = system_lock();
    let adapter = first_adapter_name().expect("this PC has a network adapter");
    let name = unique_rule_name("interfaces");
    let wanted: WindowsRule = WindowsRule {
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(r"C:\Apps\wfwc-build4-adapter.exe")),
        action: Action::Block,
        protocol: Protocol::Tcp,
        local_port: None,
        remote_port: Some(446),
        address: None,
        networks: Networks::ALL,
    };
    let mut rule = firewall_rule_from_windows_rule(&wanted, &name, "");
    rule.interfaces = vec![adapter.clone()];
    add_firewall_rule(&rule).expect("adding the adapter rule");
    let _cleanup = RuleCleanup::one(rule.clone());
    let all = firewall_rules().expect("reading every firewall rule");
    let found = all
        .iter()
        .find(|candidate| return candidate.name == name)
        .expect("the added adapter rule is listed");
    assert_eq!(found.interfaces, vec![adapter]);
    assert_eq!(found, &rule);
    let refused = windows_rule_from_firewall_rule(found)
        .expect_err("a named adapter is not expressible in WindowsRule");
    assert_eq!(refused.property(), "interfaces");
    let refused_equal = firewall_rule_matches_windows_rule(found, &wanted)
        .expect_err("a named adapter is not expressible in WindowsRule");
    assert_eq!(refused_equal.property(), "interfaces");
    delete_firewall_rule(found).expect("deleting the adapter rule");
    let after_delete = firewall_rules().expect("reading every firewall rule");
    assert!(
        !after_delete
            .iter()
            .any(|candidate| return candidate.name == name)
    );
    add_firewall_rule(found).expect("restoring the deleted adapter rule");
    let after_restore = firewall_rules().expect("reading every firewall rule");
    let restored = after_restore
        .iter()
        .find(|candidate| return candidate.name == name)
        .expect("the restored adapter rule is listed");
    assert_eq!(restored, found);
}

/// Batch changes add and remove many rules in one call each.
#[test]
fn batch_changes_add_and_remove_many_rules() {
    let _guard = system_lock();
    let mut rules: Vec<FirewallRule> = Vec::new();
    for index in 0..BATCH_RULE_COUNT {
        let name = unique_rule_name("batch");
        let program = format!(r"C:\Apps\wfwc-build4-batch-{index}.exe");
        let port = Some(40000 + index as u16);
        rules.push(block_rule(&name, &program, port));
    }
    apply_firewall_changes(&rules, &[]).expect("adding the batch");
    let _cleanup = RuleCleanup::many(rules.clone());
    let all = firewall_rules().expect("reading every firewall rule");
    let present: usize = rules
        .iter()
        .filter(|rule| return all.iter().any(|candidate| return candidate == *rule))
        .count();
    assert_eq!(present, BATCH_RULE_COUNT);
    apply_firewall_changes(&[], &rules).expect("removing the batch");
    let after = firewall_rules().expect("reading every firewall rule");
    let remaining: usize = rules
        .iter()
        .filter(|rule| return after.iter().any(|candidate| return candidate == *rule))
        .count();
    assert_eq!(remaining, 0);
}
