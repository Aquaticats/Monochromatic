//! Controls for the last-change view built from the service undo record.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `crate::data::{ ReplacedRule, UndoRecord }` build undo records for the tests.
/// Why:
///     The tests pass the persisted undo action through the view builder.
use crate::data::UndoRecord;
use wfwc_rule_core::ReplacedRule;
use wfwc_rule_core::screen::{
    RuleChoice,
    UndoneChange,
};
use wfwc_rule_core::{
    Action,
    Direction,
    Expiry,
    Networks,
    PortProtocol,
    Rule,
    Target,
    WindowsPath,
};
use wfwc_service_messages::OtherRule;

/// Builds one program rule at the test path.
fn program_rule(
    id: &str,
    action: Action,
) -> Rule {
    return Rule::new(
        id,
        action,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

/// Builds one other rule with every property at simple values.
fn other_rule(
    name: &str,
    action: Action,
) -> OtherRule {
    return OtherRule {
        name: name.to_string(),
        description: String::new(),
        grouping: "Windows".to_string(),
        application_name: r"C:\Apps\other.exe".to_string(),
        service_name: String::new(),
        protocol: 6,
        local_ports: String::new(),
        remote_ports: "443".to_string(),
        local_addresses: "*".to_string(),
        remote_addresses: "*".to_string(),
        icmp_types_and_codes: String::new(),
        interface_types: "All".to_string(),
        interfaces: Vec::new(),
        direction: Direction::Outgoing,
        action,
        networks: Networks::ALL,
        enabled: true,
        edge_traversal: false,
        edge_traversal_options: 0,
        package_id: String::new(),
        user_owner: String::new(),
        user_authorized: String::new(),
        remote_users_authorized: String::new(),
        remote_machines_authorized: String::new(),
        secure_flags: 0,
    };
}

/// Each stored-answer edit becomes the matching screen description.
#[test]
fn answer_undo_describes_every_kind_of_change() {
    let allowed: Rule = program_rule("a1", Action::Allow);
    let record: UndoRecord = UndoRecord {
        made_at_unix_seconds: 100,
        action: UndoAction::RulesEdit {
            added: Some(allowed.clone()),
            removed: Vec::new(),
            after: UndoEarlier::NotRecorded,
        },
    };
    let view = last_change_view(&record, 110, 1, None).expect("a view");
    assert_eq!(
        view.change,
        UndoneChange::ProgramAllowed {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
        }
    );
    let blocked: Rule = program_rule("a2", Action::Block);
    let folder: Rule = Rule::new(
        "f1",
        Action::Allow,
        Target::Folder {
            path: WindowsPath::new(r"C:\Apps"),
        },
        Expiry::Forever,
    );
    let port: Rule = Rule::new(
        "p1",
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    let cases: Vec<(Rule, UndoneChange)> = vec![
        (
            blocked,
            UndoneChange::ProgramBlocked {
                path: WindowsPath::new(r"C:\Apps\ace.exe"),
            },
        ),
        (
            folder,
            UndoneChange::FolderAllowed {
                path: WindowsPath::new(r"C:\Apps"),
            },
        ),
        (
            port,
            UndoneChange::PortOpened {
                port: 25565,
                restored_rule_name: None,
            },
        ),
    ];
    for (added, expected) in cases {
        let loop_record = UndoRecord {
            made_at_unix_seconds: 100,
            action: UndoAction::RulesEdit {
                added: Some(added),
                removed: Vec::new(),
                after: UndoEarlier::NotRecorded,
            },
        };
        let loop_view = last_change_view(&loop_record, 100, 1, None).expect("a view");
        assert_eq!(loop_view.change, expected);
    }
    let deleted: UndoRecord = UndoRecord {
        made_at_unix_seconds: 100,
        action: UndoAction::RulesEdit {
            added: None,
            removed: vec![ReplacedRule {
                index: 0,
                rule: allowed.clone(),
            }],
            after: UndoEarlier::NotRecorded,
        },
    };
    let deleted_view = last_change_view(&deleted, 100, 1, None).expect("a view");
    match deleted_view.change {
        UndoneChange::RuleDeleted {
            name,
            rule,
        } => {
            assert_eq!(name, None);
            assert_eq!(rule.action, Action::Allow);
        }
        other => panic!("unexpected undo description {other:?}"),
    }
    let changed: UndoRecord = UndoRecord {
        made_at_unix_seconds: 100,
        action: UndoAction::RulesEdit {
            added: Some(program_rule("a1", Action::Block)),
            removed: vec![ReplacedRule {
                index: 0,
                rule: allowed,
            }],
            after: UndoEarlier::NotRecorded,
        },
    };
    let changed_view = last_change_view(&changed, 100, 1, None).expect("a view");
    match changed_view.change {
        UndoneChange::RuleChanged {
            name,
            rule,
        } => {
            assert_eq!(name, None);
            assert_eq!(rule.action, Action::Allow);
        }
        other => panic!("unexpected undo description {other:?}"),
    }
}

/// Other-rule changes and opened ports name their restored rule.
#[test]
fn other_rule_and_open_port_undo_describe_their_restored_rule() {
    let restored: OtherRule = other_rule("File sharing", Action::Allow);
    let delete: UndoRecord = UndoRecord {
        made_at_unix_seconds: 100,
        action: UndoAction::RestoreOtherRule {
            rule: Box::new(restored.clone()),
        },
    };
    let delete_view = last_change_view(&delete, 100, 1, None).expect("a view");
    match delete_view.change {
        UndoneChange::RuleDeleted {
            name,
            rule,
        } => {
            assert_eq!(name, Some("File sharing".to_string()));
            let expected: RuleChoice = rule;
            assert_eq!(expected.local_port, None);
            assert_eq!(expected.action, Action::Allow);
        }
        other => panic!("unexpected undo description {other:?}"),
    }
    let before: OtherRule = other_rule("File sharing", Action::Block);
    let revert: UndoRecord = UndoRecord {
        made_at_unix_seconds: 100,
        action: UndoAction::RevertOtherRule {
            before: Box::new(before),
            after: Box::new(restored),
        },
    };
    let revert_view = last_change_view(&revert, 100, 1, None).expect("a view");
    match revert_view.change {
        UndoneChange::RuleChanged {
            name,
            rule,
        } => {
            assert_eq!(name, Some("File sharing".to_string()));
            assert_eq!(rule.action, Action::Block);
        }
        other => panic!("unexpected undo description {other:?}"),
    }
    let opened: UndoRecord = UndoRecord {
        made_at_unix_seconds: 100,
        action: UndoAction::OpenPort {
            added: Rule::new(
                "p1",
                Action::Allow,
                Target::Port {
                    port: 25565,
                    protocol: PortProtocol::Tcp,
                },
                Expiry::Forever,
            ),
            removed: Vec::new(),
            restored_other_rule: Some(Box::new(other_rule("Java", Action::Block))),
        },
    };
    let open_view = last_change_view(&opened, 100, 1, None).expect("a view");
    assert_eq!(
        open_view.change,
        UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: Some("Java".to_string()),
        }
    );
}

/// Whether undo can still run follows the one-minute window against the service clock.
#[test]
fn can_undo_ends_after_sixty_seconds_and_before_the_change() {
    let record: UndoRecord = UndoRecord {
        made_at_unix_seconds: 100,
        action: UndoAction::RulesEdit {
            added: Some(program_rule("a1", Action::Allow)),
            removed: Vec::new(),
            after: UndoEarlier::NotRecorded,
        },
    };
    assert!(
        last_change_view(&record, 100, 1, None)
            .expect("view")
            .can_undo
    );
    assert!(
        last_change_view(&record, 160, 1, None)
            .expect("view")
            .can_undo
    );
    assert!(
        !last_change_view(&record, 161, 1, None)
            .expect("view")
            .can_undo
    );
    assert!(
        !last_change_view(&record, 99, 1, None)
            .expect("view")
            .can_undo
    );
}
