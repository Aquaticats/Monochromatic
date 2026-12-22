//! Tests for `reconcile.rs`.
//!
//! The invariant under test throughout:
//! after a reconcile,
//! each executable has **exactly one** rule set,
//! belonging to exactly one watch.
//! Doubled rules are the failure mode that would make allow-inside-block silently impossible.

use super::*;
use crate::backend::NewRule;
use crate::compose::{
    RuleSpec,
    build,
};
use crate::model::{
    Action,
    Direction,
    Profiles,
};
use crate::plan::Step;

fn watch(
    id: &str,
    root: &str,
    action: Action,
) -> Watch {
    return Watch {
        id: id.to_string(),
        root: root.to_string(),
        label: None,
        directions: vec![Direction::Out],
        action,
        profiles: Profiles::ALL,
        enabled: true,
        recursive: true,
        max_depth: None,
        exclude: Vec::new(),
        ext: vec![".exe".to_string()],
    };
}

/// A rule as it would read back from the firewall after being created for `watch` over `program`.
fn existing_rule(
    watch: &Watch,
    program: &str,
    dir: Direction,
) -> Rule {
    let spec = RuleSpec {
        program: program.to_string(),
        direction: dir,
        action: watch.action,
        profiles: watch.profiles,
        origin: Origin::Watch {
            w: watch.id.clone(),
        },
        label: None,
    };
    return as_read_back(&build(&spec).expect("test step succeeds"));
}

fn as_read_back(n: &NewRule) -> Rule {
    return Rule {
        id: None,
        name: n.name.clone(),
        description: n.description.clone(),
        grouping: n.grouping.clone(),
        program: n.program.clone(),
        service: n.service.clone(),
        direction: n.direction,
        action: n.action,
        profiles: n.profiles,
        enabled: n.enabled,
        detail: Default::default(),
    };
}

/// Discovered files with no link indirection:
/// logical and real are the same.
fn paths(list: &[&str]) -> Vec<FoundExe> {
    return list
        .iter()
        .map(|s| {
            return FoundExe {
                logical: PathBuf::from(s),
                real: PathBuf::from(s),
            };
        })
        .collect();
}

/// A file reached through a junction:
/// found at `logical`,
/// actually at `real`.
fn indirect(
    logical: &str,
    real: &str,
) -> FoundExe {
    return FoundExe {
        logical: PathBuf::from(logical),
        real: PathBuf::from(real),
    };
}

/// Programs the plan would create rules for.
fn added_programs(plan: &Plan) -> Vec<String> {
    let mut v: Vec<String> = plan
        .steps
        .iter()
        .filter_map(|s| match s {
            Step::Add {
                rule,
                ..
            } => return rule.program.clone(),
            _ => return None,
        })
        .collect();
    v.sort();
    return v;
}

#[test]
fn an_empty_machine_gets_a_rule_for_every_discovered_executable() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let found = paths(&[r"C:\Games\a.exe", r"C:\Games\sub\b.exe"]);

    let plan = reconcile(&ws, &found, &[]).expect("test step succeeds");
    assert_eq!(plan.adds(), 2);
    assert_eq!(plan.removes(), 0);
}

#[test]
fn nested_watches_produce_exactly_one_rule_per_executable() {
    // The central invariant. If both watches emitted rules for reader.exe,
    // Windows' fixed precedence would decide the outcome instead of wfwc.
    let ws = vec![
        watch("outer", r"C:\Program Files", Action::Allow),
        watch("inner", r"C:\Program Files\Adobe", Action::Block),
    ];
    let found = paths(&[
        r"C:\Program Files\Other\app.exe",
        r"C:\Program Files\Adobe\reader.exe",
    ]);

    let plan = reconcile(&ws, &found, &[]).expect("test step succeeds");
    assert_eq!(plan.adds(), 2, "one rule each, not one per watch");

    // And with the right action apiece.
    for step in &plan.steps {
        if let Step::Add {
            rule,
            ..
        } = step
        {
            let program = rule.program.as_deref().expect("test step succeeds");
            if program.contains("Adobe") {
                assert_eq!(rule.action, Action::Block, "{program}");
            } else {
                assert_eq!(rule.action, Action::Allow, "{program}");
            }
        }
    }
}

