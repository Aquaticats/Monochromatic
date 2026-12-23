//! Controls for the Windows firewall rule store on a real Windows machine.

/// What:
///     `use super::*;` pulls every name of `firewall_windows.rs` into this test module,
///     including `firewall_rules`,
///     `add_firewall_rule`,
///     `apply_firewall_changes` and `delete_firewall_rule`,
///     and any private helper.
/// Why:
///     The controls below add,
///     read and delete real Windows firewall rules through those functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as firewallWindows from './firewall_windows.ts';
/// ```
use super::*;

/// What:
///     `crate::firewall_rule` translates between an exact `WindowsRule` and the plain `FirewallRule`:
///     `firewall_rule_from_windows_rule` goes one way,
///     `windows_rule_from_firewall_rule` goes back,
///     `firewall_rule_matches_windows_rule` compares both,
///     and `is_wfwc_rule` checks the wfwc group.
/// Why:
///     Every control writes an exact rule and then checks what Windows stored as the plain rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firewallRuleFromWindowsRule, firewallRuleMatchesWindowsRule, isWfwcRule, windowsRuleFromFirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::{
    firewall_rule_from_windows_rule,
    firewall_rule_matches_windows_rule,
    is_wfwc_rule,
    windows_rule_from_firewall_rule,
};
/// What:
///     `wfwc_rule_core` holds the exact rule value the controls build:
///     `Action`,
///     `Direction`,
///     `Networks` and `Protocol` are its enums,
///     `WindowsPath` is the exact program path
///     and `WindowsRule` is the rule itself.
/// Why:
///     The controls start from one exact rule and check Windows stores it as intended.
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

/// What:
///     `windows::Win32::Foundation::{ ERROR_BUFFER_OVERFLOW, NO_ERROR }` are two status codes:
///     `ERROR_BUFFER_OVERFLOW` says the adapter buffer was too small and the needed size came back,
///     and `NO_ERROR` says the call worked.
/// Why:
///     `GetAdaptersAddresses` uses two calls,
///     first for the size and then for the data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI status codes.
/// ```
use windows::Win32::Foundation::{
    ERROR_BUFFER_OVERFLOW,
    NO_ERROR,
};

/// What:
///     `windows::Win32::NetworkManagement::IpHelper::{ GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH }`
///     list this PC's network adapters:
///     `GetAdaptersAddresses` fills a linked list of `IP_ADAPTER_ADDRESSES_LH` entries,
///     and the three `GAA_FLAG_SKIP_*` flags leave out fields this test does not read.
/// Why:
///     One control limits a rule to a named adapter and needs to know this PC's first adapter's friendly name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI adapter address table.
/// ```
use windows::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_SKIP_ANYCAST,
    GAA_FLAG_SKIP_DNS_SERVER,
    GAA_FLAG_SKIP_MULTICAST,
    GetAdaptersAddresses,
    IP_ADAPTER_ADDRESSES_LH,
};

/// What:
///     `windows::Win32::Networking::WinSock::AF_UNSPEC` is the address family value that asks
///     for every family.
/// Why:
///     The adapter lookup only needs the friendly name,
///     so one call for all families is enough.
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
    // `.lock()` blocks until no other test holds the shared mutex;
    // `.unwrap_or_else(|poisoned| return poisoned.into_inner())` recovers the guard after a panic.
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
        // `vec![rule]` moves the rule into a one-element list;
        // `Self { rules }` uses shorthand to fill the field of the same name.
        return Self {
            rules: vec![rule],
        };
    }

    /// Holds several rules the test added.
    fn many(rules: Vec<FirewallRule>) -> Self {
        // `Self { rules }` moves the list straight into the guard.
        return Self {
            rules,
        };
    }
}

impl Drop for RuleCleanup {
    fn drop(&mut self) {
        // Only rules still present are removed, so a rule the test already
        // deleted does not stop the guard from removing the rest.
        // What:     `let Ok(present) = firewall_rules() else { return; }` returns early when the read failed;
        //           `.iter().filter(|candidate| { ... })` keeps the rules whose name is in `self.rules`,
        //           `.cloned()` copies each kept rule and `.collect()` gathers them into a list.
        // Why:      A destructor cannot report a failure, so only rules that exist are removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let present;
        // try { present = firewallRules(); } catch { return; }
        // const remaining = present.filter((c) => this.rules.some((r) => r.name === c.name));
        // ```
        let Ok(present) = firewall_rules() else {
            return;
        };
        let remaining: Vec<FirewallRule> = present
            .iter()
            .filter(|candidate| {
                return self
                    .rules
                    .iter()
                    .any(|rule| return rule.name == candidate.name);
            })
            .cloned()
            .collect();
        if !remaining.is_empty() {
            // `&[]` passes an empty add list and `&remaining` lends the rules to remove.
            let _result = apply_firewall_changes(&[], &remaining);
        }
    }
}

