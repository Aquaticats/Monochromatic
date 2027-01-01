//! Controls for the two-way rules of unlimited blocks.

/// What:
///     `super::*` is the `windows_rules` module under test:
///     `compute_windows_rules` and the exact rule types.
/// Why:
///     The controls compute the two-way (outgoing and incoming) rules of unlimited blocks
///     through the module's own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as windowsRules from './windows_rules.ts';
/// ```
use super::*;
/// What:
///     `crate::{ Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Protocol, Rule, Target, WindowsPath }` are the values under test.
/// Why:
///     The tests build stored rules and expected Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Protocol, Rule, Target, WindowsPath } from '../index.ts';
/// ```
use crate::{
    Action,
    Direction,
    Expiry,
    Limit,
    Networks,
    PortLimit,
    PortProtocol,
    Protocol,
    Rule,
    Target,
    WindowsPath,
};

/// Builds one program block rule for a present file without a limit.
fn unlimited_program_block(path: &str) -> Rule {
    return Rule::new(
        "T1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(path),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

/// Builds one folder block rule.
fn folder_block(path: &str) -> Rule {
    return Rule::new(
        "T1",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(path),
        },
        Expiry::Forever,
    );
}

/// Builds one present file.
fn file(path: &str) -> PresentFile {
    return PresentFile {
        path: WindowsPath::new(path),
        real_path: WindowsPath::new(path),
        signer: Signature::Unsigned,
    };
}

/// An unlimited program block makes an outgoing and an incoming rule on all networks.
#[test]
fn unlimited_program_block_makes_out_and_in_rules() {
    let block: Rule = unlimited_program_block(r"C:\Games\a.exe");
    let desired: DesiredRules = compute_windows_rules(
        std::slice::from_ref(&block),
        &[file(r"C:\Games\a.exe")],
        0,
        50,
    );
    assert_eq!(desired.rules.len(), 2);
    assert_eq!(desired.rules[0].name, windows_rule_name(&block));
    assert_eq!(desired.rules[1].name, windows_rule_name(&block));
    assert_eq!(desired.rules[0].direction, Direction::Outgoing);
    assert_eq!(desired.rules[1].direction, Direction::Incoming);
    for rule in &desired.rules {
        assert_eq!(rule.program, Some(WindowsPath::new(r"C:\Games\a.exe")));
        assert_eq!(rule.action, Action::Block);
        assert_eq!(rule.protocol, Protocol::Any);
        assert_eq!(rule.networks, Networks::ALL);
        assert!(rule.local_port.is_none());
        assert!(rule.remote_port.is_none());
        assert!(rule.address.is_none());
    }
}

/// A port-limited block and every allow stay outgoing-only.
#[test]
fn limited_block_and_allow_stay_outgoing_only() {
    let limited: Rule = Rule::new(
        "T1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Games\a.exe"),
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
    let allow: Rule = Rule::new(
        "T2",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Games\b.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let files: Vec<PresentFile> = vec![file(r"C:\Games\a.exe"), file(r"C:\Games\b.exe")];
    let limited_desired: DesiredRules =
        compute_windows_rules(std::slice::from_ref(&limited), &files, 0, 50);
    assert_eq!(limited_desired.rules.len(), 1);
    assert_eq!(limited_desired.rules[0].direction, Direction::Outgoing);
    let allow_desired: DesiredRules =
        compute_windows_rules(std::slice::from_ref(&allow), &files, 0, 50);
    assert_eq!(allow_desired.rules.len(), 1);
    assert_eq!(allow_desired.rules[0].direction, Direction::Outgoing);
}

/// A folder block makes two rules for every present program under it.
#[test]
fn folder_block_makes_two_rules_per_program() {
    let block: Rule = folder_block(r"C:\Games");
    let files: Vec<PresentFile> = vec![file(r"C:\Games\a.exe"), file(r"C:\Games\b.exe")];
    let desired: DesiredRules = compute_windows_rules(std::slice::from_ref(&block), &files, 0, 50);
    assert_eq!(desired.rules.len(), 4);
    assert_eq!(
        desired
            .rules
            .iter()
            .filter(|rule| return rule.direction == Direction::Incoming)
            .count(),
        2
    );
}
