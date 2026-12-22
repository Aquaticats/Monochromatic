//! Controls for the exact Windows rules a set of stored rules requires,
//! and for the smallest additions and removals against the rules that exist.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `crate::Expiry` is the rule duration value this test builds.
/// Why:
///     The tests construct stored rules with an expiry directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry } from '../index.ts';
/// ```
use crate::Expiry;

/// Builds one folder rule with optional stored exceptions.
fn folder_rule(
    path: &str,
    action: Action,
    exceptions: Vec<WindowsPath>,
) -> Rule {
    return Rule::new(
        action,
        Target::Folder {
            path: WindowsPath::new(path),
            exceptions,
        },
        Expiry::Forever,
    );
}

/// Builds one program rule for a present file.
fn program_rule(
    path: &str,
    action: Action,
    signer: Option<&str>,
) -> Rule {
    return Rule::new(
        action,
        Target::Program {
            path: WindowsPath::new(path),
            // `.map` copies a present signer into owned text; `.to_string()` allocates that text.
            signer: signer.map(|company: &str| return company.to_string()),
        },
        Expiry::Forever,
    );
}

/// Builds one present file with a signer.
fn present(
    path: &str,
    signer: Option<&str>,
) -> PresentFile {
    return PresentFile {
        path: WindowsPath::new(path),
        // `.map` and `.to_string()` produce an owned signer when one is present.
        signer: signer.map(|company: &str| return company.to_string()),
    };
}

/// Builds one exact Windows rule for a program file.
fn exact_program(
    path: &str,
    action: Action,
) -> WindowsRule {
    return WindowsRule {
        program: Some(WindowsPath::new(path)),
        action,
        port: None,
        address: None,
    };
}

/// A folder block becomes one exact rule for each present file under it,
/// keeping files outside and stored exceptions out.
#[test]
fn folder_block_expands_to_present_files_only() {
    let folder: Rule = folder_rule(
        r"C:\Games",
        Action::Block,
        vec![WindowsPath::new(r"C:\Games\Trusted.exe")],
    );
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\a.exe", None),
        present(r"c:\games\Trusted.exe", None),
        present(r"C:\Games2\b.exe", None),
        present(r"C:\Games\Sub\c.exe", Some("Contoso")),
    ];
    let desired: Vec<WindowsRule> = compute_windows_rules(&[folder], &files, 0, false);
    assert_eq!(
        desired,
        vec![
            exact_program(r"C:\Games\a.exe", Action::Block),
            exact_program(r"C:\Games\Sub\c.exe", Action::Block),
        ]
    );
}

/// Block beats allow in Windows,
/// so an allow inside a blocked folder removes that file's folder block.
#[test]
fn allow_inside_blocked_folder_removes_that_files_block() {
    let folder: Rule = folder_rule(r"C:\Program Files\Adobe", Action::Block, Vec::new());
    let program: Rule = program_rule(r"C:\Program Files\Adobe\Acrobat.exe", Action::Allow, None);
    let rules: Vec<Rule> = vec![folder, program];
    let files: Vec<PresentFile> = vec![
        present(r"C:\Program Files\Adobe\Acrobat.exe", None),
        present(r"C:\Program Files\Adobe\Other.exe", None),
    ];
    let existing: Vec<WindowsRule> = vec![
        exact_program(r"C:\Program Files\Adobe\Acrobat.exe", Action::Block),
        exact_program(r"C:\Program Files\Adobe\Other.exe", Action::Block),
    ];
    let changes: RuleChanges = reconcile(&rules, &files, &existing, 0, false);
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

/// The stored folder exception survives a later check,
/// even when the program rule that came with it is gone.
#[test]
fn stored_folder_exception_is_not_undone_by_later_check() {
    let folder: Rule = folder_rule(
        r"C:\Program Files\Adobe",
        Action::Block,
        vec![WindowsPath::new(r"C:\Program Files\Adobe\Acrobat.exe")],
    );
    let files: Vec<PresentFile> = vec![
        present(r"C:\Program Files\Adobe\Acrobat.exe", None),
        present(r"C:\Program Files\Adobe\Other.exe", None),
    ];
    let existing: Vec<WindowsRule> = vec![exact_program(
        r"C:\Program Files\Adobe\Acrobat.exe",
        Action::Block,
    )];
    let rules: Vec<Rule> = vec![folder];
    let first_check: Vec<WindowsRule> = compute_windows_rules(&rules, &files, 0, false);
    let second_check: Vec<WindowsRule> = compute_windows_rules(&rules, &files, 0, false);
    assert_eq!(first_check, second_check);
    assert!(!first_check.contains(&exact_program(
        r"C:\Program Files\Adobe\Acrobat.exe",
        Action::Block
    )));
    let changes: RuleChanges = reconcile(
        &[folder_rule(
            r"C:\Program Files\Adobe",
            Action::Block,
            vec![WindowsPath::new(r"C:\Program Files\Adobe\Acrobat.exe")],
        )],
        &files,
        &existing,
        0,
        false,
    );
    assert!(changes.removals.contains(&exact_program(
        r"C:\Program Files\Adobe\Acrobat.exe",
        Action::Block
    )));
}

/// A program block inside an allowed folder produces only the block rule,
/// so no allow is left for the same exact file.
#[test]
fn program_block_inside_allowed_folder_emits_only_block() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Allow, Vec::new());
    let program: Rule = program_rule(r"C:\Games\cheat.exe", Action::Block, None);
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\cheat.exe", None),
        present(r"C:\Games\play.exe", None),
    ];
    let desired: Vec<WindowsRule> = compute_windows_rules(&[folder, program], &files, 0, false);
    assert_eq!(
        desired,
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
    let outer: Rule = folder_rule(r"C:\Games", Action::Allow, Vec::new());
    let inner: Rule = folder_rule(r"C:\Games\Untrusted", Action::Block, Vec::new());
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\Untrusted\bad.exe", None),
        present(r"C:\Games\good.exe", None),
    ];
    let desired: Vec<WindowsRule> = compute_windows_rules(&[outer, inner], &files, 0, false);
    assert_eq!(
        desired,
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
    let program: Rule = program_rule(old_path, Action::Allow, Some("JetBrains"));
    let files: Vec<PresentFile> = vec![present(new_path, Some("JetBrains"))];
    let existing: Vec<WindowsRule> = vec![exact_program(old_path, Action::Allow)];
    let changes: RuleChanges = reconcile(&[program], &files, &existing, 0, false);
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
    let program: Rule = program_rule(old_path, Action::Allow, Some("Lenovo"));
    let files: Vec<PresentFile> = vec![present(new_path, Some("Fabrikam"))];
    let existing: Vec<WindowsRule> = vec![exact_program(old_path, Action::Allow)];
    let changes: RuleChanges = reconcile(&[program], &files, &existing, 0, false);
    assert!(changes.additions.is_empty());
    assert_eq!(
        changes.removals,
        vec![exact_program(old_path, Action::Allow)]
    );

    let unsigned_files: Vec<PresentFile> = vec![present(new_path, None)];
    let unsigned_changes: RuleChanges = reconcile(&[], &unsigned_files, &[], 0, false);
    assert!(unsigned_changes.additions.is_empty());
}

