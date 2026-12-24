//! Controls for folder scans and update watch scans.

/// What:
///     `super::*` brings the folder-scan and check-schedule helpers of `folders.rs`
///     into this test file,
///     private names included.
/// Why:
///     The controls build a core,
///     feed it scans and notices and check its present files
///     and next folder check time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as folders from './folders.ts';
/// ```
use super::*;
/// What:
///     `ServiceData` is the stored service state record with present files and check times.
/// Why:
///     The controls start a `ServiceData` and run folder,
///     update and program scans over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from './data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `Action` is allow or block,
///     `Expiry` when an answer ends,
///     `Rule` one stored answer,
///     `Signature` a signer state and `Target` what an answer covers.
/// Why:
///     `present` builds rows with `Signature::Signed` and `Signature::Unchecked`,
///     and `folder_rule` builds folder answers with the other values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Signature, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Signature,
    Target,
};

/// Builds one present file with an optional signer.
fn present(
    path: &str,
    signer: Option<&str>,
) -> PresentFile {
    return PresentFile {
        path: WindowsPath::new(path),
        real_path: WindowsPath::new(path),
        signer: match signer {
            Some(company) => Signature::Signed {
                company: company.to_string(),
            },
            None => Signature::Unchecked,
        },
    };
}

/// Builds one folder answer.
fn folder_rule(folder: &str) -> Rule {
    return Rule::new(
        "f1",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(folder),
        },
        Expiry::Forever,
    );
}

/// Builds one program answer.
fn program_rule(
    path: &str,
    signer: Option<&str>,
) -> Rule {
    return Rule::new(
        "p1",
        Action::Block,
        Target::Program {
            path: WindowsPath::new(path),
            signer: signer.map(|company| return company.to_string()),
            limit: None,
        },
        Expiry::Forever,
    );
}

/// A folder scan replaces files under it,
/// keeps outside files and keeps an old signer.
#[test]
fn folder_scan_replaces_under_folder_and_keeps_outside() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(folder_rule(r"C:\Apps"));
    data.present.push(present(r"C:\Apps\old.exe", None));
    data.present
        .push(present(r"C:\Apps\ace.exe", Some("Contoso")));
    data.present.push(present(r"C:\Other\keep.exe", None));
    let mut core: ServiceCore = ServiceCore::new(data);
    let scanned: Vec<PresentFile> = vec![
        present(r"C:\Apps\ace.exe", None),
        present(r"C:\Apps\new.exe", None),
    ];
    core.apply_folder_scan(&WindowsPath::new(r"C:\Apps"), scanned.as_slice(), 50);
    assert_eq!(core.data.present.len(), 3);
    assert!(
        !core
            .data
            .present
            .iter()
            .any(|f| return f.path == WindowsPath::new(r"C:\Apps\old.exe"))
    );
    assert!(
        core.data
            .present
            .iter()
            .any(|f| return f.path == WindowsPath::new(r"C:\Apps\new.exe"))
    );
    assert!(
        core.data
            .present
            .iter()
            .any(|f| return f.path == WindowsPath::new(r"C:\Other\keep.exe"))
    );
    let ace = core
        .data
        .present
        .iter()
        .find(|f| return f.path == WindowsPath::new(r"C:\Apps\ace.exe"))
        .expect("ace stays");
    assert_eq!(ace.signer.company(), Some("Contoso"));
    assert_eq!(
        core.last_folder_check(&WindowsPath::new(r"C:\Apps")),
        Some(50)
    );
}

/// A program watch scan picks a moved version with the same signer and drops the old one.
#[test]
fn program_watch_scan_follows_same_signer_update() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(program_rule(
        r"C:\App\versions\1.0\app.exe",
        Some("Contoso"),
    ));
    data.present
        .push(present(r"C:\App\versions\1.0\app.exe", Some("Contoso")));
    let mut core: ServiceCore = ServiceCore::new(data);
    let scanned: Vec<PresentFile> = vec![present(r"C:\App\versions\2.0\app.exe", Some("Contoso"))];
    core.apply_program_watch_scan(
        &WindowsPath::new(r"C:\App\versions"),
        scanned.as_slice(),
        60,
    );
    assert_eq!(core.data.present.len(), 1);
    assert_eq!(
        core.data.present[0].path,
        WindowsPath::new(r"C:\App\versions\2.0\app.exe")
    );
}

