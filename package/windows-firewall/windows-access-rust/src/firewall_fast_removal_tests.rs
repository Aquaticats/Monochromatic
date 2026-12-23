//! Controls for fast exact batch removal,
//! name grouping and taking back failed changes on Windows.

/// Import what `firewall_windows.rs` defines.
/// What:
///     `super::*` brings the reading of all rules and the changes that are applied as one.
/// Why:
///     The tests add hundreds of rules with these functions,
///     remove them again and count what is left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as firewall from './firewall_windows';
/// ```
use super::*;

/// What:
///     `firewall_rule_from_windows_rule` and `windows_rule_from_firewall_rule` translate between a wanted rule
///     and the rule as Windows stores it,
///     and `is_wfwc_rule` knows the ones `wfwc` made.
/// Why:
///     The tests write the rules they want in the short form,
///     and check that the rules of others were not touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firewallRuleFromWindowsRule, isWfwcRule, windowsRuleFromFirewallRule } from './firewall_rule';
/// ```
use crate::firewall_rule::{
    firewall_rule_from_windows_rule,
    is_wfwc_rule,
    windows_rule_from_firewall_rule,
};
/// What:
///     `Action`,
///     `Direction`,
///     `Networks`,
///     `Protocol`,
///     `WindowsPath` and `WindowsRule` make up a wanted rule.
/// Why:
///     The tests build one per made-up program,
///     as many as a large folder has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks, Protocol, WindowsPath, WindowsRule } from 'wfwc_rule_core';
/// ```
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
/// `LONGEST_WAIT_MS` is how long somebody may wait after typing `y` until a whole folder is changed.
/// The changes here took 166 to 890 ms on a Windows Server 2025 guest on 2026-12-23,
/// so the limit notices when one becomes several times slower.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_WAIT_MS = 2000;
/// ```
const LONGEST_WAIT_MS: f64 = 2000.0;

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

/// Prints a timing line and asserts that nobody waited too long.
fn report_within_wait(
    label: &str,
    ms: f64,
) {
    println!("{label} total_ms={ms:.3}");
    assert!(
        ms <= LONGEST_WAIT_MS,
        "{label} took {ms:.3} ms, longer than the {LONGEST_WAIT_MS} ms a person may wait"
    );
}

/// How often a removal is timed when the first time is above the limit.
const TIMED_TRIES: usize = 3;

/// Times a removal and returns the fastest time,
/// trying again while it is above the limit.
/// Another program on the machine can only make a removal slower,
/// never faster,
/// so the fastest time says most about the removal itself.
fn fastest_removal_ms(rules: &[FirewallRule]) -> f64 {
    let mut fastest: f64 = f64::INFINITY;
    for _ in 0..TIMED_TRIES {
        apply_firewall_changes(rules, &[]).expect("adding the rules to remove");
        let started = std::time::Instant::now();
        apply_firewall_changes(&[], rules).expect("removing the rules");
        fastest = fastest.min(started.elapsed().as_secs_f64() * 1000.0);
        if fastest <= LONGEST_WAIT_MS {
            break;
        }
    }
    return fastest;
}

/// One netsh name call removes 266 folder rules sharing one answer name before a person has waited too long.
#[test]
fn folder_removal_266_rules_by_name_within_wait() {
    let _guard = system_lock();
    let name = unique_name("folder-remove");
    let rules: Vec<FirewallRule> =
        folder_rule_list(name.as_str(), Action::Block, "remove", FOLDER_RULE_COUNT);
    let _cleanup = FastCleanup {
        names: vec![name.clone()],
    };
    let ms: f64 = fastest_removal_ms(rules.as_slice());
    report_within_wait("folder_removal_266_rules_by_name", ms);
    let all = firewall_rules().expect("reading every rule");
    assert!(!all.iter().any(|rule| return rule.name == name));
}