/// Port rules become rules with no program and their port or address limit,
/// and a program rule carries its port and address limits onto its exact rule.
#[test]
fn port_and_address_limits_reach_windows_rules() {
    let visitor: Rule = Rule::new(
        Action::Allow,
        Target::Port {
            port: 25565,
        },
        Expiry::Forever,
    );
    let narrowed_visitor: Rule = Rule::new(
        Action::Allow,
        Target::Port {
            port: 25566,
        },
        Expiry::Forever,
    )
    .with_address("LocalSubnet");
    let program: Rule = program_rule(r"C:\Apps\server.exe", Action::Allow, None)
        .with_port(443)
        .with_address("10.0.0.0/8");
    let files: Vec<PresentFile> = vec![present(r"C:\Apps\server.exe", None)];
    let desired: Vec<WindowsRule> =
        compute_windows_rules(&[visitor, narrowed_visitor, program], &files, 0, false);
    assert_eq!(
        desired,
        vec![
            WindowsRule {
                program: None,
                action: Action::Allow,
                port: Some(25565),
                address: None,
            },
            WindowsRule {
                program: None,
                action: Action::Allow,
                port: Some(25566),
                address: Some("LocalSubnet".to_string()),
            },
            WindowsRule {
                program: Some(WindowsPath::new(r"C:\Apps\server.exe")),
                action: Action::Allow,
                port: Some(443),
                address: Some("10.0.0.0/8".to_string()),
            },
        ]
    );
}

/// Expired rules and restart rules after a restart contribute nothing,
/// while forever rules stay.
#[test]
fn ended_rules_do_not_contribute() {
    let files: Vec<PresentFile> = vec![present(r"C:\Games\a.exe", None)];
    let timed: Rule = Rule::new(
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
            exceptions: Vec::new(),
        },
        Expiry::At {
            unix_seconds: 50,
        },
    );
    assert!(compute_windows_rules(&[timed], &files, 50, false).is_empty());
    let restart: Rule = Rule::new(
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
            exceptions: Vec::new(),
        },
        Expiry::UntilRestart,
    );
    assert!(compute_windows_rules(&[restart], &files, 0, true).is_empty());
    let forever: Rule = folder_rule(r"C:\Games", Action::Block, Vec::new());
    assert_eq!(
        compute_windows_rules(&[forever], &files, 0, true),
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
}

/// Duplicate present files collapse to one desired rule,
/// and two existing copies become one removal with no addition.
#[test]
fn duplicates_collapse_and_extra_existing_copies_are_removed() {
    let folder: Rule = folder_rule(r"C:\Games", Action::Block, Vec::new());
    let files: Vec<PresentFile> = vec![
        present(r"C:\Games\a.exe", None),
        present(r"c:\games\A.EXE", None),
    ];
    let desired: Vec<WindowsRule> = compute_windows_rules(&[folder], &files, 0, false);
    assert_eq!(
        desired,
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
    let existing: Vec<WindowsRule> = vec![
        exact_program(r"C:\Games\a.exe", Action::Block),
        exact_program(r"C:\Games\a.exe", Action::Block),
    ];
    let changes: RuleChanges = plan_changes(&desired, &existing);
    assert!(changes.additions.is_empty());
    assert_eq!(
        changes.removals,
        vec![exact_program(r"C:\Games\a.exe", Action::Block)]
    );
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

/// Paths with spaces,
/// `Program Files (x86)` and non-ASCII letters expand like any other.
#[test]
fn paths_with_spaces_and_non_ascii_expand() {
    let folder: Rule = folder_rule(r"C:\Program Files (x86)\Übung", Action::Allow, Vec::new());
    let files: Vec<PresentFile> = vec![present(r"c:\program files (x86)\übung\Café.exe", None)];
    assert_eq!(
        compute_windows_rules(&[folder], &files, 0, false),
        vec![exact_program(
            r"c:\program files (x86)\übung\Café.exe",
            Action::Allow
        )]
    );
}
