//! Controls for the exact Windows rules a set of stored rules requires,
//! the conflicts they report,
//! and the smallest additions and removals against the rules that exist.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `crate::{ Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Protocol, Rule, Target, WindowsPath }`
///     are the stored and Windows rule pieces the tests build.
/// Why:
///     The tests construct every target,
///     limit and expected Windows rule directly.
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

/// Builds one program rule for a present file.
fn program_rule(
    path: &str,
    action: Action,
    signer: Option<&str>,
    limit: Option<Limit>,
) -> Rule {
    return Rule::new(
        action,
        Target::Program {
            path: WindowsPath::new(path),
            // `.map` copies a present signer into owned text; `.to_string()` allocates that text.
            signer: signer.map(|company: &str| return company.to_string()),
            limit,
        },
        Expiry::Forever,
    );
}

/// Builds one folder rule,
/// which never carries a limit.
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

/// Builds one present file with a signer and the same real path.
fn present(
    path: &str,
    signer: Option<&str>,
) -> PresentFile {
    return present_real(path, path, signer);
}

/// Builds one present file whose path as found differs from its real path through a link,
/// with a signer.
fn present_real(
    path: &str,
    real_path: &str,
    signer: Option<&str>,
) -> PresentFile {
    return PresentFile {
        path: WindowsPath::new(path),
        real_path: WindowsPath::new(real_path),
        // `.map` and `.to_string()` produce an owned signer when one is present.
        signer: signer.map(|company: &str| return company.to_string()),
    };
}

/// Builds one exact outgoing Windows rule for a program file.
fn exact_program(
    path: &str,
    action: Action,
) -> WindowsRule {
    return WindowsRule {
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(path)),
        action,
        protocol: Protocol::Any,
        local_port: None,
        remote_port: None,
        address: None,
        networks: Networks::ALL,
    };
}

/// Sorts Windows rules so expected lists compare in the reconciliation order.
fn sorted(mut rules: Vec<WindowsRule>) -> Vec<WindowsRule> {
    // `.sort()` orders by the derived `Ord` implementation.
    rules.sort();
    return rules;
}

/// A folder block becomes one exact outgoing rule for each present file under it,
/// on every network.
#[test]
fn folder_block_expands_to_present_files_only() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\a.exe", None),
        present(r"C:\Games2\b.exe", None),
        present(r"C:\Games\Sub\c.exe", Some("Contoso")),
    ];
    let desired: DesiredRules = compute_windows_rules(&[folder], &files, 0, 50);
    assert!(desired.conflicts.is_empty());
    assert_eq!(
        desired.rules,
        vec![
            exact_program(r"C:\Games\a.exe", Action::Block),
            exact_program(r"C:\Games\Sub\c.exe", Action::Block),
        ]
    );
}

/// An allow inside a blocked folder removes that file's folder block.
#[test]
fn allow_inside_blocked_folder_removes_that_files_block() {
    let folder: Rule = folder_rule(r"C:\Program Files\Adobe", Action::Block);
    let program: Rule = program_rule(
        r"C:\Program Files\Adobe\Acrobat.exe",
        Action::Allow,
        None,
        None,
    );
    let rules: Vec<Rule> = vec![folder, program];
    let files: Vec<PresentFile> = vec![
        present(r"C:\Program Files\Adobe\Acrobat.exe", None),
        present(r"C:\Program Files\Adobe\Other.exe", None),
    ];
    let existing: Vec<WindowsRule> = vec![
        exact_program(r"C:\Program Files\Adobe\Acrobat.exe", Action::Block),
        exact_program(r"C:\Program Files\Adobe\Other.exe", Action::Block),
    ];
    let changes: RuleChanges = reconcile(&rules, &files, &existing, 0, 50);
    assert!(changes.conflicts.is_empty());
    assert_eq!(
        changes.additions,
        vec![exact_program(
            r"C:\Program Files\Adobe\Acrobat.exe",
            Action::Allow
        )]
    );
    assert_eq!(
        changes.removals,
        vec![exact_program(
            r"C:\Program Files\Adobe\Acrobat.exe",
            Action::Block
        )]
    );
}