#[test]
fn a_watch_covering_both_directions_makes_two_rules_per_executable() {
    let mut ws = vec![watch("w", r"C:\Games", Action::Block)];
    ws[0].directions = vec![Direction::In, Direction::Out];

    let plan = reconcile(&ws, &paths(&[r"C:\Games\a.exe"]), &[]).expect("test step succeeds");
    assert_eq!(plan.adds(), 2);
}

#[test]
fn reconciling_an_already_correct_machine_is_a_no_op() {
    // Idempotence. The sweep runs every five minutes; if it were not a no-op it
    // would churn the firewall continuously.
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let found = paths(&[r"C:\Games\a.exe"]);
    let current = vec![existing_rule(&ws[0], r"C:\Games\a.exe", Direction::Out)];

    let plan = reconcile(&ws, &found, &current).expect("test step succeeds");
    assert!(
        plan.is_empty(),
        "expected no changes, got:\n{}",
        plan.describe()
    );
}

#[test]
fn a_deleted_executable_has_its_rule_removed() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let current = vec![existing_rule(&ws[0], r"C:\Games\gone.exe", Direction::Out)];

    let plan = reconcile(&ws, &[], &current).expect("test step succeeds");
    assert_eq!(plan.removes(), 1);
    assert_eq!(plan.adds(), 0);
}

#[test]
fn adding_a_nested_watch_moves_ownership_and_reissues_the_rule() {
    // Before: Program Files owns reader.exe with an allow rule.
    // After: the Adobe watch is added and must take it over with a block rule.
    let outer = watch("outer", r"C:\Program Files", Action::Allow);
    let current = vec![existing_rule(
        &outer,
        r"C:\Program Files\Adobe\reader.exe",
        Direction::Out,
    )];

    let ws = vec![
        outer,
        watch("inner", r"C:\Program Files\Adobe", Action::Block),
    ];
    let found = paths(&[r"C:\Program Files\Adobe\reader.exe"]);

    let plan = reconcile(&ws, &found, &current).expect("test step succeeds");
    assert_eq!(plan.removes(), 1, "the outer watch's rule must go");
    assert_eq!(plan.adds(), 1, "the inner watch reissues it");

    // The replacement must carry the inner watch's action.
    match plan.steps.iter().find(|s| matches!(s, Step::Add { .. })) {
        Some(Step::Add {
            rule,
            ..
        }) => assert_eq!(rule.action, Action::Block),
        _ => panic!("expected an Add step"),
    }
}

#[test]
fn removals_precede_additions_when_ownership_moves() {
    // Ordering matters here specifically: if the block rule were added before the
    // allow rule was removed, both would exist momentarily and the block would
    // win — which happens to be right in this direction and wrong in the other.
    let outer = watch("outer", r"C:\A", Action::Block);
    let current = vec![existing_rule(&outer, r"C:\A\B\x.exe", Direction::Out)];
    let ws = vec![outer, watch("inner", r"C:\A\B", Action::Allow)];

    let plan = reconcile(&ws, &paths(&[r"C:\A\B\x.exe"]), &current).expect("test step succeeds");
    let text = plan.describe();
    let rm = text.find("- wfwc").expect("test step succeeds");
    let ad = text.find("+ OUT").expect("test step succeeds");
    assert!(rm < ad, "removal must be listed first:\n{text}");
}

#[test]
fn a_hand_edited_action_is_repaired() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let mut current = vec![existing_rule(&ws[0], r"C:\Games\a.exe", Direction::Out)];
    // Someone flipped it to Allow in wf.msc.
    current[0].action = Action::Allow;

    let plan = reconcile(&ws, &paths(&[r"C:\Games\a.exe"]), &current).expect("test step succeeds");
    assert_eq!(plan.removes(), 1);
    assert_eq!(plan.adds(), 1);
}

#[test]
fn a_disabled_rule_counts_as_drift_and_is_reissued() {
    // A watch whose rules are all disabled is a watch that silently does nothing.
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let mut current = vec![existing_rule(&ws[0], r"C:\Games\a.exe", Direction::Out)];
    current[0].enabled = false;

    let plan = reconcile(&ws, &paths(&[r"C:\Games\a.exe"]), &current).expect("test step succeeds");
    assert_eq!(plan.removes(), 1);
    assert_eq!(plan.adds(), 1);
}