/// A new version with another signer is not taken as the same program.
#[test]
fn program_watch_scan_ignores_other_signer() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(program_rule(
        r"C:\App\versions\1.0\app.exe",
        Some("Contoso"),
    ));
    data.present
        .push(present(r"C:\App\versions\1.0\app.exe", Some("Contoso")));
    let mut core: ServiceCore = ServiceCore::new(data);
    let scanned: Vec<PresentFile> = vec![present(r"C:\App\versions\2.0\app.exe", Some("Other"))];
    core.apply_program_watch_scan(
        &WindowsPath::new(r"C:\App\versions"),
        scanned.as_slice(),
        60,
    );
    assert_eq!(core.data.present.len(), 0);
}

/// A program of the same name in another folder belongs to somebody else's decision,
/// so looking for this program leaves it alone.
#[test]
fn program_watch_scan_leaves_same_names_elsewhere_alone() {
    let mut data: ServiceData = ServiceData::new();
    data.rules
        .push(program_rule(r"C:\Games\play.exe", Some("Contoso")));
    data.rules.push(folder_rule(r"C:\Games\Mods"));
    data.present
        .push(present(r"C:\Games\play.exe", Some("Contoso")));
    data.present.push(present(r"C:\Games\Mods\play.exe", None));
    let mut core: ServiceCore = ServiceCore::new(data);
    core.apply_program_watch_scan(
        &WindowsPath::new(r"C:\Games"),
        &[present(r"C:\Games\play.exe", Some("Contoso"))],
        60,
    );
    let paths: Vec<&str> = core
        .data
        .present
        .iter()
        .map(|file| return file.path.as_str())
        .collect();
    assert_eq!(paths, [r"C:\Games\Mods\play.exe", r"C:\Games\play.exe"]);
}

/// Another maker's program at the path of a new version is no update,
/// but a decision on the folder around it still covers it.
#[test]
fn program_watch_scan_keeps_what_a_decided_folder_covers() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(program_rule(
        r"C:\App\versions\1.0\app.exe",
        Some("Contoso"),
    ));
    data.rules.push(folder_rule(r"C:\App"));
    data.present
        .push(present(r"C:\App\versions\2.0\app.exe", Some("Other")));
    let mut core: ServiceCore = ServiceCore::new(data);
    core.apply_program_watch_scan(
        &WindowsPath::new(r"C:\App\versions"),
        &[present(r"C:\App\versions\2.0\app.exe", Some("Other"))],
        60,
    );
    assert_eq!(core.data.present.len(), 1);
}

/// A missing folder keeps every present file and rule while recording its check time.
#[test]
fn unavailable_folder_keeps_rules_and_files() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(folder_rule(r"D:\Games"));
    data.present.push(present(r"D:\Games\ace.exe", None));
    let mut core: ServiceCore = ServiceCore::new(data);
    core.note_folder_unavailable(&WindowsPath::new(r"D:\Games"), 80);
    assert_eq!(core.data.rules.len(), 1);
    assert_eq!(core.data.present.len(), 1);
    assert_eq!(
        core.last_folder_check(&WindowsPath::new(r"D:\Games")),
        Some(80)
    );
}

/// Only a file that could match a signed program update asks for a signature read.
#[test]
fn signature_is_needed_only_for_potential_update_files() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(program_rule(
        r"C:\App\versions\1.0\app.exe",
        Some("Contoso"),
    ));
    let core: ServiceCore = ServiceCore::new(data);
    assert!(core.signature_might_be_needed(&WindowsPath::new(r"C:\App\versions\2.0\app.exe")));
    assert!(core.signature_might_be_needed(&WindowsPath::new(r"C:\App\versions\1.0\app.exe")));
    assert!(!core.signature_might_be_needed(&WindowsPath::new(r"C:\App\versions\2.0\other.exe")));
}