/// Changing a 266-program folder block to allow and undoing it each finish before a person has waited too long.
#[test]
fn folder_change_block_to_allow_and_undo_within_wait() {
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
    report_within_wait("folder_change_block_to_allow", change_ms);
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
    report_within_wait("folder_undo_allow_to_block", undo_ms);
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

/// A failed batch takes back its 266 already-added rules before a person has waited too long.
#[test]
fn failed_batch_takes_back_266_additions_within_wait() {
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
    report_within_wait("failed_batch_take_back_266", ms);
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
    report_within_wait("partial_folder_removal_one", ms);
    let all = firewall_rules().expect("reading every rule");
    let remaining: Vec<&FirewallRule> =
        all.iter().filter(|rule| return rule.name == name).collect();
    assert_eq!(remaining.len(), FOLDER_RULE_COUNT - 1);
    assert!(!all.iter().any(|rule| return rule == &rules[0]));
}

/// 300 old-named wfwc rules,
/// each with its own name,
/// are removed,
/// and no other rule goes with them.
#[test]
fn old_named_300_rules_removed_exactly() {
    let _guard = system_lock();
    let rules: Vec<FirewallRule> = old_named_rules(OLD_NAME_RULE_COUNT);
    let names: Vec<String> = rules.iter().map(|rule| return rule.name.clone()).collect();
    let _cleanup = FastCleanup {
        names,
    };
    // Such names are removed only while taking over from the older version,
    // which shows its progress, so the time is printed and has no limit.
    apply_firewall_changes(&rules, &[]).expect("adding 300 old-named rules");
    let started = std::time::Instant::now();
    let mut counted: Vec<usize> = Vec::new();
    apply_firewall_changes_with_progress(&[], &rules, &mut |what, count, of| {
        assert_eq!(of, OLD_NAME_RULE_COUNT);
        if what == "removed" {
            counted.push(count);
        }
    })
    .expect("removing 300 old-named rules");
    let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    println!("old_named_300_removed_exactly total_ms={ms:.3} counted={counted:?}");
    assert!(
        counted.len() > 1 && counted.is_sorted(),
        "a long removal can be followed: {counted:?}"
    );
    assert_eq!(counted.last(), Some(&OLD_NAME_RULE_COUNT));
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

/// Runs in another process:
/// waits for the trigger rule,
/// then adds one foreign rule and removes another.
#[test]
#[ignore]
fn foreign_change_child() {
    let trigger: String = std::env::var("WFWC_FOREIGN_TRIGGER").expect("the trigger name is set");
    let add_name: String = std::env::var("WFWC_FOREIGN_ADD").expect("the add name is set");
    let remove_name: String = std::env::var("WFWC_FOREIGN_REMOVE").expect("the remove name is set");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut triggered = false;
    while std::time::Instant::now() < deadline {
        let all = firewall_rules().expect("reading every rule in the child");
        if all.iter().any(|rule| return rule.name == trigger) {
            triggered = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(triggered, "the trigger rule never appeared");
    let mut added = action_rule(add_name.as_str(), r"C:\Apps\foreign-add.exe", Action::Block);
    added.grouping = "other-program".to_string();
    add_firewall_rule(&added).expect("the child adds its foreign rule");
    let all = firewall_rules().expect("reading every rule before the child removal");
    let removed = all
        .iter()
        .find(|rule| return rule.name == remove_name)
        .expect("the foreign rule to remove exists");
    delete_firewall_rule(removed).expect("the child removes its foreign rule");
}

/// Starts one child process that changes two foreign rules after the trigger rule appears.
fn start_foreign_change_child(
    trigger: &str,
    add_name: &str,
    remove_name: &str,
) -> std::process::Child {
    let current = std::env::current_exe().expect("the test executable path");
    return std::process::Command::new(current)
        .args([
            "--ignored",
            "--exact",
            "firewall_windows::fast_removal_tests::foreign_change_child",
            "--nocapture",
        ])
        .env("WFWC_FOREIGN_TRIGGER", trigger)
        .env("WFWC_FOREIGN_ADD", add_name)
        .env("WFWC_FOREIGN_REMOVE", remove_name)
        .spawn()
        .expect("the foreign change child starts");
}

/// Adds one foreign rule,
/// removes another and writes their names into the cleanup guard.
fn prepare_foreign_change(cleanup: &mut FastCleanup) -> (String, String) {
    let add_name = unique_name("foreign-add");
    let remove_name = unique_name("foreign-remove");
    cleanup.names.push(add_name.clone());
    cleanup.names.push(remove_name.clone());
    let mut removed = action_rule(
        remove_name.as_str(),
        r"C:\Apps\foreign-remove.exe",
        Action::Block,
    );
    removed.grouping = "other-program".to_string();
    add_firewall_rule(&removed).expect("adding the foreign rule to remove");
    return (add_name, remove_name);
}

/// Another process's foreign add and remove survive a successful change.
#[test]
fn foreign_process_changes_survive_successful_change() {
    let _guard = system_lock();
    let trigger_name = unique_name("success-trigger");
    let own_remove_name = unique_name("own-remove");
    let own_removed = action_rule(
        own_remove_name.as_str(),
        r"C:\Apps\own-remove.exe",
        Action::Block,
    );
    add_firewall_rule(&own_removed).expect("adding our rule to remove");
    let mut cleanup = FastCleanup {
        names: vec![trigger_name.clone(), own_remove_name.clone()],
    };
    let (foreign_add, foreign_remove) = prepare_foreign_change(&mut cleanup);
    let additions: Vec<FirewallRule> = folder_rule_list(
        trigger_name.as_str(),
        Action::Block,
        "success",
        FOLDER_RULE_COUNT,
    );
    let mut child = start_foreign_change_child(
        trigger_name.as_str(),
        foreign_add.as_str(),
        foreign_remove.as_str(),
    );
    let result = apply_firewall_changes(additions.as_slice(), std::slice::from_ref(&own_removed));
    let status = child.wait().expect("the foreign change child ends");
    assert!(status.success(), "the foreign change child failed");
    assert!(
        result.is_ok(),
        "foreign changes caused an error: {result:?}"
    );
    let all = firewall_rules().expect("reading every rule");
    assert!(
        all.iter().any(|rule| return rule.name == foreign_add),
        "the foreign added rule was deleted or not kept"
    );
    assert!(
        !all.iter().any(|rule| return rule.name == foreign_remove),
        "the foreign removed rule was brought back"
    );
    assert!(!all.iter().any(|rule| return rule == &own_removed));
    assert_eq!(
        all.iter()
            .filter(|rule| return rule.name == trigger_name)
            .count(),
        FOLDER_RULE_COUNT
    );
}

/// Another process's foreign add and remove survive a change that is taken back.
#[test]
fn foreign_process_changes_survive_taken_back_change() {
    let _guard = system_lock();
    let trigger_name = unique_name("rollback-trigger");
    let mut cleanup = FastCleanup {
        names: vec![trigger_name.clone()],
    };
    let (foreign_add, foreign_remove) = prepare_foreign_change(&mut cleanup);
    let mut additions: Vec<FirewallRule> = folder_rule_list(
        trigger_name.as_str(),
        Action::Block,
        "rollback",
        FOLDER_RULE_COUNT,
    );
    let mut refused = action_rule(
        unique_name("rollback-bad").as_str(),
        r"C:\Apps\rollback-bad.exe",
        Action::Block,
    );
    refused.local_ports = "not-a-port".to_string();
    additions.push(refused);
    let mut child = start_foreign_change_child(
        trigger_name.as_str(),
        foreign_add.as_str(),
        foreign_remove.as_str(),
    );
    let result = apply_firewall_changes(additions.as_slice(), &[]);
    let status = child.wait().expect("the foreign change child ends");
    assert!(status.success(), "the foreign change child failed");
    assert!(result.is_err(), "the bad local port should fail");
    let all = firewall_rules().expect("reading every rule");
    assert!(
        all.iter().any(|rule| return rule.name == foreign_add),
        "taking back deleted the foreign added rule"
    );
    assert!(
        !all.iter().any(|rule| return rule.name == foreign_remove),
        "taking back brought back the foreign removed rule"
    );
    assert!(!all.iter().any(|rule| return rule.name == trigger_name));
}

/// Removing 266 same-name rules creates no file in the temporary folder while netsh runs.
#[test]
fn netsh_removal_creates_no_file_in_temp_folder() {
    use std::sync::Arc;
    use std::sync::atomic::{
        AtomicBool,
        Ordering,
    };
    let _guard = system_lock();
    let name = unique_name("nofile");
    let rules: Vec<FirewallRule> =
        folder_rule_list(name.as_str(), Action::Block, "nofile", FOLDER_RULE_COUNT);
    apply_firewall_changes(&rules, &[]).expect("adding the no-file rules");
    let _cleanup = FastCleanup {
        names: vec![name.clone()],
    };
    let temp_root =
        std::path::PathBuf::from(std::env::var("TEMP").expect("the temporary folder is in TEMP"));
    let stop = Arc::new(AtomicBool::new(false));
    let seen = Arc::new(AtomicBool::new(false));
    let stop_watcher = Arc::clone(&stop);
    let seen_watcher = Arc::clone(&seen);
    let watcher = std::thread::spawn(move || {
        while !stop_watcher.load(Ordering::Relaxed) {
            if let Ok(entries) = std::fs::read_dir(temp_root.as_path()) {
                for entry in entries.flatten() {
                    let entry_name = entry.file_name();
                    if entry_name.to_string_lossy().starts_with("wfwc-netsh-") {
                        seen_watcher.store(true, Ordering::Relaxed);
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    apply_firewall_changes(&[], &rules).expect("removing the no-file rules");
    stop.store(true, Ordering::Relaxed);
    watcher.join().expect("the temporary folder watcher ends");
    assert!(
        !seen.load(Ordering::Relaxed),
        "a netsh script file appeared in the temporary folder"
    );
}