/// A program's allow inside a blocked folder survives any number of later checks.
#[test]
fn program_allow_inside_blocked_folder_survives_repeated_checks() {
    let folder: Rule = folder_rule(r"C:\Program Files\Adobe", Action::Block);
    let program: Rule = program_rule(
        r"C:\Program Files\Adobe\Acrobat.exe",
        Action::Allow,
        None,
        None,
    );
    let rules: Vec<Rule> = vec![folder, program];
    let files: Vec<PresentFile> = vec![
        present(r"C:\Program Files\Adobe\Acrobat.exe", None),
        present(r"C:\Program Files\Adobe\Other.exe", None),
    ];
    // Each check starts again from the same stored rules.
    let first: DesiredRules = compute_windows_rules(&rules, &files, 0, 50);
    let second: DesiredRules = compute_windows_rules(&rules, &files, 0, 50);
    let third: DesiredRules = compute_windows_rules(&rules, &files, 0, 50);
    assert!(first.conflicts.is_empty());
    assert_eq!(first, second);
    assert_eq!(second, third);
    assert_eq!(
        first.rules,
        vec![
            exact_program(r"C:\Program Files\Adobe\Acrobat.exe", Action::Allow),
            exact_program(r"C:\Program Files\Adobe\Other.exe", Action::Block),
        ]
    );
    assert!(!first.rules.contains(&exact_program(
        r"C:\Program Files\Adobe\Acrobat.exe",
        Action::Block
    )));
}

/// A limited block beside a wider allow gives both Windows rules,
/// and a limited allow with no wider block gives only that allow.
#[test]
fn limited_block_beside_allow_and_limited_allow_alone() {
    let allow: Rule = program_rule(r"C:\Apps\app.exe", Action::Allow, None, None);
    let block_443: Rule = program_rule(
        r"C:\Apps\app.exe",
        Action::Block,
        None,
        Some(Limit::Port {
            port: PortLimit {
                port: 443,
                protocol: PortProtocol::Tcp,
            },
        }),
    );
    let rules: Vec<Rule> = vec![allow, block_443];
    let files: Vec<PresentFile> = vec![present(r"C:\Apps\app.exe", None)];
    let desired: DesiredRules = compute_windows_rules(&rules, &files, 0, 50);
    assert!(desired.conflicts.is_empty());
    assert_eq!(
        sorted(desired.rules),
        sorted(vec![
            exact_program(r"C:\Apps\app.exe", Action::Allow),
            WindowsRule {
                direction: Direction::Outgoing,
                program: Some(WindowsPath::new(r"C:\Apps\app.exe")),
                action: Action::Block,
                protocol: Protocol::Tcp,
                local_port: None,
                remote_port: Some(443),
                address: None,
                networks: Networks::ALL,
            },
        ])
    );

    let limited_allow: Rule = program_rule(
        r"C:\Apps\app.exe",
        Action::Allow,
        None,
        Some(Limit::Port {
            port: PortLimit {
                port: 8443,
                protocol: PortProtocol::Udp,
            },
        }),
    );
    let alone: DesiredRules = compute_windows_rules(&[limited_allow], &files, 0, 50);
    assert!(alone.conflicts.is_empty());
    assert_eq!(
        alone.rules,
        vec![WindowsRule {
            direction: Direction::Outgoing,
            program: Some(WindowsPath::new(r"C:\Apps\app.exe")),
            action: Action::Allow,
            protocol: Protocol::Udp,
            local_port: None,
            remote_port: Some(8443),
            address: None,
            networks: Networks::ALL,
        }]
    );
}

/// A limited allow under an unlimited block of the same program is reported as a conflict,
/// and the block is kept.
#[test]
fn limited_allow_under_program_block_reports_conflict_and_keeps_block() {
    let block: Rule = program_rule(r"C:\Apps\app.exe", Action::Block, None, None);
    let allow: Rule = program_rule(
        r"C:\Apps\app.exe",
        Action::Allow,
        None,
        Some(Limit::Port {
            port: PortLimit {
                port: 443,
                protocol: PortProtocol::Tcp,
            },
        }),
    );
    let rules: Vec<Rule> = vec![block.clone(), allow.clone()];
    let files: Vec<PresentFile> = vec![present(r"C:\Apps\app.exe", None)];
    let desired: DesiredRules = compute_windows_rules(&rules, &files, 0, 50);
    assert_eq!(
        desired.rules,
        vec![exact_program(r"C:\Apps\app.exe", Action::Block)]
    );
    assert_eq!(
        desired.conflicts,
        vec![RuleConflict {
            file: WindowsPath::new(r"C:\Apps\app.exe"),
            block: block.clone(),
            allow: allow.clone(),
        }]
    );
    let changes: RuleChanges = reconcile(&rules, &files, &[], 0, 50);
    assert_eq!(
        changes.additions,
        vec![exact_program(r"C:\Apps\app.exe", Action::Block)]
    );
    assert!(changes.removals.is_empty());
    assert_eq!(changes.conflicts, desired.conflicts);
    let existing: Vec<WindowsRule> = vec![exact_program(r"C:\Apps\app.exe", Action::Block)];
    let steady: RuleChanges = reconcile(&rules, &files, &existing, 0, 50);
    assert!(steady.additions.is_empty());
    assert!(steady.removals.is_empty());
    assert_eq!(steady.conflicts.len(), 1);
}

