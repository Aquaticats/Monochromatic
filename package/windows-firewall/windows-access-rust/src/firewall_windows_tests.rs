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
            direction: Direction::Incoming,
            program: None,
            action: Action::Allow,
            protocol: Protocol::Tcp,
            local_port: Some(port),
            remote_port: None,
            address: Some(address.to_string()),
            networks: Networks::HOME,
        };
        let rule = firewall_rule_from_windows_rule(&wanted, &name, "");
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
    let port: u16 = std::env::var("WFWC_BUILD4_PROBE_PORT")
        .expect("the probe port variable is set")
        .parse()
        .expect("the probe port is a number");
    let expect: String =
        std::env::var("WFWC_BUILD4_PROBE_EXPECT").expect("the probe expect variable is set");
    let address = std::net::SocketAddr::from(([192, 0, 2, 1], port));
    let result = TcpStream::connect_timeout(&address, Duration::from_secs(2));
    if expect == "allowed" {
        let blocked = result
            .as_ref()
            .err()
            .and_then(|error| return error.raw_os_error());
        assert_ne!(
            blocked,
            Some(10013),
            "the probe was blocked before the rule was added"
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
    port: u16,
    expect: &str,
) {
    let output = std::process::Command::new(executable)
        .args([
            "--ignored",
            "--exact",
            "firewall_windows::tests::junction_probe_child",
            "--nocapture",
        ])
        .env("WFWC_BUILD4_PROBE_PORT", port.to_string())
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
    let port: u16 = 81;
    let through_junction = junction.join("junction-probe.exe");
    run_junction_probe(&through_junction, port, "allowed");
    let found = crate::folder_walk::program_files_in_folder(junction.as_path())
        .expect("the junction folder is walked");
    let discovered = found
        .first()
        .expect("the copied probe is found under the junction");
    assert_ne!(discovered.found_path, discovered.real_path);
    let real_text = discovered.real_path.to_string_lossy();
    let rule = block_rule(
        &unique_rule_name("junction"),
        real_text.as_ref(),
        Some(port),
    );
    add_firewall_rule(&rule).expect("the block rule is added");
    let _rule_cleanup = RuleCleanup::one(rule);
    run_junction_probe(&through_junction, port, "blocked");
}

/// Measures reading,
/// adding,
/// removing and checking 2000 wfwc rules and prints each time in milliseconds.
#[test]
#[ignore]
fn measure_two_thousand_rule_operations() {
    let _guard = system_lock();
    let initial: Vec<FirewallRule> = (0..2000)
        .map(|index| {
            let name = unique_rule_name("bench");
            let program = format!(r"C:\Apps\wfwc-build4-bench-{index}.exe");
            return block_rule(&name, program.as_str(), None);
        })
        .collect();
    apply_firewall_changes(&initial, &[]).expect("adding 2000 benchmark rules");
    let _cleanup = RuleCleanup::many(initial.clone());
    let started_read = std::time::Instant::now();
    let all = firewall_rules().expect("reading every rule");
    let read_ms = started_read.elapsed().as_secs_f64() * 1000.0;
    println!(
        "measure_two_thousand_rule_operations read_all count={} ms={:.3}",
        all.len(),
        read_ms
    );
    let extra: Vec<FirewallRule> = (0..300)
        .map(|index| {
            let name = unique_rule_name("bench-add");
            let program = format!(r"C:\Apps\wfwc-build4-bench-add-{index}.exe");
            return block_rule(&name, program.as_str(), None);
        })
        .collect();
    let started_add = std::time::Instant::now();
    apply_firewall_changes(&extra, &[]).expect("adding 300 benchmark rules");
    let add_ms = started_add.elapsed().as_secs_f64() * 1000.0;
    println!(
        "measure_two_thousand_rule_operations add_300 total_ms={:.3} per_rule_ms={:.3}",
        add_ms,
        add_ms / 300.0
    );
    let started_remove = std::time::Instant::now();
    apply_firewall_changes(&[], &extra).expect("removing 300 benchmark rules");
    let remove_ms = started_remove.elapsed().as_secs_f64() * 1000.0;
    println!(
        "measure_two_thousand_rule_operations remove_300 total_ms={:.3} per_rule_ms={:.3}",
        remove_ms,
        remove_ms / 300.0
    );
    let started_check = std::time::Instant::now();
    let present = firewall_rules().expect("reading rules for the no-change check");
    let mut existing: Vec<WindowsRule> = Vec::new();
    for rule in &present {
        if !crate::firewall_rule::is_wfwc_rule(rule) {
            continue;
        }
        if let Ok(windows_rule) = windows_rule_from_firewall_rule(rule) {
            existing.push(windows_rule);
        }
    }
    let desired: Vec<WindowsRule> = existing.clone();
    let changes = wfwc_rule_core::plan_changes(desired.as_slice(), existing.as_slice());
    let check_ms = started_check.elapsed().as_secs_f64() * 1000.0;
    assert!(changes.additions.is_empty());
    assert!(changes.removals.is_empty());
    println!(
        "measure_two_thousand_rule_operations no_change wfwc_rules={} total_ms={:.3}",
        existing.len(),
        check_ms
    );
}

/// Measures the individual calls of one batch removal with 2000 wfwc rules present.
#[test]
#[ignore]
fn measure_remove_call_breakdown() {
    let _guard = system_lock();
    let initial: Vec<FirewallRule> = (0..2000)
        .map(|index| {
            let name = unique_rule_name("breakdown");
            let program = format!(r"C:\Apps\wfwc-build4-breakdown-{index}.exe");
            return block_rule(&name, program.as_str(), None);
        })
        .collect();
    apply_firewall_changes(&initial, &[]).expect("adding 2000 breakdown rules");
    let _com: ComApartment = ComApartment::new().expect("entering a COM apartment");
    let policy: INetFwPolicy2 =
        create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)").expect("policy");
    let rules: INetFwRules = policy_rules(&policy).expect("rules collection");
    let started_enum = std::time::Instant::now();
    let objects = enumerate_objects(&policy).expect("enumerating all rules once");
    println!(
        "measure_remove_call_breakdown enumerate count={} ms={:.3}",
        objects.len(),
        started_enum.elapsed().as_secs_f64() * 1000.0
    );
    let started_unique = std::time::Instant::now();
    for _ in 0..5 {
        let _name = unique_deleting_name(&rules).expect("a unique deleting name");
    }
    println!(
        "measure_remove_call_breakdown unique_deleting_name_5 ms={:.3}",
        started_unique.elapsed().as_secs_f64() * 1000.0
    );
    let existing_name = initial[0].name.as_str();
    let existing_bstr: BSTR = BSTR::from(existing_name);
    let started_item = std::time::Instant::now();
    for _ in 0..5 {
        let _ = unsafe { rules.Item(&existing_bstr) };
    }
    println!(
        "measure_remove_call_breakdown item_5 ms={:.3}",
        started_item.elapsed().as_secs_f64() * 1000.0
    );
    let extra: Vec<FirewallRule> = (0..5)
        .map(|index| {
            let name = unique_rule_name("breakdown-extra");
            let program = format!(r"C:\Apps\wfwc-build4-breakdown-extra-{index}.exe");
            return block_rule(&name, program.as_str(), None);
        })
        .collect();
    apply_firewall_changes(&extra, &[]).expect("adding extra rules");
    let started_select = std::time::Instant::now();
    let compiled = select_removals(&policy, &extra).expect("selecting extra removals");
    println!(
        "measure_remove_call_breakdown select_5 ms={:.3}",
        started_select.elapsed().as_secs_f64() * 1000.0
    );
    let mut temp_names: Vec<BSTR> = Vec::new();
    let started_setname = std::time::Instant::now();
    for (index, (object, _)) in compiled.iter().enumerate() {
        let temp = format!("wfwc-breakdown-deleting-{}-{index}", std::process::id());
        let bstr = BSTR::from(temp.as_str());
        unsafe { object.SetName(&bstr) }.expect("renaming temp");
        temp_names.push(bstr);
    }
    println!(
        "measure_remove_call_breakdown set_name_5 ms={:.3}",
        started_setname.elapsed().as_secs_f64() * 1000.0
    );
    let started_remove = std::time::Instant::now();
    for bstr in &temp_names {
        unsafe { rules.Remove(bstr) }.expect("removing temp");
    }
    println!(
        "measure_remove_call_breakdown remove_5 ms={:.3}",
        started_remove.elapsed().as_secs_f64() * 1000.0
    );
    let script =
        "Get-NetFirewallRule | Where-Object { $_.Group -eq 'wfwc' } | Remove-NetFirewallRule";
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .expect("PowerShell cleanup starts");
    assert!(output.status.success(), "cleanup failed");
}
