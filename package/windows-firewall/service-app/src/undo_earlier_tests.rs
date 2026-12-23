//! Controls for what an answer edit records about the earlier decision.

/// What:
///     `super::*` brings `decision_of` and the earlier-decision helpers of `undo_earlier.rs`
///     into this test file,
///     private names included.
/// Why:
///     The controls pass stored answers to those helpers and compare the returned earlier decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as undoEarlier from './undo_earlier.ts';
/// ```
use super::*;
/// What:
///     `UndoEarlier` is what applied to a target before an answer edit:
///     an `EarlierDecision` with its action and expiry,
///     or `NobodyDecided`.
/// Why:
///     The controls compare the earlier decision the helpers return with these expected values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoEarlier } from './data.ts';
/// ```
use crate::data::UndoEarlier;
/// What:
///     `Action` is allow or block,
///     `Expiry` when an answer ends,
///     `Rule` one stored answer,
///     `Target` what an answer covers and `WindowsPath` a normalized Windows path.
/// Why:
///     `program_rule` and `folder_rule` build stored rules ending `Forever` at these targets
///     so the earlier-decision helpers have answers to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Target,
    WindowsPath,
};

/// Builds one program rule with no limit at the test path.
fn program_rule(
    id: &str,
    action: Action,
    expiry: Expiry,
) -> Rule {
    return Rule::new(
        id,
        action,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: None,
        },
        expiry,
    );
}

/// Builds one folder rule at the given path.
fn folder_rule(
    id: &str,
    action: Action,
    path: &str,
) -> Rule {
    return Rule::new(
        id,
        action,
        Target::Folder {
            path: WindowsPath::new(path),
        },
        Expiry::Forever,
    );
}

/// A program edit records its active program or folder decision,
/// and nobody's decision when none covers it.
#[test]
fn program_edit_records_earlier_decision_or_nobody() {
    let target: Target = Target::Program {
        path: WindowsPath::new(r"C:\Apps\ace.exe"),
        signer: None,
        limit: None,
    };
    let folder: Rule = folder_rule("f1", Action::Block, r"C:\Apps");
    assert_eq!(
        earlier_decision(std::slice::from_ref(&folder), &target, 100, 4,),
        UndoEarlier::EarlierDecision {
            action: Action::Block,
            expiry: Expiry::Forever,
        },
    );
    let own: Rule = program_rule("p1", Action::Allow, Expiry::Forever);
    assert_eq!(
        earlier_decision(&[folder, own], &target, 100, 4),
        UndoEarlier::EarlierDecision {
            action: Action::Allow,
            expiry: Expiry::Forever,
        },
    );
    assert_eq!(
        earlier_decision(&[], &target, 100, 4),
        UndoEarlier::NobodyDecided,
    );
    let ended: Rule = program_rule(
        "p2",
        Action::Allow,
        Expiry::At {
            unix_seconds: 50,
        },
    );
    assert_eq!(
        earlier_decision(&[ended], &target, 100, 4),
        UndoEarlier::NobodyDecided,
    );
}

/// A folder edit records the innermost active folder decision or nobody's decision.
#[test]
fn folder_edit_records_innermost_folder_decision() {
    let target: Target = Target::Folder {
        path: WindowsPath::new(r"C:\Apps\Tools"),
    };
    let outer: Rule = folder_rule("f1", Action::Block, r"C:\Apps");
    let inner: Rule = folder_rule("f2", Action::Allow, r"C:\Apps\Tools");
    assert_eq!(
        earlier_decision(&[outer.clone(), inner.clone()], &target, 100, 4),
        UndoEarlier::EarlierDecision {
            action: Action::Allow,
            expiry: Expiry::Forever,
        },
    );
    assert_eq!(
        earlier_decision(&[outer], &target, 100, 4),
        UndoEarlier::EarlierDecision {
            action: Action::Block,
            expiry: Expiry::Forever,
        },
    );
    assert_eq!(
        earlier_decision(&[], &target, 100, 4),
        UndoEarlier::NobodyDecided,
    );
}

/// A port edit records its active visitors answer or nobody's decision.
#[test]
fn port_edit_records_earlier_port_decision() {
    let target: Target = Target::Port {
        port: 25565,
        protocol: wfwc_rule_core::PortProtocol::Tcp,
    };
    let port_rule: Rule = Rule::new(
        "p1",
        Action::Allow,
        target.clone(),
        Expiry::UntilRestart {
            boot_id: 4,
        },
    );
    assert_eq!(
        earlier_decision(&[port_rule], &target, 100, 4),
        UndoEarlier::EarlierDecision {
            action: Action::Allow,
            expiry: Expiry::UntilRestart {
                boot_id: 4,
            },
        },
    );
    assert_eq!(
        earlier_decision(&[], &target, 100, 4),
        UndoEarlier::NobodyDecided,
    );
}