/// A limited allow under a blocked folder is reported as a conflict,
/// and the folder's exact block rule is kept.
#[test]
fn limited_allow_under_folder_block_reports_conflict_and_keeps_block() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let allow: Rule = program_rule(
        r"C:\Games\a.exe",
        Action::Allow,
        None,
        Some(Limit::Address {
            address: "192.168.1.10".to_string(),
        }),
    );
    let rules: Vec<Rule> = vec![folder.clone(), allow.clone()];
    let files: Vec<PresentFile> = vec![present(r"C:\Games\a.exe", None)];
    let desired: DesiredRules = compute_windows_rules(&rules, &files, 0, 50);
    assert_eq!(
        desired.rules,
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
    assert_eq!(
        desired.conflicts,
        vec![RuleConflict {
            file: WindowsPath::new(r"C:\Games\a.exe"),
            block: folder,
            allow,
        }]
    );
    let changes: RuleChanges = reconcile(&rules, &files, &[], 0, 50);
    assert_eq!(
        changes.additions,
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
    assert!(changes.removals.is_empty());
    assert_eq!(changes.conflicts.len(), 1);
}

/// A program block inside an allowed folder applies beside the folder's allow.
#[test]
fn program_block_inside_allowed_folder_gives_both_rules() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Allow);
    let program: Rule = program_rule(r"C:\Games\cheat.exe", Action::Block, None, None);
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\cheat.exe", None),
        present(r"C:\Games\play.exe", None),
    ];
    let desired: DesiredRules = compute_windows_rules(&[folder, program], &files, 0, 50);
    assert!(desired.conflicts.is_empty());
    assert_eq!(
        desired.rules,
        vec![
            exact_program(r"C:\Games\cheat.exe", Action::Block),
            exact_program(r"C:\Games\play.exe", Action::Allow),
        ]
    );
}

/// An inner folder's rule takes over the files under it,
/// while the outer folder rule keeps the rest.
#[test]
fn inner_folder_overrides_outer_folder() {
    let outer: Rule = folder_rule(r"C:\Games", Action::Allow);
    let inner: Rule = folder_rule(r"C:\Games\Untrusted", Action::Block);
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\Untrusted\bad.exe", None),
        present(r"C:\Games\good.exe", None),
    ];
    let desired: DesiredRules = compute_windows_rules(&[outer, inner], &files, 0, 50);
    assert!(desired.conflicts.is_empty());
    assert_eq!(
        desired.rules,
        vec![
            exact_program(r"C:\Games\good.exe", Action::Allow),
            exact_program(r"C:\Games\Untrusted\bad.exe", Action::Block),
        ]
    );
}

/// A signed program rule follows Junie to its new version folder and reconciles as one addition and one removal.
#[test]
fn signed_update_reconciles_old_rule_to_new_path() {
    let old_path: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4231.2\junie\junie.exe";
    let new_path: &str =
        r"C:\Users\user\AppData\Local\Programs\Junie\versions\4327.10\junie\junie.exe";
    let program: Rule = program_rule(old_path, Action::Allow, Some("JetBrains"), None);
    let files: Vec<PresentFile> = vec![present(new_path, Some("JetBrains"))];
    let existing: Vec<WindowsRule> = vec![exact_program(old_path, Action::Allow)];
    let changes: RuleChanges = reconcile(&[program], &files, &existing, 0, 50);
    assert!(changes.conflicts.is_empty());
    assert_eq!(
        changes.additions,
        vec![exact_program(new_path, Action::Allow)]
    );
    assert_eq!(
        changes.removals,
        vec![exact_program(old_path, Action::Allow)]
    );
}

