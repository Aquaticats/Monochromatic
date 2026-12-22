//! Controls for fast exact batch removal,
//! name grouping and taking back failed changes on Windows.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// `crate::firewall_rule` translates exact Windows rules to plain firewall rules.
use crate::firewall_rule::{
    firewall_rule_from_windows_rule,
    is_wfwc_rule,
    windows_rule_from_firewall_rule,
};
/// `wfwc_rule_core` holds the exact Windows rule values the tests build.
use wfwc_rule_core::{
    Action,
    Direction,
    Networks,
    Protocol,
    WindowsPath,
    WindowsRule,
};

/// `FOLDER_RULE_COUNT` is the owner's Adobe folder program count used in the change timing tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_RULE_COUNT = 266;
/// ```
const FOLDER_RULE_COUNT: usize = 266;
/// `OTHER_RULE_COUNT` is the number of other wfwc rules present during the timing measurements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OTHER_RULE_COUNT = 2000;
/// ```
const OTHER_RULE_COUNT: usize = 2000;
/// `OLD_NAME_RULE_COUNT` is the number of old-named rules measured for point four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_NAME_RULE_COUNT = 300;
/// ```
const OLD_NAME_RULE_COUNT: usize = 300;
/// `OWNER_GOAL_MS` is the owner's goal of about two seconds or less for each removal scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWNER_GOAL_MS = 2000;
/// ```
const OWNER_GOAL_MS: f64 = 2000.0;

/// The system tests serialise their rule changes through this lock.
fn system_lock() -> std::sync::MutexGuard<'static, ()> {
    return crate::SYSTEM_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// Makes a name no other test or process uses.
fn unique_name(label: &str) -> String {
    return format!("wfwc-fast-{label}-{}", crate::com::next_counter());
}

/// Builds one outgoing rule with the given name,
/// program,
/// action and protocol.
fn action_rule(
    name: &str,
    program: &str,
    action: Action,
) -> FirewallRule {
    let wanted: WindowsRule = WindowsRule {
        name: name.to_string(),
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(program)),
        action,
        protocol: Protocol::Any,
        local_port: None,
        remote_port: None,
        address: None,
        networks: Networks::ALL,
    };
    return firewall_rule_from_windows_rule(&wanted, "");
}

/// Builds a folder answer's Windows rules:
/// one rule per program sharing one answer name.
fn folder_rule_list(
    name: &str,
    action: Action,
    prefix: &str,
    count: usize,
) -> Vec<FirewallRule> {
    // `Vec::new()` starts an empty list of folder member rules.
    let mut rules: Vec<FirewallRule> = Vec::new();
    for index in 0..count {
        let program = format!(r"C:\Adobe\{prefix}-{index}.exe");
        rules.push(action_rule(name, program.as_str(), action));
    }
    return rules;
}

/// Builds old-installed-version rules,
/// each with its own name.
fn old_named_rules(count: usize) -> Vec<FirewallRule> {
    // `Vec::new()` starts an empty list of old-named rules.
    let mut rules: Vec<FirewallRule> = Vec::new();
    for index in 0..count {
        let name = format!("wfwc-old-{}-{index} BLOCK", std::process::id());
        let program = format!(r"C:\Apps\old-{index}.exe");
        rules.push(action_rule(name.as_str(), program.as_str(), Action::Block));
    }
    return rules;
}

/// Removes every rule this test made when the test ends or panics.
struct FastCleanup {
    /// Names of rules the test added.
    names: Vec<String>,
}

impl Drop for FastCleanup {
    fn drop(&mut self) {
        let Ok(present) = firewall_rules() else {
            return;
        };
        let remaining: Vec<FirewallRule> = present
            .into_iter()
            .filter(|candidate| return self.names.contains(&candidate.name))
            .collect();
        if !remaining.is_empty() {
            let _removed = apply_firewall_changes(&[], &remaining);
        }
    }
}

/// Prints a timing line and asserts it is within the owner's goal.
fn report_under_goal(
    label: &str,
    ms: f64,
) {
    println!("{label} total_ms={ms:.3}");
    assert!(
        ms <= OWNER_GOAL_MS,
        "{label} took {ms:.3} ms, above the owner goal of {OWNER_GOAL_MS} ms"
    );
}

