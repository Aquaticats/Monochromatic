//! Tests for `plan.rs`.

use super::*;
use crate::backend_fake::{
    Call,
    FakeFirewall,
};
use crate::model::{
    Action,
    Direction,
    Profiles,
};

fn rule(name: &str) -> NewRule {
    return NewRule {
        name: name.to_string(),
        description: String::new(),
        grouping: crate::GROUP.to_string(),
        program: Some(r"C:\app\a.exe".to_string()),
        service: None,
        direction: Direction::Out,
        action: Action::Block,
        profiles: Profiles::ALL,
        enabled: true,
        detail: Default::default(),
    };
}

#[test]
fn an_empty_plan_applies_cleanly_and_writes_nothing() {
    let firewall = FakeFirewall::new();
    let applied = apply(&firewall, &Plan::new()).expect("test step succeeds");
    assert_eq!(applied, Applied::default());
    assert!(firewall.calls.borrow().is_empty());
}

#[test]
fn removals_are_applied_before_additions() {
    // This ordering is load-bearing. When a rule is being replaced — same
    // program, changed action — an add-then-remove order leaves a window in
    // which both rules exist, and Windows' fixed precedence (block beats allow)
    // silently applies the wrong one.
    let mut plan = Plan::new();
    plan.add(rule("new"), "replacement");
    plan.remove("old", "superseded");

    let firewall = FakeFirewall::new();
    apply(&firewall, &plan).expect("test step succeeds");

    assert_eq!(
        firewall.calls.borrow().clone(),
        vec![Call::Remove("old".into()), Call::Add("new".into())],
        "removal must come first even though it was queued second"
    );
}

#[test]
fn describe_also_shows_removals_first() {
    // The dry-run output has to match the execution order, or a user reviewing
    // it is reasoning about a sequence that will not happen.
    let mut plan = Plan::new();
    plan.add(rule("added"), "because");
    plan.remove("removed", "because");

    let text = plan.describe();
    let rm = text.find("- removed").expect("test step succeeds");
    let ad = text.find("+ OUT BLOCK").expect("test step succeeds");
    assert!(rm < ad, "removal should be listed first:\n{text}");
}

#[test]
fn counts_distinguish_additions_from_removals() {
    let mut plan = Plan::new();
    plan.add(rule("a"), "");
    plan.add(rule("b"), "");
    plan.remove("c", "");

    assert_eq!(plan.len(), 3);
    assert_eq!(plan.adds(), 2);
    assert_eq!(plan.removes(), 1);
    assert!(!plan.is_empty());
}

#[test]
fn removed_count_reflects_rules_deleted_not_steps_run() {
    // One Remove step can delete several rules, because display names are not
    // unique. The reported number must be what actually happened to the machine.
    let firewall = FakeFirewall::new();
    firewall.add_rule(&rule("dup")).expect("test step succeeds");
    firewall.add_rule(&rule("dup")).expect("test step succeeds");
    firewall.add_rule(&rule("dup")).expect("test step succeeds");

    let mut plan = Plan::new();
    plan.remove("dup", "cleanup");

    let applied = apply(&firewall, &plan).expect("test step succeeds");
    assert_eq!(applied.removed, 3, "three rules, one step");
    assert_eq!(firewall.snapshot().len(), 0);
}

#[test]
fn queueing_the_same_removal_twice_records_it_once() {
    // Two passes legitimately reach the same rule: a deleted watch's rules are
    // found both by the desired-state diff and by the deleted-watch sweep. Without
    // deduplication the plan would claim twice the removals it will perform.
    let mut plan = Plan::new();
    plan.remove("dup", "first reason");
    plan.remove("dup", "second reason");

    assert_eq!(plan.removes(), 1);
    // The first reason wins, since it is the one that was already explained.
    assert!(plan.describe().contains("first reason"));
}

#[test]
fn deduplication_does_not_merge_distinct_names() {
    let mut plan = Plan::new();
    plan.remove("a", "");
    plan.remove("b", "");
    assert_eq!(plan.removes(), 2);
}

#[test]
fn an_empty_plan_describes_itself_as_a_no_op() {
    assert_eq!(Plan::new().describe(), "nothing to do");
}

#[test]
fn describe_mentions_the_target_program() {
    // The dry-run output is the user's only chance to catch a wrong path before
    // it becomes a firewall rule, so the path has to be in it.
    let mut plan = Plan::new();
    plan.add(rule("x"), "test");
    assert!(plan.describe().contains(r"C:\app\a.exe"));
}

#[test]
fn applying_is_idempotent_for_removals() {
    // Re-running a plan after a partial failure must converge rather than error,
    // because the firewall offers no transactions and a half-applied plan is
    // always possible.
    let firewall = FakeFirewall::new();
    let mut plan = Plan::new();
    plan.remove("never-existed", "cleanup");

    assert_eq!(
        apply(&firewall, &plan).expect("test step succeeds").removed,
        0
    );
    assert_eq!(
        apply(&firewall, &plan).expect("test step succeeds").removed,
        0
    );
}

#[test]
fn only_the_changes_a_command_causes_are_left_after_taking_away_pending_ones() {
    let mut pending = Plan::new();
    pending.remove("stale", "waiting");
    let mut after = Plan::new();
    after.remove("stale", "waiting");
    after.remove("mine", "caused by the command");
    let mine = after.beyond(&pending);
    assert_eq!(mine.len(), 1);
    assert_eq!(mine.removes(), 1);
}
