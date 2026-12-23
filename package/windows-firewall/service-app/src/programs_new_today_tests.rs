//! Controls for the number of new programs in a folder.

/// What:
///     `crate::core::ServiceCore` and `crate::data::ServiceData` are the state of the service
///     and the part of it that is saved.
/// Why:
///     Each test looks at the same folder twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// import { ServiceData } from './data.ts';
/// ```
use crate::core::ServiceCore;
use crate::data::ServiceData;
/// What:
///     `wfwc_rule_core` has the parts of a decision and of a program found on the disk.
/// Why:
///     The last test reads the number where `wfwc rules` reads it,
///     beside the decision about the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, PresentFile, Rule, Signature, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    PresentFile,
    Rule,
    Signature,
    Target,
    WindowsPath,
};

/// The folder every test looks at.
fn apps() -> WindowsPath {
    return WindowsPath::new(r"C:\Apps");
}

/// Programs with these names in the folder.
fn found(names: &[&str]) -> Vec<PresentFile> {
    let mut files: Vec<PresentFile> = Vec::new();
    for name in names {
        let path: String = format!(r"C:\Apps\{name}");
        files.push(PresentFile {
            path: WindowsPath::new(path.as_str()),
            real_path: WindowsPath::new(path.as_str()),
            signer: Signature::Unchecked,
        });
    }
    return files;
}

/// One look at the folder,
/// in the order the service does it.
fn look(
    core: &mut ServiceCore,
    names: &[&str],
) {
    let files: Vec<PresentFile> = found(names);
    core.note_new_programs(&apps(), files.as_slice());
    core.apply_folder_scan_parts(&apps(), files.as_slice(), &[], 100);
}

/// What the first look finds has been there before,
/// and what a later one adds is new.
#[test]
fn only_programs_after_the_first_look_are_new() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    look(&mut core, &["old.exe", "older.exe"]);
    assert_eq!(core.new_today_in(&apps()), 0);
    look(&mut core, &["old.exe", "older.exe", "new.exe"]);
    assert_eq!(core.new_today_in(&apps()), 1);
    look(&mut core, &["OLD.exe", "older.exe", "new.exe"]);
    assert_eq!(core.new_today_in(&apps()), 1);
}

/// A new program that is gone again is not counted.
#[test]
fn a_new_program_that_is_gone_is_not_counted() {
    let mut core: ServiceCore = ServiceCore::new(ServiceData::new());
    look(&mut core, &["old.exe"]);
    look(&mut core, &["old.exe", "setup-part.exe"]);
    look(&mut core, &["old.exe"]);
    assert_eq!(core.new_today_in(&apps()), 0);
}

/// A program that a link in the folder leads to is found twice and counted once,
/// among all programs and among the new ones.
#[test]
fn a_program_found_again_through_a_link_counts_once() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "answer-1",
        Action::Block,
        Target::Folder {
            path: apps(),
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    look(&mut core, &["old.exe"]);
    let mut files: Vec<PresentFile> = found(&["old.exe", r"1.2\tool.exe", r"current\tool.exe"]);
    files[2].real_path = files[1].real_path.clone();
    core.note_new_programs(&apps(), files.as_slice());
    core.apply_folder_scan_parts(&apps(), files.as_slice(), &[], 200);
    let view = core.answers_view(200, 1);
    assert_eq!(view.answers[0].folder_program_count, Some(2));
    assert_eq!(view.answers[0].folder_new_today, 1);
}

/// Tomorrow nothing of today is new any more,
/// and the answers list carries the number until then.
#[test]
fn the_answers_list_has_the_number_until_the_day_ends() {
    let mut data: ServiceData = ServiceData::new();
    data.rules.push(Rule::new(
        "answer-1",
        Action::Block,
        Target::Folder {
            path: apps(),
        },
        Expiry::Forever,
    ));
    let mut core: ServiceCore = ServiceCore::new(data);
    core.reset_day_if_needed("2026-12-23");
    look(&mut core, &["old.exe"]);
    look(&mut core, &["old.exe", "new.exe"]);
    assert_eq!(core.answers_view(100, 1).answers[0].folder_new_today, 1);
    core.reset_day_if_needed("2026-12-23");
    assert_eq!(core.answers_view(100, 1).answers[0].folder_new_today, 1);
    core.reset_day_if_needed("2026-12-24");
    assert_eq!(core.answers_view(100, 1).answers[0].folder_new_today, 0);
}
