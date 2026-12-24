//! Looking at real folders on Windows.

/// What:
///     `super::*` brings the function under test and the types it uses.
/// Why:
///     The tests make small folders and look at them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as folderLooks from './folder_looks.ts';
/// ```
use super::*;
/// What:
///     `crate::data::ServiceData` is the stored state of the service.
/// Why:
///     The decisions in it say what is looked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from '../data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `std::path::PathBuf` is an owned path.
/// Why:
///     Each test has a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string; paths have no type of their own.
/// ```
use std::path::PathBuf;
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Rule }` are the parts of a decision.
/// Why:
///     Each test makes its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
};

/// Makes a fresh folder with these files in it.
fn folder_with(
    label: &str,
    files: &[&str],
) -> PathBuf {
    let folder: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-folder-tests\looks-{label}-{}",
        std::process::id()
    ));
    for file in files {
        let path: PathBuf = folder.join(file);
        std::fs::create_dir_all(path.parent().expect("a file has a folder"))
            .expect("the folder is made");
        std::fs::write(path, "MZ").expect("the file is written");
    }
    return folder;
}

/// The path of something in `folder`.
fn inside(
    folder: &std::path::Path,
    name: &str,
) -> WindowsPath {
    return WindowsPath::new(folder.join(name).to_str().expect("the path is text"));
}

/// A service with one decision about `target`.
fn service(target: Target) -> ServiceCore {
    let mut data: ServiceData = ServiceData::new();
    data.rules
        .push(Rule::new("one", Action::Allow, target, Expiry::Forever));
    return ServiceCore::new(data);
}

/// The names of the found programs in order.
fn names(findings: &FolderFindings) -> Vec<&str> {
    let mut names: Vec<&str> = findings
        .files
        .iter()
        .filter_map(|file| return file.path.file_name())
        .collect();
    names.sort_unstable();
    return names;
}

/// Only the named places are looked at:
/// a program,
/// a folder with what lies in it,
/// and something that is gone.
#[test]
fn a_look_at_places_sees_only_these() {
    let folder: PathBuf = folder_with(
        "places",
        &[
            "named.exe",
            "not-named.exe",
            "New/deep/inner.exe",
            "New/notes.txt",
        ],
    );
    let root: WindowsPath = inside(folder.as_path(), "");
    let mut core: ServiceCore = service(Target::Folder {
        path: root.clone(),
    });
    let findings: FolderFindings = look_at_folder(
        &mut core,
        &FolderCheck {
            root,
            places: ["named.exe", "New", "New\\deep", "gone.exe"]
                .iter()
                .map(|name| return inside(folder.as_path(), name))
                .collect(),
        },
    )
    .expect("the folder can be read");
    std::fs::remove_dir_all(folder.as_path()).expect("the folder is removed");
    assert_eq!(names(&findings), ["inner.exe", "named.exe"]);
    assert_eq!(findings.unreadable, []);
    assert!(findings.searched);
}

/// For a single program only its own places are looked at,
/// and the other version beside it is found.
#[test]
fn a_look_for_one_program_finds_its_new_version_only() {
    let folder: PathBuf = folder_with(
        "program",
        &[
            "1.0/app.exe",
            "1.0/helper.exe",
            "1.1/app.exe",
            "tools/app.exe",
        ],
    );
    let mut core: ServiceCore = service(Target::Program {
        path: inside(folder.as_path(), "1.0\\app.exe"),
        signer: Some("Contoso".to_string()),
        limit: None,
    });
    let findings: FolderFindings = look_at_folder(
        &mut core,
        &FolderCheck {
            root: inside(folder.as_path(), ""),
            places: std::collections::HashSet::new(),
        },
    )
    .expect("the folder can be read");
    std::fs::remove_dir_all(folder.as_path()).expect("the folder is removed");
    let mut paths: Vec<&WindowsPath> = findings
        .files
        .iter()
        .map(|file| return &file.path)
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            &inside(folder.as_path(), "1.0\\app.exe"),
            &inside(folder.as_path(), "1.1\\app.exe"),
        ]
    );
    assert!(!findings.searched);
}

/// A folder that is not there is an error,
/// so nobody takes its programs for gone.
#[test]
fn a_missing_folder_is_an_error() {
    let folder: PathBuf = PathBuf::from(r"C:\wfwc-folder-tests\never-made");
    let root: WindowsPath = inside(folder.as_path(), "");
    let everything: FolderCheck = FolderCheck {
        root: root.clone(),
        places: std::collections::HashSet::new(),
    };
    for target in [
        Target::Folder {
            path: root,
        },
        Target::Program {
            path: inside(folder.as_path(), "app.exe"),
            signer: None,
            limit: None,
        },
    ] {
        assert!(look_at_folder(&mut service(target), &everything).is_err());
    }
}