#[test]
fn manual_rules_are_never_touched_by_a_sweep() {
    // `wfwc allow` and `wfwc block` rules belong to the user. A sweep that removed them because
    // no watch claims their program would be actively destructive.
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let manual = as_read_back(
        &build(&RuleSpec {
            program: r"C:\Elsewhere\manual.exe".to_string(),
            direction: Direction::Out,
            action: Action::Block,
            profiles: Profiles::ALL,
            origin: Origin::Manual,
            label: None,
        })
        .expect("test step succeeds"),
    );

    let plan = reconcile(&ws, &[], &[manual]).expect("test step succeeds");
    assert!(plan.is_empty(), "got:\n{}", plan.describe());
}

#[test]
fn foreign_rules_are_never_touched_by_a_sweep() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let foreign = Rule {
        id: None,
        name: "Remote Desktop - User Mode (TCP-In)".into(),
        description: "Inbound rule for Remote Desktop".into(),
        grouping: "@FirewallAPI.dll,-28752".into(),
        program: Some(r"C:\Windows\System32\svchost.exe".into()),
        service: None,
        direction: Direction::In,
        action: Action::Allow,
        profiles: Profiles::ALL,
        enabled: true,
        detail: Default::default(),
    };

    let plan = reconcile(&ws, &[], &[foreign]).expect("test step succeeds");
    assert!(plan.is_empty());
}

#[test]
fn orphans_are_left_for_prune_not_removed_by_a_sweep() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let mut orphan = existing_rule(&ws[0], r"C:\Games\a.exe", Direction::Out);
    orphan.name = "renamed by hand in wf.msc".into();

    let plan = reconcile(&ws, &[], &[orphan]).expect("test step succeeds");
    assert!(
        plan.is_empty(),
        "a sweep must not delete rules it cannot identify"
    );
}

#[test]
fn rules_of_a_deleted_watch_are_collected() {
    let gone = watch("gone", r"C:\Old", Action::Block);
    let current = vec![existing_rule(&gone, r"C:\Old\a.exe", Direction::Out)];

    // No watches remain.
    let plan = orphaned_watch_rules(&[], &current);
    assert_eq!(plan.removes(), 1);
}

#[test]
fn rules_of_a_still_live_watch_are_not_collected() {
    let live = watch("live", r"C:\Games", Action::Block);
    let current = vec![existing_rule(&live, r"C:\Games\a.exe", Direction::Out)];
    assert!(orphaned_watch_rules(&[live], &current).is_empty());
}

#[test]
fn rules_for_watch_selects_only_that_watch() {
    let a = watch("a", r"C:\A", Action::Block);
    let b = watch("b", r"C:\B", Action::Block);
    let current = vec![
        existing_rule(&a, r"C:\A\x.exe", Direction::Out),
        existing_rule(&b, r"C:\B\y.exe", Direction::Out),
    ];

    let plan = rules_for_watch("a", &current);
    assert_eq!(plan.removes(), 1);
}

#[test]
fn explain_names_the_owning_watch() {
    let ws = vec![
        watch("outer", r"C:\Program Files", Action::Allow),
        watch("inner", r"C:\Program Files\Adobe", Action::Block),
    ];
    let e =
        explain(&ws, Path::new(r"C:\Program Files\Adobe\reader.exe")).expect("test step succeeds");
    assert_eq!(e.owner.expect("test step succeeds").id, "inner");
    // And explains why the outer watch did not win.
    assert!(
        e.rejected
            .iter()
            .any(|(w, why)| return w.id == "outer" && why.contains("deeper watch")),
        "got {:?}",
        e.rejected
    );
}

#[test]
fn explain_reports_an_uncovered_path_as_unowned() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let e = explain(&ws, Path::new(r"C:\Elsewhere\a.exe")).expect("test step succeeds");
    assert!(e.owner.is_none());
    assert!(e.rejected.is_empty(), "no watch even contains it");
}

#[test]
fn explain_says_when_an_extension_was_the_reason() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let e = explain(&ws, Path::new(r"C:\Games\a.dll")).expect("test step succeeds");
    assert!(e.owner.is_none());
    assert!(
        e.rejected
            .iter()
            .any(|(_, why)| return why.contains("extension")),
        "got {:?}",
        e.rejected
    );
}

