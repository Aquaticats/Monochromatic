//! Controls for putting a new answer into the stored rules,
//! in place of the answer already there for the same thing.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `crate::rule::{ Action, Expiry, Limit, PortLimit, PortProtocol, Rule, Target }` are the
///     stored rule pieces the tests build.
/// Why:
///     The tests construct every target shape and limit an answer can carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, PortLimit, PortProtocol, Rule, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Expiry,
    Limit,
    PortLimit,
    PortProtocol,
    Rule,
    Target,
};
/// What:
///     `crate::windows_path::WindowsPath` is the crate's case-insensitive Windows path text.
/// Why:
///     Program and folder targets compare paths without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// Builds one forever program rule with a signer and optional limit.
fn program_rule(
    path: &str,
    signer: Option<&str>,
    limit: Option<Limit>,
    action: Action,
) -> Rule {
    return Rule::new(
        action,
        Target::Program {
            path: WindowsPath::new(path),
            signer: signer.map(|company: &str| return company.to_string()),
            limit,
        },
        Expiry::Forever,
    );
}

/// Builds one forever folder rule without a limit.
fn folder_rule(
    path: &str,
    action: Action,
) -> Rule {
    return Rule::new(
        action,
        Target::Folder {
            path: WindowsPath::new(path),
        },
        Expiry::Forever,
    );
}

/// Builds one forever port rule with its protocol.
fn port_rule(
    port: u16,
    protocol: PortProtocol,
    action: Action,
) -> Rule {
    return Rule::new(
        action,
        Target::Port {
            port,
            protocol,
        },
        Expiry::Forever,
    );
}

/// Builds the TCP port limit used by the program tests.
fn tcp_port_limit(port: u16) -> Limit {
    return Limit::Port {
        port: PortLimit {
            port,
            protocol: PortProtocol::Tcp,
        },
    };
}

/// A program answer with the same path and the same limit replaces the stored answer,
/// whatever the action or expiry,
/// and hands the old rule back.
#[test]
fn put_answer_replaces_program_with_same_path_and_limit() {
    let stored: Rule = Rule::new(
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Games\a.exe"),
            signer: None,
            limit: Some(tcp_port_limit(443)),
        },
        Expiry::At {
            unix_seconds: 100,
        },
    );
    let incoming: Rule = program_rule(
        r"c:\games\A.EXE",
        None,
        Some(tcp_port_limit(443)),
        Action::Block,
    );
    // `vec!` builds the mutable stored list the function changes.
    let mut rules: Vec<Rule> = vec![stored.clone()];
    let replaced: Vec<Rule> = put_answer(&mut rules, incoming.clone());
    assert_eq!(replaced, vec![stored]);
    assert_eq!(rules, vec![incoming]);
}

/// A program answer with another limit is a different thing and is added beside the stored one.
#[test]
fn put_answer_keeps_program_with_another_limit() {
    let limited: Rule = program_rule(
        r"C:\Games\a.exe",
        None,
        Some(tcp_port_limit(443)),
        Action::Allow,
    );
    let unlimited: Rule = program_rule(r"C:\Games\a.exe", None, None, Action::Allow);
    let mut rules: Vec<Rule> = vec![limited.clone()];
    let replaced: Vec<Rule> = put_answer(&mut rules, unlimited.clone());
    assert!(replaced.is_empty());
    assert_eq!(rules, vec![limited, unlimited]);
}

/// A program answer replaces the stored answer for an older version the rule follows.
#[test]
fn put_answer_replaces_followed_older_version() {
    let stored: Rule = program_rule(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe",
        Some("JetBrains"),
        None,
        Action::Allow,
    );
    let incoming: Rule = program_rule(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe",
        Some("JetBrains"),
        None,
        Action::Block,
    );
    let mut rules: Vec<Rule> = vec![stored.clone()];
    let replaced: Vec<Rule> = put_answer(&mut rules, incoming.clone());
    assert_eq!(replaced, vec![stored]);
    assert_eq!(rules, vec![incoming]);
}

/// An older version without the same valid signer is not the same thing.
#[test]
fn put_answer_keeps_older_version_without_same_signer() {
    let unsigned_old: Rule = program_rule(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe",
        None,
        None,
        Action::Allow,
    );
    let signed_new: Rule = program_rule(
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe",
        Some("JetBrains"),
        None,
        Action::Allow,
    );
    let mut rules: Vec<Rule> = vec![unsigned_old.clone()];
    let replaced: Vec<Rule> = put_answer(&mut rules, signed_new.clone());
    assert!(replaced.is_empty());
    assert_eq!(rules, vec![unsigned_old, signed_new]);
}

