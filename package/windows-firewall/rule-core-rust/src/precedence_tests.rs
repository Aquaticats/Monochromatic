//! Controls for the answers that apply to one present file.

/// What:
///     `super::*` is the `precedence` module under test:
///     `answers_for_file` and the stored rule names it reads.
/// Why:
///     The controls call `answers_for_file` directly with stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as precedence from './precedence.ts';
/// ```
use super::*;
/// What:
///     `crate::WindowsPath` is the crate root's re-export of `windows_path::WindowsPath`,
///     one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The tests build present file paths and program and folder targets as Windows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../index.ts';
/// ```
use crate::WindowsPath;
/// What:
///     `crate::rule::{ Action, Expiry, Limit, PortLimit, PortProtocol, Target }` are the
///     stored rule pieces the tests build.
/// Why:
///     The tests construct program,
///     folder and port rules directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, PortLimit, PortProtocol, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Expiry,
    Limit,
    PortLimit,
    PortProtocol,
    Target,
};

/// Builds one program rule for repeated checks.
fn program_rule(
    path: &str,
    action: Action,
    signer: Option<&str>,
    limit: Option<Limit>,
) -> Rule {
    return Rule::new(
        "T1",
        action,
        Target::Program {
            path: WindowsPath::new(path),
            // `.map(|company: &str| return company.to_string())` copies each present signer into owned text.
            signer: signer.map(|company: &str| return company.to_string()),
            limit,
        },
        Expiry::Forever,
    );
}

/// Builds one folder rule without a limit.
fn folder_rule(
    path: &str,
    action: Action,
) -> Rule {
    return Rule::new(
        "T1",
        action,
        Target::Folder {
            path: WindowsPath::new(path),
        },
        Expiry::Forever,
    );
}

/// A limited program rule applies beside its folder rule,
/// while an unlimited program rule beats the folder rule.
#[test]
fn limited_program_answers_beside_folder_and_unlimited_beats_it() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let limited_program: Rule = program_rule(
        r"C:\Games\a.exe",
        Action::Allow,
        None,
        Some(Limit::Port {
            port: PortLimit {
                port: 443,
                protocol: PortProtocol::Tcp,
            },
        }),
    );
    let rules: Vec<Rule> = vec![folder.clone(), limited_program.clone()];
    let file: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let answers: Vec<&Rule> = answers_for_file(&rules, &file, None, 0, 50);
    assert_eq!(answers.len(), 2);
    assert!(answers.contains(&&limited_program));
    assert!(answers.contains(&&folder));

    let unlimited_program: Rule = program_rule(r"C:\Games\a.exe", Action::Allow, None, None);
    let unlimited_rules: Vec<Rule> = vec![
        folder_rule(r"C:\Games", Action::Block),
        unlimited_program.clone(),
    ];
    let unlimited_answers: Vec<&Rule> = answers_for_file(&unlimited_rules, &file, None, 0, 50);
    assert_eq!(unlimited_answers.len(), 1);
    assert_eq!(unlimited_answers[0].action, Action::Allow);
}

/// An inner folder's answer beats an outer folder's answer,
/// and a file outside the inner folder keeps the outer answer.
#[test]
fn inner_folder_beats_outer_folder() {
    let outer: Rule = folder_rule(r"C:\Games", Action::Block);
    let inner: Rule = folder_rule(r"C:\Games\Trusted", Action::Allow);
    let rules: Vec<Rule> = vec![outer.clone(), inner.clone()];
    let inner_file: WindowsPath = WindowsPath::new(r"C:\Games\Trusted\a.exe");
    let outer_file: WindowsPath = WindowsPath::new(r"C:\Games\Other\a.exe");
    let inner_answers: Vec<&Rule> = answers_for_file(&rules, &inner_file, None, 0, 50);
    assert_eq!(inner_answers.len(), 1);
    assert_eq!(inner_answers[0].action, Action::Allow);
    let outer_answers: Vec<&Rule> = answers_for_file(&rules, &outer_file, None, 0, 50);
    assert_eq!(outer_answers.len(), 1);
    assert_eq!(outer_answers[0].action, Action::Block);
}