#[test]
fn a_file_behind_a_junction_is_owned_by_the_watch_but_ruled_at_its_real_path() {
    // The mise case: a watch on `.../installs/claude` finds `2.1.220/claude.exe`,
    // but `2.1.220` is a junction into a content-addressed store elsewhere.
    //
    // Both halves matter and they pull in opposite directions:
    //  - ownership must use the LOGICAL path, or the watch does not claim its own
    //    executable;
    //  - the rule must name the REAL path, or it never matches. Verified against
    //    the live firewall: a block rule naming a junction path does not block,
    //    even when the program is launched through that exact path.
    let ws = vec![watch("w", r"C:\mise\installs\claude", Action::Allow)];
    let found = vec![indirect(
        r"C:\mise\installs\claude\2.1.220\claude.exe",
        r"C:\mise\http-tarballs\44e9\claude.exe",
    )];

    let plan = reconcile(&ws, &found, &[]).expect("test step succeeds");
    assert_eq!(plan.adds(), 1, "the watch must claim it");
    assert_eq!(
        added_programs(&plan),
        vec![r"C:\mise\http-tarballs\44e9\claude.exe".to_string()],
        "the rule must name the resolved path, not the junction path"
    );
}

#[test]
fn a_junction_target_outside_every_watch_root_is_still_claimed() {
    // The resolved path is outside the watch root entirely. Judging ownership on
    // it would mean a followed junction escaped its own watch and got no rules.
    let ws = vec![watch("w", r"C:\watched", Action::Block)];
    let found = vec![indirect(
        r"C:\watched\link\app.exe",
        r"D:\elsewhere\app.exe",
    )];

    let plan = reconcile(&ws, &found, &[]).expect("test step succeeds");
    assert_eq!(plan.adds(), 1);
    assert_eq!(
        added_programs(&plan),
        vec![r"D:\elsewhere\app.exe".to_string()]
    );
}

#[test]
fn reconciling_an_indirect_file_twice_is_still_a_no_op() {
    // Idempotence has to survive the logical/real split: the existing rule stores
    // the real path, and the diff must recognise it as already correct.
    let ws = vec![watch("w", r"C:\mise\installs\claude", Action::Allow)];
    let found = vec![indirect(
        r"C:\mise\installs\claude\2.1.220\claude.exe",
        r"C:\mise\http-tarballs\44e9\claude.exe",
    )];
    let current = vec![existing_rule(
        &ws[0],
        r"C:\mise\http-tarballs\44e9\claude.exe",
        Direction::Out,
    )];

    let plan = reconcile(&ws, &found, &current).expect("test step succeeds");
    assert!(plan.is_empty(), "got:\n{}", plan.describe());
}

#[test]
fn a_version_bump_behind_a_junction_replaces_the_rule() {
    // mise repoints the junction at a new hash directory. The old rule names a
    // path that no longer exists and must go; the new one must be created.
    let ws = vec![watch("w", r"C:\mise\installs\claude", Action::Allow)];
    let current = vec![existing_rule(
        &ws[0],
        r"C:\mise\http-tarballs\OLD\claude.exe",
        Direction::Out,
    )];
    let found = vec![indirect(
        r"C:\mise\installs\claude\2.1.221\claude.exe",
        r"C:\mise\http-tarballs\NEW\claude.exe",
    )];

    let plan = reconcile(&ws, &found, &current).expect("test step succeeds");
    assert_eq!(plan.removes(), 1, "the stale hash path must go");
    assert_eq!(plan.adds(), 1, "the new one must be created");
}

#[test]
fn added_programs_are_deterministic_across_runs() {
    // The plan is shown to a user and diffed between runs, so its order must not
    // depend on HashMap iteration order.
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    let found = paths(&[r"C:\Games\c.exe", r"C:\Games\a.exe", r"C:\Games\b.exe"]);

    let first = added_programs(&reconcile(&ws, &found, &[]).expect("test step succeeds"));
    for _ in 0..8 {
        assert_eq!(
            added_programs(&reconcile(&ws, &found, &[]).expect("test step succeeds")),
            first
        );
    }
}
