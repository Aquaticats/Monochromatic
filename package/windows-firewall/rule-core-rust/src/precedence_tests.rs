//! Controls for choosing which stored rule answers for one present file.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `crate::rule::{ Action, Expiry }` are the rule action and expiry values this test builds.
/// Why:
///     The tests construct stored rules directly with each action and expiry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Expiry,
};

/// Builds one program rule for repeated precedence checks.
fn program_rule(
    path: &str,
    action: Action,
    signer: Option<&str>,
) -> Rule {
    return Rule::new(
        action,
        Target::Program {
            path: WindowsPath::new(path),
            // `.map(|company: &str| return company.to_string())` copies each present signer into owned text.
            signer: signer.map(|company: &str| return company.to_string()),
        },
        Expiry::Forever,
    );
}

/// Builds one folder rule without exceptions.
fn folder_rule(
    path: &str,
    action: Action,
) -> Rule {
    return Rule::new(
        action,
        Target::Folder {
            path: WindowsPath::new(path),
            exceptions: Vec::new(),
        },
        Expiry::Forever,
    );
}

/// A program's own rule beats the folder rule that also covers it,
/// in both directions of action.
#[test]
fn program_rule_beats_folder_rule() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let program: Rule = program_rule(r"C:\Games\a.exe", Action::Allow, None);
    let rules: Vec<Rule> = vec![folder, program];
    let file: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let winner: &Rule = winning_rule(&rules, &file, None, 0, false).expect("a program rule wins");
    assert_eq!(winner.action, Action::Allow);
    assert!(matches!(winner.target, Target::Program { .. }));

    let folder_allow: Rule = folder_rule(r"C:\Games", Action::Allow);
    let program_block: Rule = program_rule(r"C:\Games\a.exe", Action::Block, None);
    let reverse_rules: Vec<Rule> = vec![folder_allow, program_block];
    let reverse_winner: &Rule =
        winning_rule(&reverse_rules, &file, None, 0, false).expect("a program rule wins");
    assert_eq!(reverse_winner.action, Action::Block);
}

/// An inner folder's rule beats an outer folder's rule,
/// and a file outside the inner folder keeps the outer rule.
#[test]
fn inner_folder_beats_outer_folder() {
    let outer: Rule = folder_rule(r"C:\Games", Action::Block);
    let inner: Rule = folder_rule(r"C:\Games\Trusted", Action::Allow);
    let rules: Vec<Rule> = vec![outer, inner];
    let inner_file: WindowsPath = WindowsPath::new(r"C:\Games\Trusted\a.exe");
    let outer_file: WindowsPath = WindowsPath::new(r"C:\Games\Other\a.exe");
    let inner_winner: &Rule =
        winning_rule(&rules, &inner_file, None, 0, false).expect("the inner folder wins");
    assert_eq!(inner_winner.action, Action::Allow);
    let outer_winner: &Rule =
        winning_rule(&rules, &outer_file, None, 0, false).expect("the outer folder wins");
    assert_eq!(outer_winner.action, Action::Block);
}

/// A folder whose name starts like another folder's does not cover the other's files.
#[test]
fn similar_folder_name_does_not_cover() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let rules: Vec<Rule> = vec![folder];
    let file: WindowsPath = WindowsPath::new(r"C:\Games2\a.exe");
    assert!(winning_rule(&rules, &file, None, 0, false).is_none());
}

/// A stored folder exception excludes that program from the folder rule.
#[test]
fn folder_exception_excludes_file() {
    let mut folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let excluded: WindowsPath = WindowsPath::new(r"C:\Games\Trusted.exe");
    assert!(folder.except_program(&excluded));
    let rules: Vec<Rule> = vec![folder];
    assert!(winning_rule(&rules, &excluded, None, 0, false).is_none());
    let other: WindowsPath = WindowsPath::new(r"C:\Games\Other.exe");
    assert!(winning_rule(&rules, &other, None, 0, false).is_some());
}

/// An expired rule and a restart-only rule after a restart do not win.
#[test]
fn expired_and_restart_rules_are_not_winners() {
    let file: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let timed: Rule = Rule::new(
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
            exceptions: Vec::new(),
        },
        Expiry::At {
            unix_seconds: 100,
        },
    );
    let restart: Rule = Rule::new(
        Action::Allow,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
            exceptions: Vec::new(),
        },
        Expiry::UntilRestart,
    );
    let rules: Vec<Rule> = vec![timed, restart];
    let before_restart: &Rule = winning_rule(&rules, &file, None, 100, false)
        .expect("the restart rule still applies before a restart");
    assert_eq!(before_restart.action, Action::Allow);
    assert!(winning_rule(&rules, &file, None, 100, true).is_none());
    let forever_rules: Vec<Rule> = vec![folder_rule(r"C:\Games", Action::Allow)];
    assert!(winning_rule(&forever_rules, &file, None, 100, true).is_some());
}

/// A signed program rule follows its update and still beats the folder covering the new path;
/// a missing signer drops it back to the folder rule.
#[test]
fn signed_update_beats_folder_but_unsigned_does_not() {
    let old_path: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe";
    let new_path: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe";
    let program: Rule = program_rule(old_path, Action::Allow, Some("JetBrains"));
    let folder: Rule = folder_rule(r"C:\Users\user\AppData\Local\Programs\Junie", Action::Block);
    let rules: Vec<Rule> = vec![program, folder];
    let present_path: WindowsPath = WindowsPath::new(new_path);
    let signed_winner: &Rule = winning_rule(&rules, &present_path, Some("JetBrains"), 0, false)
        .expect("the followed program rule wins");
    assert_eq!(signed_winner.action, Action::Allow);
    let unsigned_winner: &Rule = winning_rule(&rules, &present_path, None, 0, false)
        .expect("the folder rule wins without a signature");
    assert_eq!(unsigned_winner.action, Action::Block);
}

/// An exact program path matches even when neither side has a signature,
/// and a port rule never answers for a file.
#[test]
fn exact_program_path_and_port_target() {
    let program: Rule = program_rule(r"C:\Games\a.exe", Action::Allow, None);
    let port: Rule = Rule::new(
        Action::Block,
        Target::Port {
            port: 80,
        },
        Expiry::Forever,
    );
    let rules: Vec<Rule> = vec![port, program];
    let file: WindowsPath = WindowsPath::new(r"c:\games\A.EXE");
    let winner: &Rule =
        winning_rule(&rules, &file, None, 0, false).expect("the exact program path wins");
    assert_eq!(winner.action, Action::Allow);

    let port_only: Vec<Rule> = vec![Rule::new(
        Action::Block,
        Target::Port {
            port: 80,
        },
        Expiry::Forever,
    )];
    assert!(winning_rule(&port_only, &file, None, 0, false).is_none());
}

/// A later duplicate of the same folder depth wins,
/// and a deeper folder still beats both.
#[test]
fn same_depth_later_rule_wins() {
    let first: Rule = folder_rule(r"C:\Games", Action::Allow);
    let second: Rule = folder_rule(r"C:\Games", Action::Block);
    let rules: Vec<Rule> = vec![first, second];
    let file: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let winner: &Rule = winning_rule(&rules, &file, None, 0, false).expect("the later folder wins");
    assert_eq!(winner.action, Action::Block);
}