/// A file that was looked at and found unsigned does not keep the old company's name.
#[test]
fn unsigned_checked_update_keeps_no_old_signer() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(program_rule(
        r"C:\App\versions\1.0\app.exe",
        Some("Contoso"),
    ));
    data.present
        .push(present(r"C:\App\versions\1.0\app.exe", Some("Contoso")));
    let mut core: ServiceCore = ServiceCore::new(data);
    let scanned: Vec<PresentFile> = vec![PresentFile {
        path: WindowsPath::new(r"C:\App\versions\1.0\app.exe"),
        real_path: WindowsPath::new(r"C:\App\versions\1.0\app.exe"),
        signer: Signature::Unsigned,
    }];
    core.apply_program_watch_scan(
        &WindowsPath::new(r"C:\App\versions"),
        scanned.as_slice(),
        60,
    );
    let row = core
        .data
        .present
        .iter()
        .find(|f| return f.path == WindowsPath::new(r"C:\App\versions\1.0\app.exe"))
        .expect("the file is still present");
    assert_eq!(row.signer, Signature::Unsigned);
}

/// A file not looked at in a folder scan keeps the old signer;
/// a checked unsigned one does not.
#[test]
fn folder_scan_keeps_old_signer_only_when_unchecked() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(folder_rule(r"C:\Apps"));
    data.present
        .push(present(r"C:\Apps\kept.exe", Some("Contoso")));
    data.present
        .push(present(r"C:\Apps\unsigned.exe", Some("Contoso")));
    let mut core: ServiceCore = ServiceCore::new(data);
    let scanned: Vec<PresentFile> = vec![
        PresentFile {
            path: WindowsPath::new(r"C:\Apps\kept.exe"),
            real_path: WindowsPath::new(r"C:\Apps\kept.exe"),
            signer: Signature::Unchecked,
        },
        PresentFile {
            path: WindowsPath::new(r"C:\Apps\unsigned.exe"),
            real_path: WindowsPath::new(r"C:\Apps\unsigned.exe"),
            signer: Signature::Unsigned,
        },
    ];
    core.apply_folder_scan(&WindowsPath::new(r"C:\Apps"), scanned.as_slice(), 50);
    let kept = core
        .data
        .present
        .iter()
        .find(|f| return f.path == WindowsPath::new(r"C:\Apps\kept.exe"))
        .expect("kept exists");
    let unsigned = core
        .data
        .present
        .iter()
        .find(|f| return f.path == WindowsPath::new(r"C:\Apps\unsigned.exe"))
        .expect("unsigned exists");
    assert_eq!(kept.signer.company(), Some("Contoso"));
    assert_eq!(unsigned.signer, Signature::Unsigned);
}

/// Programs below an unreadable subfolder keep their present rows and rules.
#[test]
fn unreadable_subfolder_keeps_known_programs() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(folder_rule(r"C:\Apps"));
    data.present.push(present(r"C:\Apps\locked\keep.exe", None));
    let mut core: ServiceCore = ServiceCore::new(data);
    let scanned: Vec<PresentFile> = vec![present(r"C:\Apps\free.exe", None)];
    let unreadable: Vec<WindowsPath> = vec![WindowsPath::new(r"C:\Apps\locked")];
    core.apply_folder_scan_parts(
        &WindowsPath::new(r"C:\Apps"),
        scanned.as_slice(),
        unreadable.as_slice(),
        50,
    );
    assert!(
        core.data
            .present
            .iter()
            .any(|f| return f.path == WindowsPath::new(r"C:\Apps\locked\keep.exe"))
    );
    assert!(
        core.data
            .present
            .iter()
            .any(|f| return f.path == WindowsPath::new(r"C:\Apps\free.exe"))
    );
}
