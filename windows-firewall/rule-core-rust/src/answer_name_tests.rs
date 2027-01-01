//! Controls for the Windows rule name one stored answer gives its Windows rules.

/// What:
///     `super::*` is the `answer_name` module under test:
///     `windows_rule_name` and its private name-sanitizing helpers.
/// Why:
///     The controls call the rule-name builder and its private helpers
///     as the rest of the crate does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as answerName from './answer_name.ts';
/// ```
use super::*;
/// What:
///     `crate::{ Action, Expiry, Limit, PortLimit, PortProtocol, Rule, Target, WindowsPath }`
///     are the stored rule pieces the tests build.
/// Why:
///     Each target,
///     action and limit shapes the readable words after the id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, PortLimit, PortProtocol, Rule, Target, WindowsPath } from '../index.ts';
/// ```
use crate::{
    Action,
    Expiry,
    Limit,
    PortLimit,
    PortProtocol,
    Rule,
    Target,
    WindowsPath,
};

/// A folder answer names its action and folder in readable words after wfwc and its id.
#[test]
fn folder_name_carries_id_action_and_folder() {
    let rule: Rule = Rule::new(
        "7F3A",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Program Files\Adobe"),
        },
        Expiry::Forever,
    );
    assert_eq!(windows_rule_name(&rule), "wfwc 7F3A block Adobe");
}

/// A program answer names its action,
/// file and port or address limit.
#[test]
fn program_name_carries_action_program_and_limit() {
    let port_rule: Rule = Rule::new(
        "A1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: Some(Limit::Port {
                port: PortLimit {
                    port: 443,
                    protocol: PortProtocol::Tcp,
                },
            }),
        },
        Expiry::Forever,
    );
    assert_eq!(
        windows_rule_name(&port_rule),
        "wfwc A1 allow ace.exe port 443 tcp"
    );
    let address_rule: Rule = Rule::new(
        "A2",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: Some(Limit::Address {
                address: "2001:db8::/32".to_string(),
            }),
        },
        Expiry::Forever,
    );
    assert_eq!(
        windows_rule_name(&address_rule),
        "wfwc A2 block ace.exe address 2001:db8::/32"
    );
}

/// A visitors answer names its local port and protocol.
#[test]
fn port_name_carries_port_and_protocol() {
    let rule: Rule = Rule::new(
        "B7",
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Udp,
        },
        Expiry::Forever,
    );
    assert_eq!(windows_rule_name(&rule), "wfwc B7 allow port 25565 udp");
}

/// Unsafe punctuation and control characters become spaces,
/// and the result stays readable.
#[test]
fn unsafe_characters_are_replaced_and_spaces_collapse() {
    let rule: Rule = Rule::new(
        "A\"1\n",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new("C:\\Apps\\Bad\"Folder"),
        },
        Expiry::Forever,
    );
    let name: String = windows_rule_name(&rule);
    assert_eq!(name, "wfwc A 1 block Bad Folder");
    for character in name.chars() {
        assert!(
            character.is_alphanumeric() || matches!(character, ' ' | '-' | '_' | '.' | ':' | '/'),
            "unsafe character {character:?} in {name:?}"
        );
    }
}

/// A changed action gives a new name while the same id stays on the stored answer.
#[test]
fn changed_action_changes_the_name_but_not_the_id() {
    let block_rule: Rule = Rule::new(
        "C3",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::Forever,
    );
    let allow_rule: Rule = Rule::new(
        "C3",
        Action::Allow,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::Forever,
    );
    assert!(windows_rule_name(&block_rule) != windows_rule_name(&allow_rule));
    assert_eq!(block_rule.id, allow_rule.id);
}