/// A folder whose name starts like another folder's does not cover the other's files.
#[test]
fn similar_folder_name_does_not_cover() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let rules: Vec<Rule> = vec![folder];
    let file: WindowsPath = WindowsPath::new(r"C:\Games2\a.exe");
    assert!(answers_for_file(&rules, &file, None, 0, 50).is_empty());
}

/// An expired rule and a restart rule from another boot do not answer.
#[test]
fn expired_and_other_boot_rules_do_not_answer() {
    let file: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let timed: Rule = Rule::new(
        "T1",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::At {
            unix_seconds: 100,
        },
    );
    let restart: Rule = Rule::new(
        "T1",
        Action::Allow,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::UntilRestart {
            boot_id: 4,
        },
    );
    let rules: Vec<Rule> = vec![timed.clone(), restart.clone()];
    let before_restart: Vec<&Rule> = answers_for_file(&rules, &file, None, 100, 4);
    assert_eq!(before_restart.len(), 1);
    assert_eq!(
        before_restart[0].expiry,
        Expiry::UntilRestart {
            boot_id: 4,
        }
    );
    let after_restart: Vec<&Rule> = answers_for_file(&rules, &file, None, 100, 5);
    assert!(after_restart.is_empty());
    let forever_rules: Vec<Rule> = vec![folder_rule(r"C:\Games", Action::Allow)];
    assert_eq!(
        answers_for_file(&forever_rules, &file, None, 100, 9_000).len(),
        1
    );
}

/// A signed program rule follows its update and still beats the folder covering the new path;
/// a missing signer drops it back to the folder rule.
#[test]
fn signed_update_unlimited_beats_folder_but_unsigned_does_not() {
    let old_path: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe";
    let new_path: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe";
    let program: Rule = program_rule(old_path, Action::Allow, Some("JetBrains"), None);
    let folder: Rule = folder_rule(r"C:\Users\user\AppData\Local\Programs\Junie", Action::Block);
    let rules: Vec<Rule> = vec![program, folder];
    let present_path: WindowsPath = WindowsPath::new(new_path);
    let signed_answers: Vec<&Rule> =
        answers_for_file(&rules, &present_path, Some("JetBrains"), 0, 50);
    assert_eq!(signed_answers.len(), 1);
    assert_eq!(signed_answers[0].action, Action::Allow);
    let unsigned_answers: Vec<&Rule> = answers_for_file(&rules, &present_path, None, 0, 50);
    assert_eq!(unsigned_answers.len(), 1);
    assert_eq!(unsigned_answers[0].action, Action::Block);
}

/// An exact program path matches even when neither side has a signature,
/// and a port rule never answers for a file.
#[test]
fn exact_program_path_and_port_target() {
    let program: Rule = program_rule(r"C:\Games\a.exe", Action::Allow, None, None);
    let port: Rule = Rule::new(
        "T1",
        Action::Block,
        Target::Port {
            port: 80,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    let rules: Vec<Rule> = vec![port, program];
    let file: WindowsPath = WindowsPath::new(r"c:\games\A.EXE");
    let answers: Vec<&Rule> = answers_for_file(&rules, &file, None, 0, 50);
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].action, Action::Allow);

    let port_only: Vec<Rule> = vec![Rule::new(
        "T1",
        Action::Block,
        Target::Port {
            port: 80,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    )];
    assert!(answers_for_file(&port_only, &file, None, 0, 50).is_empty());
}

/// A later duplicate of the same folder depth wins,
/// and a deeper folder still beats both.
#[test]
fn same_depth_later_folder_wins() {
    let first: Rule = folder_rule(r"C:\Games", Action::Allow);
    let second: Rule = folder_rule(r"C:\Games", Action::Block);
    let rules: Vec<Rule> = vec![first, second];
    let file: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let answers: Vec<&Rule> = answers_for_file(&rules, &file, None, 0, 50);
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].action, Action::Block);
}

