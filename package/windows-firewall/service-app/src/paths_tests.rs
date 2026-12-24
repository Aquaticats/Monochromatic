//! Controls for watch roots,
//! version roots and folder notices.

/// What:
///     `super::*` brings the path helpers of `paths.rs` into this test file,
///     private names included:
///     `parent_folder`,
///     `is_plain_version`,
///     `is_version_folder`,
///     `version_roots`,
///     `all_watch_roots`,
///     `watch_roots_for_rule`,
///     `watched_folders`,
///     `lies_at_or_below`,
///     `path_segments` and `join_segments`.
/// Why:
///     The controls pass Windows path strings to those helpers and check the roots
///     and parent folders they return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as paths from './paths.ts';
/// ```
use super::*;
/// What:
///     `wfwc_rule_core::{ Action, Expiry }` build rules for the watch-root controls.
/// Why:
///     The tests construct folder and program rules directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
};

/// The parent of a program file is its containing folder.
#[test]
fn parent_folder_drops_the_file_name() {
    let path: WindowsPath = WindowsPath::new(r"C:\Apps\ace.exe");
    let parent: WindowsPath = parent_folder(&path).expect("a parent exists");
    assert_eq!(parent.as_str(), r"C:\Apps");
    assert!(parent_folder(&WindowsPath::new(r"C:\")).is_none());
}

/// A plain version folder gives the folder that holds its versions as a root.
#[test]
fn plain_version_folder_root_is_its_parent() {
    let path: WindowsPath =
        WindowsPath::new(r"C:\Users\user\junie\versions\4231.2\junie\junie.exe");
    let roots: Vec<WindowsPath> = version_roots(&path);
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].as_str(), r"C:\Users\user\junie\versions");
}

/// An `app-` version folder gives the folder holding it as a root too.
#[test]
fn app_version_folder_root_is_its_parent() {
    let path: WindowsPath = WindowsPath::new(r"C:\Program Files\App\app-5.10\app.exe");
    let roots: Vec<WindowsPath> = version_roots(&path);
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].as_str(), r"C:\Program Files\App");
}

/// A folder directly under WindowsApps counts as a version folder.
#[test]
fn windows_apps_package_folder_root_is_windows_apps() {
    let path: WindowsPath =
        WindowsPath::new(r"C:\Program Files\WindowsApps\Contoso.App_1.2.3.4_x64__abc\app.exe");
    let roots: Vec<WindowsPath> = version_roots(&path);
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].as_str(), r"C:\Program Files\WindowsApps");
}

/// A program rule watches its containing folder and the place its versions appear.
#[test]
fn program_rule_watches_folder_and_version_root() {
    let rule: Rule = Rule::new(
        "A1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\App\versions\1.0\program.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let roots: Vec<WindowsPath> = watch_roots_for_rule(&rule);
    assert!(roots.contains(&WindowsPath::new(r"C:\App\versions\1.0")));
    assert!(roots.contains(&WindowsPath::new(r"C:\App\versions")));
}

/// A folder rule watches the folder itself and a port rule watches nothing.
#[test]
fn folder_and_port_rules_watch_only_folders() {
    let folder: Rule = Rule::new(
        "F1",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Program Files\Adobe"),
        },
        Expiry::Forever,
    );
    assert_eq!(
        watch_roots_for_rule(&folder),
        vec![WindowsPath::new(r"C:\Program Files\Adobe")]
    );
    let port: Rule = Rule::new(
        "P1",
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: wfwc_rule_core::PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
    assert!(watch_roots_for_rule(&port).is_empty());
}

/// A rule for System watches no folder,
/// because Windows itself has no file path.
#[test]
fn system_rule_watches_no_folder() {
    let rule: Rule = Rule::new(
        "S1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new("System"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    assert!(watch_roots_for_rule(&rule).is_empty());
}

/// Only where new versions or any program can appear the folders below are watched too.
#[test]
fn a_single_program_is_watched_without_the_folders_below() {
    let answer = |target: Target| {
        return Rule::new("one", Action::Allow, target, Expiry::Forever);
    };
    let program = |path: &str| {
        return answer(Target::Program {
            path: WindowsPath::new(path),
            signer: Some("Contoso".to_string()),
            limit: None,
        });
    };
    let rules: Vec<Rule> = vec![
        program(r"C:\Windows\explorer.exe"),
        program(r"C:\App\1.0\bin\app.exe"),
        answer(Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        }),
    ];
    let watched: Vec<(String, bool)> = watched_folders(rules.as_slice())
        .into_iter()
        .map(|folder| return (folder.path.as_str().to_string(), folder.with_subfolders))
        .collect();
    assert_eq!(
        watched,
        [
            (r"C:\App".to_string(), true),
            (r"C:\App\1.0\bin".to_string(), false),
            (r"C:\Games".to_string(), true),
            (r"C:\Windows".to_string(), false),
        ]
    );
}

/// A bare drive is opened with its backslash,
/// and any other folder as it is written.
#[test]
fn a_bare_drive_gets_its_backslash() {
    assert_eq!(openable_folder(&WindowsPath::new("C:")), r"C:\");
    assert_eq!(openable_folder(&WindowsPath::new(r"C:\Games")), r"C:\Games");
}

/// A path belongs to a place that is itself or a folder around it,
/// in any letter case,
/// and not to one whose name only starts the same.
#[test]
fn a_path_lies_at_or_below_its_folders() {
    let places: HashSet<WindowsPath> = HashSet::from([
        WindowsPath::new(r"C:\Games\Inner"),
        WindowsPath::new(r"C:\Tools\one.exe"),
    ]);
    for (path, expected) in [
        (r"c:\games\inner\deep\new.exe", true),
        (r"C:\Games\Inner", true),
        (r"C:\Tools\one.exe", true),
        (r"C:\Games\Inner2\new.exe", false),
        (r"C:\Games", false),
    ] {
        assert_eq!(
            lies_at_or_below(&WindowsPath::new(path), &places),
            expected,
            "{path}"
        );
    }
}