/// Makes a name no other test or process uses for this rule.
fn unique_rule_name(label: &str) -> String {
    // `format!(...next_counter())` puts the process-wide counter into the name;
    // `crate::com::next_counter()` also mixes in the process id, so other processes cannot collide.
    return format!("wfwc-build4-{label}-{}", crate::com::next_counter());
}

/// Builds one outgoing block rule for a program file.
fn block_rule(
    name: &str,
    program: &str,
    remote_port: Option<u16>,
) -> FirewallRule {
    // What:     `WindowsRule { ... }` names every exact field;
    //           `.to_string()` copies the borrowed name,
    //           `Some(WindowsPath::new(program))` wraps the exact path,
    //           and `remote_port` is an `Option<u16>` passed straight through.
    // Why:      The controls need one plain block rule built from an exact rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = { name, direction: Direction.Outgoing, program: WindowsPath.new(program), action: Action.Block, protocol: Protocol.Tcp, localPort: undefined, remotePort: remotePort, address: undefined, networks: Networks.ALL };
    // return firewallRuleFromWindowsRule(wanted, '');
    // ```
    let wanted: WindowsRule = WindowsRule {
        name: name.to_string(),
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(program)),
        action: Action::Block,
        protocol: Protocol::Tcp,
        local_port: None,
        remote_port,
        address: None,
        networks: Networks::ALL,
    };
    // `&wanted` lends the exact rule to the translator and the empty text is the description.
    return firewall_rule_from_windows_rule(&wanted, "");
}

/// Reads the first network adapter's friendly name from Windows.
fn first_adapter_name() -> Option<String> {
    // `|` combines the three skip flags into one bit set.
    let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size: u32 = 0;
    // SAFETY: the first call only reports the buffer size in `size`.
    // What:     `AF_UNSPEC.0 as u32` reads the number inside the constant and widens it to the `u32` the call takes;
    //           `&mut size` lends the size slot the call fills.
    // Why:      The first call learns how many bytes the adapter list needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let size = 0;
    // const probe = GetAdaptersAddresses(AF_UNSPEC, flags, null, null, sizeSlot);
    // ```
    let probe: u32 =
        unsafe { GetAdaptersAddresses(AF_UNSPEC.0 as u32, flags, None, None, &mut size) };
    if probe != ERROR_BUFFER_OVERFLOW.0 {
        return None;
    }
    // `Vec<u64>` gives the buffer alignment the adapter structures need.
    // `usize::try_from(size).ok()?.div_ceil(8)` converts the byte count, returns `None` on overflow
    // through `?`, and rounds up to whole 64-bit words.
    let mut storage: Vec<u64> = vec![0u64; usize::try_from(size).ok()?.div_ceil(8)];
    // SAFETY: storage has at least `size` bytes and `size` receives the used count.
    // `storage.as_mut_ptr().cast()` lends a writable pointer of the inferred element type;
    // `Some(...)` wraps the pointer for the optional parameter.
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
    // What:     `storage.as_ptr().cast()` takes a raw pointer to the storage and casts it
    //           to a pointer to the adapter entry struct;
    //           `.is_null()` checks it is not the null pointer.
    // Why:      Windows returns the entries as a linked list through this pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current: AdapterPointer = storagePointer;
    // while (current !== null) { ... }
    // ```
    let mut current: *const IP_ADAPTER_ADDRESSES_LH = storage.as_ptr().cast();
    while !current.is_null() {
        // `&*current` turns the raw pointer into a borrowed struct reference inside `unsafe`.
        let adapter = unsafe { &*current };
        // `.to_string()` reads the wide name into an owned `String` and `.ok()` turns the `Result`
        // into an `Option`, dropping the error.
        let name = unsafe { adapter.FriendlyName.to_string().ok() };
        // `if let Some(text) = name && !text.is_empty()` runs only on a non-empty name.
        if let Some(text) = name
            && !text.is_empty()
        {
            return Some(text);
        }
        // `adapter.Next` follows the linked list to the next adapter.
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
        name: name.clone(),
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
        name: name.clone(),
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(r"C:\Apps\wfwc-build4-adapter.exe")),
        action: Action::Block,
        protocol: Protocol::Tcp,
        local_port: None,
        remote_port: Some(446),
        address: None,
        networks: Networks::ALL,
    };
    let mut rule = firewall_rule_from_windows_rule(&wanted, "");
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

