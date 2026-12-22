//! Tests for `sweep.rs`.

use super::*;
use crate::backend_fake::FakeFirewall;
use crate::compose::{
    RuleSpec,
    build,
};
use crate::config::{
    CONFIG_VERSION,
    Watch,
};
use crate::model::{
    Action,
    Direction,
    Origin,
    Profiles,
};

struct Tmp(PathBuf);

impl Tmp {
    fn new(tag: &str) -> Self {
        let dir = crate::test_folder::base("sweep").join(
            format!(
                "wfwc-sweep-{tag}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            )
            .replace(['(', ')'], ""),
        );
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("test step succeeds");
        return Self(dir);
    }

    fn file(
        &self,
        rel: &str,
    ) -> PathBuf {
        let p = self.0.join(rel);
        std::fs::create_dir_all(p.parent().expect("test step succeeds"))
            .expect("test step succeeds");
        // A real-enough PE header: the walker verifies headers now, not just
        // extensions, so a file containing only "MZ" would be skipped.
        let mut v = vec![0u8; 68];
        v[0] = b'M';
        v[1] = b'Z';
        v[0x3C..0x40].copy_from_slice(&64u32.to_le_bytes());
        v[64..68].copy_from_slice(b"PE\0\0");
        std::fs::write(&p, v).expect("test step succeeds");
        return p;
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn watch_at(
    id: &str,
    root: &Path,
    action: Action,
) -> Watch {
    return Watch {
        id: id.into(),
        root: root.to_string_lossy().to_string(),
        label: None,
        directions: vec![Direction::Out],
        action,
        profiles: Profiles::ALL,
        enabled: true,
        recursive: true,
        max_depth: None,
        exclude: Vec::new(),
        ext: vec![".exe".into()],
    };
}

fn cfg_of(watches: Vec<Watch>) -> WatchConfig {
    return WatchConfig {
        version: CONFIG_VERSION,
        watches,
    };
}

#[test]
fn a_sweep_over_a_fresh_tree_plans_one_rule_per_executable() {
    let t = Tmp::new("fresh");
    t.file("a.exe");
    t.file("sub/b.exe");
    t.file("notes.txt");

    let firewall = FakeFirewall::new();
    let cfg = cfg_of(vec![watch_at("w", &t.0, Action::Block)]);

    let r = sweep(&firewall, &cfg).expect("test step succeeds");
    assert_eq!(r.discovered, 2);
    assert_eq!(r.plan.adds(), 2);
    assert_eq!(r.plan.removes(), 0);
}

#[test]
fn nested_watches_over_a_real_tree_still_yield_one_rule_each() {
    // The end-to-end version of the precedence invariant, through the actual
    // walker rather than a synthetic path list. Both roots are walked, so every
    // file below the inner root is discovered twice and must still produce
    // exactly one rule.
    let t = Tmp::new("nested");
    t.file("outer.exe");
    t.file("Adobe/reader.exe");
    t.file("Adobe/deep/acro.exe");

    let firewall = FakeFirewall::new();
    let cfg = cfg_of(vec![
        watch_at("outer", &t.0, Action::Allow),
        watch_at("inner", &t.0.join("Adobe"), Action::Block),
    ]);

    let r = sweep(&firewall, &cfg).expect("test step succeeds");
    assert_eq!(r.discovered, 3, "deduplicated across overlapping walks");
    assert_eq!(r.plan.adds(), 3, "one rule per executable, not per watch");

    let mut blocks = 0;
    let mut allows = 0;
    for step in &r.plan.steps {
        if let crate::plan::Step::Add {
            rule,
            ..
        } = step
        {
            match rule.action {
                Action::Block => blocks += 1,
                Action::Allow => allows += 1,
            }
        }
    }
    assert_eq!(blocks, 2, "both Adobe binaries");
    assert_eq!(allows, 1, "the one outside Adobe");
}

#[test]
fn a_second_sweep_after_applying_the_first_is_a_no_op() {
    // Idempotence through the whole pipeline. The service runs this every five
    // minutes; churn here would be churn on the real firewall.
    let t = Tmp::new("idem");
    t.file("a.exe");
    t.file("sub/b.exe");

    let firewall = FakeFirewall::new();
    let cfg = cfg_of(vec![watch_at("w", &t.0, Action::Block)]);

    let first = sweep(&firewall, &cfg).expect("test step succeeds");
    crate::plan::apply(&firewall, &first.plan).expect("test step succeeds");

    let second = sweep(&firewall, &cfg).expect("test step succeeds");
    assert!(
        second.plan.is_empty(),
        "second sweep should do nothing, got:\n{}",
        second.plan.describe()
    );
}

#[test]
fn deleting_an_executable_is_noticed_by_the_next_sweep() {
    let t = Tmp::new("deleted");
    let doomed = t.file("gone.exe");
    t.file("stays.exe");

    let firewall = FakeFirewall::new();
    let cfg = cfg_of(vec![watch_at("w", &t.0, Action::Block)]);
    crate::plan::apply(
        &firewall,
        &sweep(&firewall, &cfg).expect("test step succeeds").plan,
    )
    .expect("test step succeeds");

    std::fs::remove_file(&doomed).expect("test step succeeds");

    let r = sweep(&firewall, &cfg).expect("test step succeeds");
    assert_eq!(r.plan.removes(), 1);
    assert_eq!(r.plan.adds(), 0);
}

#[test]
fn an_unreachable_root_does_not_cause_its_rules_to_be_deleted() {
    // The USB-drive case. A root that is temporarily gone looks exactly like a
    // root whose every executable was deleted, and treating it as the latter
    // would strip protection from the drive for as long as it stays unplugged —
    // then recreate every rule when it returns.
    let t = Tmp::new("offline");
    t.file("a.exe");

    let firewall = FakeFirewall::new();
    let cfg = cfg_of(vec![watch_at("w", &t.0, Action::Block)]);
    crate::plan::apply(
        &firewall,
        &sweep(&firewall, &cfg).expect("test step succeeds").plan,
    )
    .expect("test step succeeds");
    assert_eq!(firewall.snapshot().len(), 1);

    // Make the root vanish, as an unplugged drive would.
    std::fs::remove_dir_all(&t.0).expect("test step succeeds");

    let r = sweep(&firewall, &cfg).expect("test step succeeds");
    assert_eq!(r.unreachable_roots.len(), 1, "the absence must be reported");
    assert_eq!(
        r.plan.removes(),
        0,
        "but the rules must be left alone:\n{}",
        r.plan.describe()
    );
}

#[test]
fn removing_a_watch_from_the_config_collects_its_rules() {
    let t = Tmp::new("dropwatch");
    t.file("a.exe");

    let firewall = FakeFirewall::new();
    let cfg = cfg_of(vec![watch_at("w", &t.0, Action::Block)]);
    crate::plan::apply(
        &firewall,
        &sweep(&firewall, &cfg).expect("test step succeeds").plan,
    )
    .expect("test step succeeds");

    // The watch is gone but its rules remain.
    let empty = cfg_of(Vec::new());
    let r = sweep(&firewall, &empty).expect("test step succeeds");
    assert_eq!(r.plan.removes(), 1);
}

#[test]
fn a_manual_rule_survives_a_sweep_that_finds_nothing() {
    let t = Tmp::new("manual");
    let firewall = FakeFirewall::new();

    let manual = build(&RuleSpec {
        program: r"C:\Elsewhere\x.exe".into(),
        direction: Direction::Out,
        action: Action::Block,
        profiles: Profiles::ALL,
        origin: Origin::Manual,
        label: None,
    })
    .expect("test step succeeds");
    firewall.add_rule(&manual).expect("test step succeeds");

    let cfg = cfg_of(vec![watch_at("w", &t.0, Action::Block)]);
    let r = sweep(&firewall, &cfg).expect("test step succeeds");
    assert!(r.plan.is_empty(), "got:\n{}", r.plan.describe());
}

#[test]
fn an_empty_config_sweeps_to_nothing() {
    let firewall = FakeFirewall::new();
    let r = sweep(&firewall, &cfg_of(Vec::new())).expect("test step succeeds");
    assert!(r.plan.is_empty());
    assert_eq!(r.discovered, 0);
}