/// No signature or a different company stops following,
/// so the old rule is removed and no rule is added for the new path.
#[test]
fn unsigned_or_differently_signed_update_is_not_followed() {
    let old_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let new_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.79\LenovoVantageService.exe";
    let program: Rule = program_rule(old_path, Action::Allow, Some("Lenovo"), None);
    let files: Vec<PresentFile> = vec![present(new_path, Some("Fabrikam"))];
    let existing: Vec<WindowsRule> = vec![exact_program(old_path, Action::Allow)];
    let changes: RuleChanges = reconcile(&[program], &files, &existing, 0, 50);
    assert!(changes.additions.is_empty());
    assert_eq!(
        changes.removals,
        vec![exact_program(old_path, Action::Allow)]
    );

    let unsigned_files: Vec<PresentFile> = vec![present(new_path, None)];
    let unsigned_changes: RuleChanges = reconcile(&[], &unsigned_files, &[], 0, 50);
    assert!(unsigned_changes.additions.is_empty());
}

/// Port rules become incoming rules on this PC's local port from the home network,
/// and program limits become outgoing remote port or address limits on every network.
#[test]
fn ports_directions_protocols_and_networks() {
    let visitor: Rule = Rule::new(
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    let narrowed_visitor: Rule = Rule::new(
        Action::Block,
        Target::Port {
            port: 25566,
            protocol: PortProtocol::Udp,
        },
        Expiry::Forever,
    );
    let program: Rule = program_rule(
        r"C:\Apps\server.exe",
        Action::Allow,
        None,
        Some(Limit::Port {
            port: PortLimit {
                port: 443,
                protocol: PortProtocol::Tcp,
            },
        }),
    );
    let addressed: Rule = program_rule(
        r"C:\Apps\other.exe",
        Action::Block,
        None,
        Some(Limit::Address {
            address: "10.0.0.0/8".to_string(),
        }),
    );
    let files: Vec<PresentFile> = vec![
        present(r"C:\Apps\server.exe", None),
        present(r"C:\Apps\other.exe", None),
    ];
    let desired: DesiredRules = compute_windows_rules(
        &[visitor, narrowed_visitor, program, addressed],
        &files,
        0,
        50,
    );
    assert!(desired.conflicts.is_empty());
    assert_eq!(
        sorted(desired.rules),
        sorted(vec![
            WindowsRule {
                direction: Direction::Outgoing,
                program: Some(WindowsPath::new(r"C:\Apps\server.exe")),
                action: Action::Allow,
                protocol: Protocol::Tcp,
                local_port: None,
                remote_port: Some(443),
                address: None,
                networks: Networks::ALL,
            },
            WindowsRule {
                direction: Direction::Outgoing,
                program: Some(WindowsPath::new(r"C:\Apps\other.exe")),
                action: Action::Block,
                protocol: Protocol::Any,
                local_port: None,
                remote_port: None,
                address: Some("10.0.0.0/8".to_string()),
                networks: Networks::ALL,
            },
            WindowsRule {
                direction: Direction::Incoming,
                program: None,
                action: Action::Allow,
                protocol: Protocol::Tcp,
                local_port: Some(25565),
                remote_port: None,
                address: Some("LocalSubnet".to_string()),
                networks: Networks::HOME,
            },
            WindowsRule {
                direction: Direction::Incoming,
                program: None,
                action: Action::Block,
                protocol: Protocol::Udp,
                local_port: Some(25566),
                remote_port: None,
                address: Some("LocalSubnet".to_string()),
                networks: Networks::HOME,
            },
        ])
    );
    assert_eq!(
        Networks::HOME,
        Networks {
            domain: false,
            private: true,
            public: false,
        }
    );
}

/// Expired rules and restart rules from another boot contribute nothing,
/// while forever rules stay.
#[test]
fn ended_rules_do_not_contribute() {
    let files: Vec<PresentFile> = vec![present(r"C:\Games\a.exe", None)];
    let timed: Rule = Rule::new(
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::At {
            unix_seconds: 50,
        },
    );
    assert!(
        compute_windows_rules(&[timed], &files, 50, 50)
            .rules
            .is_empty()
    );
    let restart: Rule = Rule::new(
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::UntilRestart {
            boot_id: 4,
        },
    );
    let restart_rules: Vec<Rule> = vec![restart];
    assert!(
        compute_windows_rules(&restart_rules, &files, 0, 5)
            .rules
            .is_empty()
    );
    let same_boot: DesiredRules = compute_windows_rules(&restart_rules, &files, 0, 4);
    assert_eq!(same_boot.rules.len(), 1);
    let forever: Rule = folder_rule(r"C:\Games", Action::Block);
    assert_eq!(
        compute_windows_rules(&[forever], &files, 0, 9_000).rules,
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
}

/// Duplicate present files collapse to one desired rule,
/// and two existing copies become one removal with no addition.
#[test]
fn duplicates_collapse_and_extra_existing_copies_are_removed() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\a.exe", None),
        present(r"c:\games\A.EXE", None),
    ];
    let desired: DesiredRules = compute_windows_rules(&[folder], &files, 0, 50);
    assert_eq!(
        desired.rules,
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
    let existing: Vec<WindowsRule> = vec![
        exact_program(r"C:\Games\a.exe", Action::Block),
        exact_program(r"C:\Games\a.exe", Action::Block),
    ];
    let changes: RuleChanges = plan_changes(&desired.rules, &existing);
    assert!(changes.additions.is_empty());
    assert_eq!(
        changes.removals,
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
    assert!(changes.conflicts.is_empty());
}

/// The smallest change list adds only missing rules and removes only stale ones.
#[test]
fn smallest_change_list_adds_and_removes_only_differences() {
    let desired: Vec<WindowsRule> = vec![
        exact_program(r"C:\Games\a.exe", Action::Allow),
        exact_program(r"C:\Games\b.exe", Action::Block),
    ];
    let existing: Vec<WindowsRule> = vec![
        exact_program(r"C:\Games\b.exe", Action::Block),
        exact_program(r"C:\Games\stale.exe", Action::Block),
    ];
    let changes: RuleChanges = plan_changes(&desired, &existing);
    assert_eq!(
        changes.additions,
        vec![exact_program(r"C:\Games\a.exe", Action::Allow)]
    );
    assert_eq!(
        changes.removals,
        vec![exact_program(r"C:\Games\stale.exe", Action::Block)]
    );
}

/// Builds one scenario of each target kind with the files present for it.
fn weighted_target_scenarios() -> Vec<(Target, Vec<PresentFile>)> {
    return vec![
        (
            Target::Program {
                path: WindowsPath::new(r"C:\Games\a.exe"),
                signer: None,
                limit: None,
            },
            vec![present(r"C:\Games\a.exe", None)],
        ),
        (
            Target::Folder {
                path: WindowsPath::new(r"C:\Games"),
            },
            vec![present(r"C:\Games\a.exe", None)],
        ),
        (
            Target::Port {
                port: 25565,
                protocol: PortProtocol::Tcp,
            },
            Vec::new(),
        ),
    ];
}

/// An active answer with an end hides the lasting answer for every target kind and both directions,
/// giving one Windows rule and no conflict before,
/// during and after the end.
#[test]
fn ending_answer_hides_lasting_one_for_every_kind_and_direction() {
    let directions: Vec<(Action, Action)> = vec![
        (Action::Block, Action::Allow),
        (Action::Allow, Action::Block),
    ];
    for (target, files) in weighted_target_scenarios() {
        for &(lasting_action, ending_action) in &directions {
            let lasting: Rule = Rule::new(lasting_action, target.clone(), Expiry::Forever);
            let mut rules: Vec<Rule> = vec![lasting];
            let before: DesiredRules = compute_windows_rules(&rules, &files, 50, 4);
            assert!(before.conflicts.is_empty());
            assert_eq!(before.rules.len(), 1);
            assert_eq!(before.rules[0].action, lasting_action);
            let ending: Rule = Rule::new(
                ending_action,
                target.clone(),
                Expiry::At {
                    unix_seconds: 100,
                },
            );
            crate::answer_replacement::put_answer(&mut rules, ending);
            let during: DesiredRules = compute_windows_rules(&rules, &files, 50, 4);
            assert!(during.conflicts.is_empty());
            assert_eq!(during.rules.len(), 1);
            assert_eq!(during.rules[0].action, ending_action);
            let after: DesiredRules = compute_windows_rules(&rules, &files, 100, 4);
            assert!(after.conflicts.is_empty());
            assert_eq!(after.rules.len(), 1);
            assert_eq!(after.rules[0].action, lasting_action);
        }
    }
}

/// An answer until restart hides the lasting answer for every target kind until the boot changes,
/// giving one Windows rule and no conflict.
#[test]
fn until_restart_answer_hides_lasting_one_until_boot_changes() {
    let directions: Vec<(Action, Action)> = vec![
        (Action::Block, Action::Allow),
        (Action::Allow, Action::Block),
    ];
    for (target, files) in weighted_target_scenarios() {
        for &(lasting_action, ending_action) in &directions {
            let lasting: Rule = Rule::new(lasting_action, target.clone(), Expiry::Forever);
            let mut rules: Vec<Rule> = vec![lasting];
            let before: DesiredRules = compute_windows_rules(&rules, &files, 50, 4);
            assert!(before.conflicts.is_empty());
            assert_eq!(before.rules.len(), 1);
            assert_eq!(before.rules[0].action, lasting_action);
            let ending: Rule = Rule::new(
                ending_action,
                target.clone(),
                Expiry::UntilRestart {
                    boot_id: 4,
                },
            );
            crate::answer_replacement::put_answer(&mut rules, ending);
            let during: DesiredRules = compute_windows_rules(&rules, &files, 50, 4);
            assert!(during.conflicts.is_empty());
            assert_eq!(during.rules.len(), 1);
            assert_eq!(during.rules[0].action, ending_action);
            let after: DesiredRules = compute_windows_rules(&rules, &files, 50, 5);
            assert!(after.conflicts.is_empty());
            assert_eq!(after.rules.len(), 1);
            assert_eq!(after.rules[0].action, lasting_action);
        }
    }
}

/// Paths with spaces,
/// `Program Files (x86)` and non-ASCII letters expand like any other.
#[test]
fn paths_with_spaces_and_non_ascii_expand() {
    let folder: Rule = folder_rule(r"C:\Program Files (x86)\Übung", Action::Allow);
    let files: Vec<PresentFile> = vec![present(r"c:\program files (x86)\übung\Café.exe", None)];
    assert_eq!(
        compute_windows_rules(&[folder], &files, 0, 50).rules,
        vec![exact_program(
            r"c:\program files (x86)\übung\Café.exe",
            Action::Allow
        )]
    );
}

/// A rule for a file found through a link names the real path,
/// while the folder is judged by the found path.
#[test]
fn windows_rule_for_file_uses_real_path_under_found_folder() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let files: Vec<PresentFile> = vec![present_real(
        r"C:\Games\link\a.exe",
        r"C:\Shared\a.exe",
        None,
    )];
    let desired: DesiredRules = compute_windows_rules(&[folder], &files, 0, 50);
    assert!(desired.conflicts.is_empty());
    assert_eq!(
        desired.rules,
        vec![exact_program(r"C:\Shared\a.exe", Action::Block)]
    );
}

/// The same real file found twice gives one Windows rule.
#[test]
fn same_real_file_found_twice_gives_one_rule() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\a.exe", None),
        present_real(r"C:\Games\link\a.exe", r"C:\Games\a.exe", None),
    ];
    let desired: DesiredRules = compute_windows_rules(&[folder], &files, 0, 50);
    assert!(desired.conflicts.is_empty());
    assert_eq!(
        desired.rules,
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
}

/// Two folders reaching one real file through different links make a block win and report a conflict.
#[test]
fn two_folders_reaching_one_real_file_report_block_conflict() {
    let block_folder: Rule = folder_rule(r"C:\Games", Action::Block);
    let allow_folder: Rule = folder_rule(r"C:\Tools", Action::Allow);
    let rules: Vec<Rule> = vec![block_folder.clone(), allow_folder.clone()];
    let files: Vec<PresentFile> = vec![
        present_real(r"C:\Games\link\a.exe", r"C:\Shared\a.exe", None),
        present_real(r"C:\Tools\link\a.exe", r"C:\Shared\a.exe", None),
    ];
    let desired: DesiredRules = compute_windows_rules(&rules, &files, 0, 50);
    assert_eq!(
        desired.rules,
        vec![exact_program(r"C:\Shared\a.exe", Action::Block)]
    );
    assert_eq!(
        desired.conflicts,
        vec![RuleConflict {
            file: WindowsPath::new(r"C:\Shared\a.exe"),
            block: block_folder,
            allow: allow_folder,
        }]
    );
}