/// An IPv4 address,
/// an IPv6 address and LocalSubnet read back as the WindowsRule that was written.
#[test]
fn address_round_trips_through_windows() {
    let _guard = system_lock();
    let cases: [(u16, &str); 3] = [
        (31001, "1.2.3.4"),
        (31002, "2001:db8::1"),
        (31003, "LocalSubnet"),
    ];
    for (port, address) in cases {
        let name = unique_rule_name("address");
        let wanted: WindowsRule = WindowsRule {
            name: name.clone(),
            direction: Direction::Incoming,
            program: None,
            action: Action::Allow,
            protocol: Protocol::Tcp,
            local_port: Some(port),
            remote_port: None,
            address: Some(address.to_string()),
            networks: Networks::HOME,
        };
        let rule = firewall_rule_from_windows_rule(&wanted, "");
        add_firewall_rule(&rule).expect("adding the address rule");
        let _cleanup = RuleCleanup::one(rule);
        let all = firewall_rules().expect("reading every firewall rule");
        let found = all
            .iter()
            .find(|candidate| return candidate.name == name)
            .expect("the address rule is listed");
        let back = windows_rule_from_firewall_rule(found).expect("the rule is expressible");
        assert_eq!(back, wanted, "address {address} did not round-trip");
    }
}

/// A foreign rule whose program path holds an environment variable reads as the expanded path.
#[test]
fn foreign_environment_variable_path_expands_to_a_matching_path() {
    let _guard = system_lock();
    let name = unique_rule_name("envpath");
    let mut rule = block_rule(&name, r"C:\Windows\System32\notepad.exe", None);
    rule.application_name = r"%SystemRoot%\System32\notepad.exe".to_string();
    add_firewall_rule(&rule).expect("adding the variable-path rule");
    let _cleanup = RuleCleanup::one(rule);
    let all = firewall_rules().expect("reading every firewall rule");
    let found = all
        .iter()
        .find(|candidate| return candidate.name == name)
        .expect("the variable-path rule is listed");
    assert_ne!(found.application_name, r"%SystemRoot%\System32\notepad.exe");
    let desired: WindowsRule = WindowsRule {
        name: name.clone(),
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(r"C:\Windows\System32\notepad.exe")),
        action: Action::Block,
        protocol: Protocol::Tcp,
        local_port: None,
        remote_port: None,
        address: None,
        networks: Networks::ALL,
    };
    let matches = firewall_rule_matches_windows_rule(found, &desired)
        .expect("the expanded path rule is expressible");
    assert!(matches);
}

/// A changes call that fails halfway takes back the step it already did and returns the first error.
#[test]
fn apply_firewall_changes_undoes_completed_steps_on_failure() {
    let _guard = system_lock();
    let existing_name = unique_rule_name("undo-existing");
    let existing = block_rule(
        &existing_name,
        r"C:\Apps\wfwc-build4-existing.exe",
        Some(447),
    );
    add_firewall_rule(&existing).expect("adding the existing rule");
    let _cleanup_existing = RuleCleanup::one(existing.clone());
    let added_name = unique_rule_name("undo-added");
    let added = block_rule(&added_name, r"C:\Apps\wfwc-build4-added.exe", Some(448));
    let mut refused = block_rule(
        &unique_rule_name("undo-refused"),
        r"C:\Apps\wfwc-build4-refused.exe",
        Some(449),
    );
    refused.local_ports = "not-a-port".to_string();
    let error = apply_firewall_changes(&[added.clone(), refused], std::slice::from_ref(&existing))
        .expect_err("Windows refuses the bad local port");
    assert_eq!(error.operation(), "INetFwRule::SetLocalPorts");
    let all = firewall_rules().expect("reading every firewall rule");
    assert!(
        all.iter().any(|candidate| return candidate == &existing),
        "the existing rule was removed before the failing addition"
    );
    assert!(
        !all.iter().any(|candidate| return candidate == &added),
        "the added rule was left behind after the failure"
    );
}

/// Adding happens before removing,
/// so a block still exists while its replacement allow is added.
#[test]
fn apply_firewall_changes_adds_before_removing() {
    let _guard = system_lock();
    let old_name = unique_rule_name("order-old");
    let old = block_rule(&old_name, r"C:\Apps\wfwc-build4-order.exe", Some(450));
    add_firewall_rule(&old).expect("adding the old block rule");
    let _cleanup_old = RuleCleanup::one(old.clone());
    let new_name = unique_rule_name("order-new");
    let new = block_rule(&new_name, r"C:\Apps\wfwc-build4-order-new.exe", Some(451));
    let mut refused = block_rule(
        &unique_rule_name("order-refused"),
        r"C:\Apps\wfwc-build4-order-refused.exe",
        Some(452),
    );
    refused.local_ports = "not-a-port".to_string();
    apply_firewall_changes(&[new.clone(), refused], std::slice::from_ref(&old))
        .expect_err("Windows refuses the bad local port");
    let all = firewall_rules().expect("reading every firewall rule");
    assert!(
        all.iter().any(|candidate| return candidate == &old),
        "the old rule was removed while an addition was still tried"
    );
    let _cleanup_new = RuleCleanup::one(new);
}