/// One netsh name call removes 266 folder rules sharing one answer name within the goal.
#[test]
fn folder_removal_266_rules_by_name_under_goal() {
    let _guard = system_lock();
    let name = unique_name("folder-remove");
    let rules: Vec<FirewallRule> =
        folder_rule_list(name.as_str(), Action::Block, "remove", FOLDER_RULE_COUNT);
    apply_firewall_changes(&rules, &[]).expect("adding the folder rules");
    let _cleanup = FastCleanup {
        names: vec![name.clone()],
    };
    let started = std::time::Instant::now();
    apply_firewall_changes(&[], &rules).expect("removing the folder rules");
    let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    report_under_goal("folder_removal_266_rules_by_name", ms);
    let all = firewall_rules().expect("reading every rule");
    assert!(!all.iter().any(|rule| return rule.name == name));
}

/// Changing a 266-program folder block to allow and undoing it each finish within the goal.
#[test]
fn folder_change_block_to_allow_and_undo_under_goal() {
    let _guard = system_lock();
    let old_name = unique_name("folder-block");
    let new_name = unique_name("folder-allow");
    let block_rules: Vec<FirewallRule> = folder_rule_list(
        old_name.as_str(),
        Action::Block,
        "change",
        FOLDER_RULE_COUNT,
    );
    let allow_rules: Vec<FirewallRule> = folder_rule_list(
        new_name.as_str(),
        Action::Allow,
        "change",
        FOLDER_RULE_COUNT,
    );
    apply_firewall_changes(&block_rules, &[]).expect("adding the block folder rules");
    let _cleanup = FastCleanup {
        names: vec![old_name.clone(), new_name.clone()],
    };
    let started_change = std::time::Instant::now();
    apply_firewall_changes(&allow_rules, &block_rules).expect("changing block to allow");
    let change_ms: f64 = started_change.elapsed().as_secs_f64() * 1000.0;
    report_under_goal("folder_change_block_to_allow", change_ms);
    let after_change = firewall_rules().expect("reading every rule");
    assert!(!after_change.iter().any(|rule| return rule.name == old_name));
    assert_eq!(
        after_change
            .iter()
            .filter(|rule| return rule.name == new_name)
            .count(),
        FOLDER_RULE_COUNT
    );
    let started_undo = std::time::Instant::now();
    apply_firewall_changes(&block_rules, &allow_rules).expect("undoing allow to block");
    let undo_ms: f64 = started_undo.elapsed().as_secs_f64() * 1000.0;
    report_under_goal("folder_undo_allow_to_block", undo_ms);
    let after_undo = firewall_rules().expect("reading every rule");
    assert!(!after_undo.iter().any(|rule| return rule.name == new_name));
    assert_eq!(
        after_undo
            .iter()
            .filter(|rule| return rule.name == old_name)
            .count(),
        FOLDER_RULE_COUNT
    );
}

/// A failed batch takes back its 266 already-added rules within the goal.
#[test]
fn failed_batch_takes_back_266_additions_under_goal() {
    let _guard = system_lock();
    let name = unique_name("rollback");
    let valid: Vec<FirewallRule> =
        folder_rule_list(name.as_str(), Action::Block, "rollback", FOLDER_RULE_COUNT);
    let mut additions: Vec<FirewallRule> = valid.clone();
    let mut refused = action_rule(
        unique_name("rollback-bad").as_str(),
        r"C:\Adobe\bad.exe",
        Action::Block,
    );
    refused.local_ports = "not-a-port".to_string();
    additions.push(refused);
    let _cleanup = FastCleanup {
        names: vec![name.clone()],
    };
    let started = std::time::Instant::now();
    let error = apply_firewall_changes(additions.as_slice(), &[])
        .expect_err("Windows refuses the bad local port");
    let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(error.operation(), "INetFwRule::SetLocalPorts");
    report_under_goal("failed_batch_take_back_266", ms);
    let all = firewall_rules().expect("reading every rule");
    assert!(!all.iter().any(|rule| return rule.name == name));
}

/// A foreign rule sharing a wfwc name stays,
/// while the selected wfwc rule is removed exactly.
#[test]
fn foreign_rule_sharing_name_stays_when_wfwc_rule_is_removed() {
    let _guard = system_lock();
    let name = unique_name("foreign");
    let own = action_rule(name.as_str(), r"C:\Apps\own.exe", Action::Block);
    let mut foreign = action_rule(name.as_str(), r"C:\Apps\foreign.exe", Action::Block);
    foreign.grouping = "someone-else".to_string();
    add_firewall_rule(&own).expect("adding the own rule");
    add_firewall_rule(&foreign).expect("adding the foreign rule");
    let _cleanup = FastCleanup {
        names: vec![name.clone()],
    };
    apply_firewall_changes(&[], std::slice::from_ref(&own)).expect("removing the own rule");
    let all = firewall_rules().expect("reading every rule");
    assert!(!all.iter().any(|rule| return rule == &own));
    assert!(all.iter().any(|rule| return rule == &foreign));
}

