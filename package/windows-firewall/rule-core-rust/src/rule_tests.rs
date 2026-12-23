//! Controls for the one stored rule,
//! its targets and limits,
//! and the rules that ended.

/// What:
///     `super::*` is the `rule` module under test:
///     `Rule`,
///     `Action`,
///     `Target`,
///     `Limit`,
///     `Expiry` and `remove_ended`.
/// Why:
///     The controls build and filter stored rules with the module's own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as rule from './rule.ts';
/// ```
use super::*;
/// What:
///     `crate::WindowsPath` is the crate root's re-export of `windows_path::WindowsPath`,
///     one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The tests build program and folder target paths as Windows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../index.ts';
/// ```
use crate::WindowsPath;

/// A new rule carries its target and expiry with no separate limit field.
#[test]
fn rule_keeps_action_target_and_expiry() {
    let target: Target = Target::Program {
        path: WindowsPath::new(r"C:\Apps\app.exe"),
        signer: Some("Contoso".to_string()),
        limit: Some(Limit::Port {
            port: PortLimit {
                port: 443,
                protocol: PortProtocol::Tcp,
            },
        }),
    };
    // `Rule::new` builds the rule from its three fields;
    // `Some(...)` wraps the port protocol and the limit.
    let rule: Rule = Rule::new("T1", Action::Allow, target, Expiry::Forever);
    assert_eq!(rule.action, Action::Allow);
    assert_eq!(
        rule.target.limit(),
        Some(&Limit::Port {
            port: PortLimit {
                port: 443,
                protocol: PortProtocol::Tcp,
            },
        })
    );
    assert_eq!(rule.target.direction(), Direction::Outgoing);
    let folder: Target = Target::Folder {
        path: WindowsPath::new(r"C:\Games"),
    };
    let port: Target = Target::Port {
        port: 25565,
        protocol: PortProtocol::Tcp,
    };
    assert_eq!(folder.direction(), Direction::Outgoing);
    assert_eq!(port.direction(), Direction::Incoming);
}

/// A folder rule never carries a limit:
/// a limit stored by an older spelling is ignored.
#[test]
fn folder_rule_has_no_limit() {
    let stored_text: &str = r#"{"id":"T1","action":"block","target":{"kind":"folder","path":"C:\\Games","limit":{"kind":"port","port":{"port":443,"protocol":"tcp"}}},"expiry":"forever"}"#;
    let rule: Rule = serde_json::from_str(stored_text).expect("a folder rule parses");
    assert_eq!(rule.target.limit(), None);
}

/// An answer until restart stores Windows' boot id and lasts only while that id is the same.
#[test]
fn until_restart_compares_boot_id_for_equality() {
    let stored_text: &str = r#"{"id":"T1","action":"block","target":{"kind":"folder","path":"C:\\Games"},"expiry":{"until_restart":{"boot_id":4}}}"#;
    let rule: Rule = serde_json::from_str(stored_text).expect("an until-restart rule parses");
    assert!(rule.is_active(5_000, 4));
    assert!(!rule.is_active(5_000, 5));
    assert!(!rule.is_active(5_000, 3));
}

/// Each expiry kind answers for the right times and boot ids.
#[test]
fn expiry_kinds_and_boot_identity() {
    let timed: Expiry = Expiry::At {
        unix_seconds: 1_000,
    };
    // `Rule::is_active` takes the time instead of reading a clock.
    let at_rule: Rule = Rule::new(
        "T1",
        Action::Block,
        Target::Port {
            port: 80,
            protocol: PortProtocol::Tcp,
        },
        timed,
    );
    assert!(at_rule.is_active(999, 50));
    assert!(!at_rule.is_active(1_000, 50));
    assert!(!at_rule.is_active(1_001, 50));

    let until_restart: Rule = Rule::new(
        "T1",
        Action::Allow,
        Target::Port {
            port: 81,
            protocol: PortProtocol::Udp,
        },
        Expiry::UntilRestart {
            boot_id: 4,
        },
    );
    // The same boot id is the same start of Windows, whatever the clock says.
    assert!(until_restart.is_active(5_000, 4));
    assert!(until_restart.is_active(1_000, 4));
    // The ids Windows gave over two restarts were 4, 5 and 6.
    assert!(!until_restart.is_active(5_000, 5));
    assert!(!until_restart.is_active(5_000, 6));
    assert!(!until_restart.is_active(5_000, 3));

    let forever: Rule = Rule::new(
        "T1",
        Action::Allow,
        Target::Port {
            port: 82,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    assert!(forever.is_active(5_000, 50));
    assert!(forever.is_active(5_000, 9_000));
}

/// Removing ended rules drops timed rules at their time and restart rules for another boot,
/// while keeping every rule that still applies.
#[test]
fn remove_ended_keeps_active_rules() {
    // `vec!` builds the mutable list the function changes; each entry is one rule.
    let mut rules: Vec<Rule> = vec![
        Rule::new(
            "T1",
            Action::Allow,
            Target::Port {
                port: 80,
                protocol: PortProtocol::Tcp,
            },
            Expiry::At {
                unix_seconds: 1_000,
            },
        ),
        Rule::new(
            "T1",
            Action::Allow,
            Target::Port {
                port: 81,
                protocol: PortProtocol::Tcp,
            },
            Expiry::UntilRestart {
                boot_id: 4,
            },
        ),
        Rule::new(
            "T1",
            Action::Allow,
            Target::Port {
                port: 82,
                protocol: PortProtocol::Tcp,
            },
            Expiry::Forever,
        ),
    ];
    remove_ended(&mut rules, 1_000, 5);
    assert_eq!(rules.len(), 1);
    assert_eq!(
        rules[0].target,
        Target::Port {
            port: 82,
            protocol: PortProtocol::Tcp,
        }
    );
}