/// The child half of the junction test,
/// run through a junction by the parent test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // WFWC_BUILD4_PROBE_PORT and WFWC_BUILD4_PROBE_EXPECT select the action.
/// ```
#[test]
#[ignore]
fn junction_probe_child() {
    use std::net::TcpStream;
    use std::time::Duration;
    let address: std::net::SocketAddr = std::env::var("WFWC_BUILD4_PROBE_ADDRESS")
        .expect("the probe address variable is set")
        .parse()
        .expect("the probe address is a socket address");
    let expect: String =
        std::env::var("WFWC_BUILD4_PROBE_EXPECT").expect("the probe expect variable is set");
    let result = TcpStream::connect_timeout(&address, Duration::from_secs(3));
    if expect == "connected" {
        assert!(
            result.is_ok(),
            "the probe should connect when the rule does not block: {result:?}"
        );
    } else {
        let error = result.expect_err("the firewall should refuse the connection");
        assert_eq!(
            error.raw_os_error(),
            Some(10013),
            "the probe expected Windows' access-denied block error, got {error:?}"
        );
    }
}

/// Runs the child probe executable with the given expectation.
#[cfg(windows)]
fn run_junction_probe(
    executable: &std::path::Path,
    address: std::net::SocketAddr,
    expect: &str,
) {
    let output = std::process::Command::new(executable)
        .args([
            "--ignored",
            "--exact",
            "firewall_windows::tests::junction_probe_child",
            "--nocapture",
        ])
        .env("WFWC_BUILD4_PROBE_ADDRESS", address.to_string())
        .env("WFWC_BUILD4_PROBE_EXPECT", expect)
        .output()
        .expect("the probe executable starts");
    assert!(
        output.status.success(),
        "probe through {} expected {expect} failed: {}{}",
        executable.display(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Removes a junction or folder this test created when the test ends or panics.
struct BridgeCleanup {
    /// The junction path to remove first.
    junction: std::path::PathBuf,
    /// The real folder to remove last.
    root: std::path::PathBuf,
}

impl Drop for BridgeCleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir(self.junction.as_path());
        let _ = std::fs::remove_dir_all(self.root.as_path());
    }
}

/// A rule built for the real path from a folder search stops a program started through a junction.
#[cfg(windows)]
#[test]
fn junction_program_rule_blocks_executable_started_through_junction() {
    let _guard = system_lock();
    let current = std::env::current_exe().expect("the test executable path");
    let root = current
        .parent()
        .expect("the test executable is in a folder")
        .join(format!("junction-rule-{}", crate::com::next_counter()));
    let real = root.join("real");
    let junction = root.join("link");
    std::fs::create_dir_all(real.as_path()).expect("the real folder is made");
    let _cleanup = BridgeCleanup {
        junction: junction.clone(),
        root: root.clone(),
    };
    let copied = real.join("junction-probe.exe");
    std::fs::copy(&current, &copied).expect("the test executable is copied");
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(junction.as_os_str())
        .arg(real.as_os_str())
        .output()
        .expect("mklink runs");
    assert!(
        made.status.success(),
        "mklink failed: {}",
        String::from_utf8_lossy(&made.stderr)
    );
    // A reachable external TCP endpoint proves an allowed connection really connects;
    // connections to this PC's own address are not filtered by Windows Firewall.
    let listener_address = std::net::SocketAddr::from(([1, 1, 1, 1], 80));
    let port: u16 = listener_address.port();
    let through_junction = junction.join("junction-probe.exe");
    let found = crate::folder_walk::program_files_in_folder(junction.as_path())
        .expect("the junction folder is walked");
    let discovered = found
        .first()
        .expect("the copied probe is found under the junction");
    assert_ne!(discovered.found_path, discovered.real_path);
    let found_text = discovered.found_path.to_string_lossy();
    let found_rule = block_rule(
        &unique_rule_name("junction-found"),
        found_text.as_ref(),
        Some(port),
    );
    add_firewall_rule(&found_rule).expect("the junction-path block rule is added");
    let _found_cleanup = RuleCleanup::one(found_rule.clone());
    run_junction_probe(&through_junction, listener_address, "connected");
    apply_firewall_changes(&[], std::slice::from_ref(&found_rule))
        .expect("the junction-path block rule is removed");
    let real_text = discovered.real_path.to_string_lossy();
    let real_rule = block_rule(
        &unique_rule_name("junction-real"),
        real_text.as_ref(),
        Some(port),
    );
    add_firewall_rule(&real_rule).expect("the real-path block rule is added");
    let _real_cleanup = RuleCleanup::one(real_rule);
    run_junction_probe(&through_junction, listener_address, "blocked");
}
