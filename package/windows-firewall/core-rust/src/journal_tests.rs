//! Tests for taking changes back.

use super::*;
use crate::backend_fake::FakeFirewall;
use crate::model::{Action, Direction, Profiles, RuleDetail};

/// A rule with ports, so the rebuild has something beyond the basics to keep.
fn ssh() -> Rule {
    return Rule {
        id: None,
        name: "SSH".to_string(),
        description: String::new(),
        grouping: String::new(),
        program: None,
        service: None,
        direction: Direction::In,
        action: Action::Allow,
        profiles: Profiles::PRIVATE,
        enabled: true,
        detail: RuleDetail {
            protocol: 6,
            local_ports: "6739".to_string(),
            ..RuleDetail::default()
        },
    };
}

#[test]
fn undo_rebuilds_a_removed_rule_with_every_property() {
    let folder = tempfile_folder("removed");
    let file = folder.join("changes.jsonl");
    let firewall = FakeFirewall::new();
    let change = Change {
        at: "2026-12-21T00:00:00Z".to_string(),
        what: "remove SSH".to_string(),
        removed: vec![ssh()],
        added: Vec::new(),
        folders: None,
    };
    record(&file, &change).expect("record");
    undo_last(&firewall, &file).expect("undo");
    assert_eq!(firewall.snapshot(), vec![ssh()]);
    assert!(read(&file).expect("read").is_empty());
}

#[test]
fn undo_with_nothing_recorded_says_so() {
    let folder = tempfile_folder("empty");
    let error = undo_last(&FakeFirewall::new(), &folder.join("changes.jsonl")).expect_err("nothing");
    assert!(error.to_string().contains("nothing to undo"));
}

/// A fresh folder under the build directory.
fn tempfile_folder(name: &str) -> std::path::PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("journal-tests").join(name);
    if folder.exists() {
        std::fs::remove_dir_all(&folder).expect("clear the earlier run");
    }
    return folder;
}