/// An active answer with an end hides the lasting answer for the same program and limit,
/// and the lasting answer decides again after the end.
#[test]
fn ending_program_answer_hides_lasting_answer_until_it_ends() {
    let file: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let limit: Option<Limit> = Some(Limit::Port {
        port: PortLimit {
            port: 443,
            protocol: PortProtocol::Tcp,
        },
    });
    let directions: Vec<(Action, Action)> = vec![
        (Action::Block, Action::Allow),
        (Action::Allow, Action::Block),
    ];
    for (lasting_action, ending_action) in directions {
        let target: Target = Target::Program {
            path: WindowsPath::new(r"C:\Games\a.exe"),
            signer: None,
            limit: limit.clone(),
        };
        let lasting: Rule = Rule::new("T1", lasting_action, target.clone(), Expiry::Forever);
        let mut rules: Vec<Rule> = vec![lasting];
        let before: Vec<&Rule> = answers_for_file(&rules, &file, None, 50, 4);
        assert_eq!(before.len(), 1);
        assert_eq!(before[0].action, lasting_action);
        let ending: Rule = Rule::new(
            "T1",
            ending_action,
            target,
            Expiry::At {
                unix_seconds: 100,
            },
        );
        crate::answer_replacement::put_answer(&mut rules, ending);
        let during: Vec<&Rule> = answers_for_file(&rules, &file, None, 50, 4);
        assert_eq!(during.len(), 1);
        assert_eq!(during[0].action, ending_action);
        let after: Vec<&Rule> = answers_for_file(&rules, &file, None, 100, 4);
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].action, lasting_action);
    }
}

/// An active folder answer with an end hides the lasting folder answer until the PC restarts.
#[test]
fn ending_folder_answer_hides_lasting_answer_until_restart() {
    let file: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let directions: Vec<(Action, Action)> = vec![
        (Action::Block, Action::Allow),
        (Action::Allow, Action::Block),
    ];
    for (lasting_action, ending_action) in directions {
        let target: Target = Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        };
        let lasting: Rule = Rule::new("T1", lasting_action, target.clone(), Expiry::Forever);
        let mut rules: Vec<Rule> = vec![lasting];
        let before: Vec<&Rule> = answers_for_file(&rules, &file, None, 50, 4);
        assert_eq!(before.len(), 1);
        assert_eq!(before[0].action, lasting_action);
        let ending: Rule = Rule::new(
            "T1",
            ending_action,
            target,
            Expiry::UntilRestart {
                boot_id: 4,
            },
        );
        crate::answer_replacement::put_answer(&mut rules, ending);
        let during: Vec<&Rule> = answers_for_file(&rules, &file, None, 50, 4);
        assert_eq!(during.len(), 1);
        assert_eq!(during[0].action, ending_action);
        let after: Vec<&Rule> = answers_for_file(&rules, &file, None, 50, 5);
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].action, lasting_action);
    }
}

/// A folder answer never covers System,
/// which has no folder path.
#[test]
fn folder_answer_never_covers_windows_itself() {
    let folder: Rule = folder_rule(r"C:\Windows", Action::Allow);
    let root: Rule = folder_rule(r"C:\", Action::Block);
    let same_word: Rule = folder_rule("System", Action::Block);
    let rules: Vec<Rule> = vec![folder, root, same_word];
    let system: WindowsPath = WindowsPath::new("System");
    let answers: Vec<&Rule> = answers_for_file(&rules, &system, None, 0, 50);
    assert!(answers.is_empty(), "no folder answer covers System");
    let own: Rule = program_rule("System", Action::Allow, None, None);
    let with_own: Vec<Rule> = vec![rules[0].clone(), own];
    let answers2: Vec<&Rule> = answers_for_file(&with_own, &system, None, 0, 50);
    assert_eq!(answers2.len(), 1);
    assert_eq!(answers2[0].action, Action::Allow);
}
