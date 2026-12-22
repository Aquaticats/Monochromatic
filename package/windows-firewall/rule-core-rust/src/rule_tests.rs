//! Controls for the one stored rule and the rules that ended.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `crate::WindowsPath` is the crate's case-insensitive Windows path text.
/// Why:
///     The tests build paths for program targets and folder exceptions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../index.ts';
/// ```
use crate::WindowsPath;

/// A new rule has no port or address limit,
/// and the builder methods add each limit.
#[test]
fn builders_add_port_and_address_limits() {
    let target: Target = Target::Program {
        path: WindowsPath::new(r"C:\Apps\app.exe"),
        signer: Some("Contoso".to_string()),
    };
    // `Rule::new` builds the rule with `None` in both limit fields;
    // `with_port` and `with_address` wrap values with `Some(...)`.
    let rule: Rule = Rule::new(Action::Allow, target, Expiry::Forever)
        .with_port(443)
        .with_address("192.168.1.10");
    assert_eq!(rule.port, Some(443));
    assert_eq!(rule.address.as_deref(), Some("192.168.1.10"));
    assert_eq!(rule.action, Action::Allow);
}

/// Each expiry kind answers for the right times and restart state.
#[test]
fn expiry_kinds() {
    let timed: Expiry = Expiry::At {
        unix_seconds: 1_000,
    };
    // `Rule::is_active` takes the time instead of reading a clock.
    let at_rule: Rule = Rule::new(
        Action::Block,
        Target::Port {
            port: 80,
        },
        timed,
    );
    assert!(at_rule.is_active(999, false));
    assert!(!at_rule.is_active(1_000, false));
    assert!(!at_rule.is_active(1_001, false));

    let until_restart: Rule = Rule::new(
        Action::Allow,
        Target::Port {
            port: 81,
        },
        Expiry::UntilRestart,
    );
    assert!(until_restart.is_active(5_000, false));
    assert!(!until_restart.is_active(5_000, true));

    let forever: Rule = Rule::new(
        Action::Allow,
        Target::Port {
            port: 82,
        },
        Expiry::Forever,
    );
    assert!(forever.is_active(5_000, false));
    assert!(forever.is_active(5_000, true));
}

/// Removing ended rules drops timed rules at their time and restart rules after a restart,
/// while keeping every rule that still applies.
#[test]
fn remove_ended_keeps_active_rules() {
    let mut rules: Vec<Rule> = vec![
        Rule::new(
            Action::Allow,
            Target::Port {
                port: 80,
            },
            Expiry::At {
                unix_seconds: 1_000,
            },
        ),
        Rule::new(
            Action::Allow,
            Target::Port {
                port: 81,
            },
            Expiry::UntilRestart,
        ),
        Rule::new(
            Action::Allow,
            Target::Port {
                port: 82,
            },
            Expiry::Forever,
        ),
    ];
    remove_ended(&mut rules, 1_000, true);
    assert_eq!(rules.len(), 1);
    assert_eq!(
        rules[0].target,
        Target::Port {
            port: 82
        }
    );
}

/// A folder exception is added once,
/// compares without regard to case,
/// and is kept beside the folder target.
#[test]
fn folder_exception_is_stored_once() {
    let mut folder: Rule = Rule::new(
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
            exceptions: Vec::new(),
        },
        Expiry::Forever,
    );
    let program: WindowsPath = WindowsPath::new(r"C:\Games\Trusted.exe");
    assert!(folder.except_program(&program));
    assert!(!folder.except_program(&WindowsPath::new(r"c:\games\trusted.exe")));
    // `match` extracts the exception list to check what was stored.
    let Target::Folder {
        exceptions,
        ..
    } = &folder.target
    else {
        panic!("the target is a folder");
    };
    assert_eq!(exceptions.len(), 1);
    assert_eq!(exceptions[0], program);
}

/// Only a folder rule has exceptions,
/// so a program or port target refuses one.
#[test]
fn except_program_refuses_other_targets() {
    let program: WindowsPath = WindowsPath::new(r"C:\Apps\app.exe");
    let mut program_rule: Rule = Rule::new(
        Action::Allow,
        Target::Program {
            path: program.clone(),
            signer: None,
        },
        Expiry::Forever,
    );
    assert!(!program_rule.except_program(&program));
    let mut port_rule: Rule = Rule::new(
        Action::Allow,
        Target::Port {
            port: 443,
        },
        Expiry::Forever,
    );
    assert!(!port_rule.except_program(&program));
}
