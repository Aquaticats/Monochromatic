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
///     `root_covering_path`,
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

/// A notice under a nested root picks the deepest covering root.
#[test]
fn deepest_covering_root_is_picked() {
    let roots: Vec<WindowsPath> = vec![
        WindowsPath::new(r"C:\Games"),
        WindowsPath::new(r"C:\Games\Inner"),
        WindowsPath::new(r"C:\Elsewhere"),
    ];
    let chosen: WindowsPath =
        root_covering_path(&roots, &WindowsPath::new(r"C:\Games\Inner\new.exe"))
            .expect("a root covers it");
    assert_eq!(chosen.as_str(), r"C:\Games\Inner");
    assert!(root_covering_path(&roots, &WindowsPath::new(r"C:\Games2\new.exe")).is_none());
}