/// Removing one program's rule from a 266-rule folder group removes only that one rule.
#[test]
fn partial_folder_removal_removes_only_one_program() {
    let _guard = system_lock();
    let name = unique_name("partial");
    let rules: Vec<FirewallRule> =
        folder_rule_list(name.as_str(), Action::Block, "partial", FOLDER_RULE_COUNT);
    apply_firewall_changes(&rules, &[]).expect("adding the folder rules");
    let _cleanup = FastCleanup {
        names: vec![name.clone()],
    };
    let started = std::time::Instant::now();
    apply_firewall_changes(&[], std::slice::from_ref(&rules[0]))
        .expect("removing one program's folder rule");
    let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    report_under_goal("partial_folder_removal_one", ms);
    let all = firewall_rules().expect("reading every rule");
    let remaining: Vec<&FirewallRule> =
        all.iter().filter(|rule| return rule.name == name).collect();
    assert_eq!(remaining.len(), FOLDER_RULE_COUNT - 1);
    assert!(!all.iter().any(|rule| return rule == &rules[0]));
}

/// 300 old-named wfwc rules,
/// each with its own name,
/// are removed exactly within the goal.
#[test]
fn old_named_300_rules_removed_exactly_under_goal() {
    let _guard = system_lock();
    let rules: Vec<FirewallRule> = old_named_rules(OLD_NAME_RULE_COUNT);
    apply_firewall_changes(&rules, &[]).expect("adding 300 old-named rules");
    let names: Vec<String> = rules.iter().map(|rule| return rule.name.clone()).collect();
    let _cleanup = FastCleanup {
        names,
    };
    let started = std::time::Instant::now();
    apply_firewall_changes(&[], &rules).expect("removing 300 old-named rules");
    let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    report_under_goal("old_named_300_removed_exactly", ms);
    let all = firewall_rules().expect("reading every rule");
    assert!(
        !all.iter()
            .any(|rule| return rule.name.starts_with("wfwc-old-"))
    );
}

/// netsh exiting nonzero for a missing name returns its own message and code.
#[test]
fn netsh_missing_name_returns_error_with_output() {
    let _guard = system_lock();
    let name = unique_name("netsh-missing");
    let lines: Vec<String> = vec![format!("advfirewall firewall delete rule name=\"{name}\"")];
    let error = crate::firewall_netsh_windows::run_netsh_delete_script(lines.as_slice())
        .expect_err("netsh exits 1 for a missing name");
    assert_eq!(error.operation(), "netsh advfirewall firewall delete rule");
    assert_eq!(error.code(), Some(1));
    assert!(
        error.message().to_lowercase().contains("no rules match"),
        "unexpected netsh error: {}",
        error.message()
    );
}