/// Folder and port answers replace the stored rule for the same folder or the same port and protocol.
#[test]
fn put_answer_replaces_same_folder_and_same_port() {
    let stored_folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let incoming_folder: Rule = folder_rule(r"c:\games", Action::Allow);
    let mut folder_rules: Vec<Rule> = vec![stored_folder.clone()];
    let replaced_folder: Vec<Rule> = put_answer(&mut folder_rules, incoming_folder.clone());
    assert_eq!(replaced_folder, vec![stored_folder]);
    assert_eq!(folder_rules, vec![incoming_folder]);

    let stored_port: Rule = port_rule(25565, PortProtocol::Tcp, Action::Allow);
    let incoming_port: Rule = port_rule(25565, PortProtocol::Tcp, Action::Block);
    let mut port_rules: Vec<Rule> = vec![stored_port.clone()];
    let replaced_port: Vec<Rule> = put_answer(&mut port_rules, incoming_port.clone());
    assert_eq!(replaced_port, vec![stored_port]);
    assert_eq!(port_rules, vec![incoming_port]);
}

/// A folder with another path,
/// a port with another protocol and a port with another number are other things.
#[test]
fn put_answer_keeps_folder_and_port_with_other_values() {
    let stored_folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let other_folder: Rule = folder_rule(r"C:\Games\Other", Action::Allow);
    let mut folder_rules: Vec<Rule> = vec![stored_folder.clone()];
    let replaced_folder: Vec<Rule> = put_answer(&mut folder_rules, other_folder.clone());
    assert!(replaced_folder.is_empty());
    assert_eq!(folder_rules, vec![stored_folder, other_folder]);

    let stored_port: Rule = port_rule(25565, PortProtocol::Tcp, Action::Allow);
    let other_protocol: Rule = port_rule(25565, PortProtocol::Udp, Action::Allow);
    let mut protocol_rules: Vec<Rule> = vec![stored_port.clone()];
    let replaced_protocol: Vec<Rule> = put_answer(&mut protocol_rules, other_protocol.clone());
    assert!(replaced_protocol.is_empty());
    assert_eq!(protocol_rules, vec![stored_port, other_protocol]);

    let stored_number: Rule = port_rule(25565, PortProtocol::Tcp, Action::Allow);
    let other_number: Rule = port_rule(25566, PortProtocol::Tcp, Action::Allow);
    let mut number_rules: Vec<Rule> = vec![stored_number.clone()];
    let replaced_number: Vec<Rule> = put_answer(&mut number_rules, other_number.clone());
    assert!(replaced_number.is_empty());
    assert_eq!(number_rules, vec![stored_number, other_number]);
}

/// Every stored copy of the same thing is replaced,
/// the new answer goes at the end and the removed copies come back in their old order.
#[test]
fn put_answer_returns_every_replaced_copy_and_appends_new_answer() {
    let unrelated: Rule = port_rule(53, PortProtocol::Udp, Action::Allow);
    let first_old: Rule = folder_rule(r"C:\Games", Action::Block);
    let second_old: Rule = folder_rule(r"C:\Games", Action::Allow);
    let incoming: Rule = folder_rule(r"C:\Games", Action::Block);
    let mut rules: Vec<Rule> = vec![unrelated.clone(), first_old.clone(), second_old.clone()];
    let replaced: Vec<Rule> = put_answer(&mut rules, incoming.clone());
    assert_eq!(replaced, vec![first_old, second_old]);
    assert_eq!(rules, vec![unrelated, incoming]);
}

/// Answers of different target kinds never replace each other.
#[test]
fn put_answer_never_replaces_another_target_kind() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let program: Rule = program_rule(r"C:\Games\a.exe", None, None, Action::Allow);
    let mut rules: Vec<Rule> = vec![folder.clone()];
    let replaced: Vec<Rule> = put_answer(&mut rules, program.clone());
    assert!(replaced.is_empty());
    assert_eq!(rules, vec![folder, program]);

    let stored_program: Rule = program_rule(r"C:\Games\a.exe", None, None, Action::Allow);
    let incoming_folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let mut reverse_rules: Vec<Rule> = vec![stored_program.clone()];
    let reverse_replaced: Vec<Rule> = put_answer(&mut reverse_rules, incoming_folder.clone());
    assert!(reverse_replaced.is_empty());
    assert_eq!(reverse_rules, vec![stored_program, incoming_folder]);
}