/// Measures every removal scenario with 2000 other wfwc rules in place and prints each time.
#[test]
#[ignore]
fn measure_fast_removal_with_other_rules() {
    let _guard = system_lock();
    let other: Vec<FirewallRule> = (0..OTHER_RULE_COUNT)
        .map(|index| {
            let name = unique_name("other");
            let program = format!(r"C:\Apps\other-{index}.exe");
            return action_rule(name.as_str(), program.as_str(), Action::Block);
        })
        .collect();
    apply_firewall_changes(&other, &[]).expect("adding 2000 other rules");
    let other_names: Vec<String> = other.iter().map(|rule| return rule.name.clone()).collect();
    let mut cleanup_names: Vec<String> = other_names.clone();
    let block_name = unique_name("measure-block");
    let allow_name = unique_name("measure-allow");
    cleanup_names.push(block_name.clone());
    cleanup_names.push(allow_name.clone());
    let _cleanup = FastCleanup {
        names: cleanup_names,
    };
    let block_rules: Vec<FirewallRule> = folder_rule_list(
        block_name.as_str(),
        Action::Block,
        "measure",
        FOLDER_RULE_COUNT,
    );
    let allow_rules: Vec<FirewallRule> = folder_rule_list(
        allow_name.as_str(),
        Action::Allow,
        "measure",
        FOLDER_RULE_COUNT,
    );
    let started_block = std::time::Instant::now();
    apply_firewall_changes(&block_rules, &[]).expect("blocking the folder");
    println!(
        "measure_fast_removal_with_other_rules block_folder_266 ms={:.3}",
        started_block.elapsed().as_secs_f64() * 1000.0
    );
    let started_change = std::time::Instant::now();
    apply_firewall_changes(&allow_rules, &block_rules).expect("changing block to allow");
    println!(
        "measure_fast_removal_with_other_rules change_block_to_allow ms={:.3}",
        started_change.elapsed().as_secs_f64() * 1000.0
    );
    let started_undo = std::time::Instant::now();
    apply_firewall_changes(&block_rules, &allow_rules).expect("undoing allow to block");
    println!(
        "measure_fast_removal_with_other_rules undo_allow_to_block ms={:.3}",
        started_undo.elapsed().as_secs_f64() * 1000.0
    );
    let started_member = std::time::Instant::now();
    apply_firewall_changes(&[], std::slice::from_ref(&block_rules[0]))
        .expect("removing one folder program rule");
    println!(
        "measure_fast_removal_with_other_rules remove_one_folder_member ms={:.3}",
        started_member.elapsed().as_secs_f64() * 1000.0
    );
    let single_name = unique_name("measure-single");
    let single = action_rule(single_name.as_str(), r"C:\Apps\single.exe", Action::Block);
    apply_firewall_changes(std::slice::from_ref(&single), &[]).expect("adding one program rule");
    let started_single = std::time::Instant::now();
    apply_firewall_changes(&[], std::slice::from_ref(&single)).expect("removing one program rule");
    println!(
        "measure_fast_removal_with_other_rules remove_one_program_answer ms={:.3}",
        started_single.elapsed().as_secs_f64() * 1000.0
    );
    let started_check = std::time::Instant::now();
    let present = firewall_rules().expect("reading every rule for no-change check");
    let mut existing: Vec<WindowsRule> = Vec::new();
    for rule in &present {
        if !is_wfwc_rule(rule) {
            continue;
        }
        if let Ok(windows_rule) = windows_rule_from_firewall_rule(rule) {
            existing.push(windows_rule);
        }
    }
    let changes = wfwc_rule_core::plan_changes(existing.as_slice(), existing.as_slice());
    assert!(changes.additions.is_empty());
    assert!(changes.removals.is_empty());
    println!(
        "measure_fast_removal_with_other_rules nothing_to_change ms={:.3}",
        started_check.elapsed().as_secs_f64() * 1000.0
    );
    let old_rules: Vec<FirewallRule> = old_named_rules(OLD_NAME_RULE_COUNT);
    apply_firewall_changes(&old_rules, &[]).expect("adding 300 old-named rules");
    let old_names: Vec<String> = old_rules
        .iter()
        .map(|rule| return rule.name.clone())
        .collect();
    let _old_cleanup = FastCleanup {
        names: old_names,
    };
    let started_old = std::time::Instant::now();
    apply_firewall_changes(&[], &old_rules).expect("removing 300 old-named rules");
    println!(
        "measure_fast_removal_with_other_rules old_named_300 ms={:.3}",
        started_old.elapsed().as_secs_f64() * 1000.0
    );
}

/// Taking back restores a deleted rule and removes an extra rule through the same fast route.
#[test]
fn restore_to_rules_removes_extra_and_restores_missing() {
    let _guard = system_lock();
    let missing_name = unique_name("restore-missing");
    let missing = action_rule(missing_name.as_str(), r"C:\Apps\missing.exe", Action::Block);
    let extra_name = unique_name("restore-extra");
    let extra = action_rule(extra_name.as_str(), r"C:\Apps\extra.exe", Action::Block);
    add_firewall_rule(&extra).expect("adding the extra rule");
    let _cleanup = FastCleanup {
        names: vec![missing_name.clone(), extra_name.clone()],
    };
    let present = firewall_rules().expect("reading every rule before restore");
    let mut target: Vec<FirewallRule> = present
        .into_iter()
        .filter(|rule| return rule != &extra)
        .collect();
    target.push(missing.clone());
    let _com = ComApartment::new().expect("entering a COM apartment");
    let policy =
        create_in_process::<INetFwPolicy2>(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")
            .expect("policy");
    let rules = policy_rules(&policy).expect("rules collection");
    let (left_added, left_removed) = restore_to_rules(&policy, &rules, target.as_slice());
    assert!(left_added.is_empty());
    assert!(left_removed.is_empty());
    let all = firewall_rules().expect("reading every rule");
    assert!(!all.iter().any(|rule| return rule == &extra));
    assert!(all.iter().any(|rule| return rule == &missing));
}
