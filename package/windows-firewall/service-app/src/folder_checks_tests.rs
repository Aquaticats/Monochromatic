//! When a watched folder is looked at,
//! where,
//! and what the findings change.

/// What:
///     `super::*` brings the checks,
///     the findings and the constants of `folder_checks.rs`.
/// Why:
///     The tests send notices,
///     take turns and hand findings back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as folderChecks from './folder_checks.ts';
/// ```
use super::*;
/// What:
///     `ServiceData` is the stored state of the service.
/// Why:
///     Each test starts from its own decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from './data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Rule, Signature }` are the parts of a decision
///     and what is known about the maker of a file.
/// Why:
///     Decisions and found programs are made of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Signature } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Signature,
};

/// Makes a path.
fn path(text: &str) -> WindowsPath {
    return WindowsPath::new(text);
}

/// A program that is there,
/// with nothing known about its maker.
fn present(text: &str) -> PresentFile {
    return PresentFile {
        path: path(text),
        real_path: path(text),
        signer: Signature::Unchecked,
    };
}

/// A service where somebody allowed these folders,
/// and these single programs.
fn service(
    folders: &[&str],
    programs: &[&str],
) -> ServiceCore {
    let mut data: ServiceData = ServiceData::new();
    for folder in folders {
        data.rules.push(Rule::new(
            folder,
            Action::Allow,
            Target::Folder {
                path: path(folder),
            },
            Expiry::Forever,
        ));
    }
    for program in programs {
        data.rules.push(Rule::new(
            program,
            Action::Allow,
            Target::Program {
                path: path(program),
                signer: Some("Contoso".to_string()),
                limit: None,
            },
            Expiry::Forever,
        ));
    }
    return ServiceCore::new(data);
}

/// One look at some places in a folder,
/// or at all of it when there are none.
fn check(
    root: &str,
    places: &[&str],
) -> FolderCheck {
    return FolderCheck {
        root: path(root),
        places: places.iter().map(|place| return path(place)).collect(),
    };
}

/// What a search of a decided folder found.
fn found(
    files: &[&str],
    took_milliseconds: u64,
) -> FolderFindings {
    return FolderFindings {
        files: files.iter().map(|file| return present(file)).collect(),
        unreadable: Vec::new(),
        searched: true,
        took_milliseconds,
    };
}

/// The paths of the known programs.
fn known(core: &ServiceCore) -> Vec<&str> {
    return core
        .data
        .present
        .iter()
        .map(|file| return file.path.as_str())
        .collect();
}

/// A program matters in any letter case and with any change,
/// a new folder and a folder that became a link matter too,
/// and Windows is asked only when the answer decides something.
#[test]
fn only_programs_new_folders_and_new_links_matter() {
    let must_not_ask = || -> bool { panic!("nothing depends on what this place is") };
    let yes = || return true;
    let no = || return false;
    assert!(notice_matters(
        r"C:\Games\Play.EXE",
        false,
        must_not_ask,
        must_not_ask
    ));
    assert!(!notice_matters(
        r"C:\Games\play.log",
        false,
        must_not_ask,
        must_not_ask
    ));
    assert!(notice_matters(r"C:\Games\New", true, yes, must_not_ask));
    assert!(!notice_matters(
        r"C:\Games\save.dat",
        true,
        no,
        must_not_ask
    ));
    assert!(notice_matters(
        r"C:\Games.old\latest",
        false,
        must_not_ask,
        yes
    ));
    assert!(notice_matters(r"C:\Node\22.1.0", false, must_not_ask, yes));
    assert!(!notice_matters(r"C:\Games\saves", false, must_not_ask, no));
    // Shorter than the ending, and with a letter of several bytes where the ending would start.
    assert!(!notice_matters("é", true, no, must_not_ask));
    assert!(!notice_matters("aéxe", true, no, must_not_ask));
}

/// After a look that changed the rules the next notices are gathered for a moment.
/// The first one after a quiet time is not kept waiting,
/// and neither is one after the clock was set back.
#[test]
fn notices_are_gathered_after_the_rules_changed() {
    let mut core: ServiceCore = service(&[r"C:\Games"], &[]);
    core.record_folder_checked(&path(r"C:\Games"), 1000);
    core.rules_changed_at = Some(1000);
    core.note_folder_notice(&path(r"C:\Games\a.exe"));
    assert_eq!(core.next_folder_to_check(1000), None);
    core.note_folder_notice(&path(r"C:\Games\b.exe"));
    let due_at: i64 = 1000 + REST_AFTER_NEW_RULES_SECONDS;
    assert_eq!(core.next_look_at(1001), Some(due_at));
    assert_eq!(
        core.next_folder_to_check(due_at),
        Some(check(r"C:\Games", &[r"C:\Games\a.exe", r"C:\Games\b.exe"]))
    );
    assert_eq!(core.notices_due_at(due_at + 60), due_at + 60);
    assert_eq!(core.notices_due_at(500), 500);
}

/// Notices about one folder become one look at the named places,
/// before any full check.
#[test]
fn notices_become_one_look_at_their_places() {
    let mut core: ServiceCore = service(&[r"C:\Games", r"C:\Tools"], &[]);
    for place in [
        r"C:\Games\a.exe",
        r"C:\Games\b.exe",
        r"C:\GAMES\A.exe",
        r"D:\c.exe",
    ] {
        core.note_folder_notice(&path(place));
    }
    assert_eq!(
        core.next_folder_to_check(0),
        Some(check(r"C:\Games", &[r"C:\Games\a.exe", r"C:\Games\b.exe"]))
    );
    assert!(core.notice_checks.is_empty());
}

/// Both of two decided folders around a place hear of it,
/// because each has its own rules there.
#[test]
fn a_notice_reaches_every_folder_around_its_place() {
    let mut core: ServiceCore = service(&[r"C:\Games", r"C:\Games\Inner"], &[]);
    core.note_folder_notice(&path(r"C:\Games\Inner\new.exe"));
    let roots: Vec<&str> = core
        .notice_checks
        .iter()
        .map(|waiting| return waiting.root.as_str())
        .collect();
    assert_eq!(roots, [r"C:\Games", r"C:\Games\Inner"]);
}

/// A notice about the folder itself asks for all of it,
/// and later places add nothing to that.
#[test]
fn a_notice_about_the_folder_itself_asks_for_all_of_it() {
    let mut core: ServiceCore = service(&[r"C:\Games"], &[]);
    core.note_folder_notice(&path(r"C:\Games\a.exe"));
    core.note_folder_notice(&path(r"C:\Games"));
    core.note_folder_notice(&path(r"C:\Games\b.exe"));
    assert_eq!(core.next_folder_to_check(0), Some(check(r"C:\Games", &[])));
}

/// A look at one place changes what is known there and nothing else,
/// and the time of the last full check stays.
#[test]
fn a_look_at_a_place_changes_only_that_place() {
    let mut core: ServiceCore = service(&[r"C:\Games"], &[]);
    core.data.present = vec![
        present(r"C:\Games\stays.exe"),
        present(r"C:\Games\Old\gone.exe"),
        present(r"C:\Games\removed.exe"),
    ];
    core.record_folder_checked(&path(r"C:\Games"), 10);
    core.apply_folder_check(
        &check(
            r"C:\Games",
            &[
                r"C:\Games\Old",
                r"C:\Games\removed.exe",
                r"C:\Games\new.exe",
            ],
        ),
        &found(&[r"C:\Games\new.exe"], 5),
        20,
    );
    assert_eq!(known(&core), [r"C:\Games\stays.exe", r"C:\Games\new.exe"]);
    assert_eq!(core.last_folder_check(&path(r"C:\Games")), Some(10));
}

/// What could not be read is not taken for gone.
#[test]
fn an_unreadable_place_keeps_its_programs() {
    let mut core: ServiceCore = service(&[r"C:\Games"], &[]);
    core.data.present = vec![
        present(r"C:\Games\locked.exe"),
        present(r"C:\Games\Closed\one.exe"),
    ];
    let mut findings: FolderFindings = found(&[], 5);
    findings.unreadable = vec![path(r"C:\Games\locked.exe"), path(r"C:\Games\Closed")];
    core.apply_folder_check(
        &check(r"C:\Games", &[r"C:\Games\locked.exe", r"C:\Games\Closed"]),
        &findings,
        20,
    );
    assert_eq!(core.data.present.len(), 2);
}

/// Full checks take turns,
/// each folder waits at least the shortest gap,
/// and the service can sleep until then.
#[test]
fn full_checks_take_turns_and_wait_for_the_gap() {
    let mut core: ServiceCore = service(&[r"C:\One", r"C:\Two"], &[]);
    let first: FolderCheck = core.next_folder_to_check(0).expect("one folder is due");
    assert!(first.is_full());
    core.apply_folder_check(&first, &found(&[], 1), 10);
    let second: FolderCheck = core.next_folder_to_check(11).expect("the other one is due");
    assert_ne!(first.root, second.root);
    core.apply_folder_check(&second, &found(&[], 1), 20);
    let due_at: i64 = 10 + FULL_FOLDER_CHECK_SECONDS;
    assert_eq!(core.next_full_check(20), Some((first.root.clone(), due_at)));
    assert_eq!(core.next_folder_to_check(due_at - 1), None);
    assert_eq!(core.next_folder_to_check(due_at), Some(first));
}

/// When the clock was set back the last check seems to lie ahead,
/// and the folder is checked now instead of waiting for that moment.
#[test]
fn a_clock_set_back_holds_no_check_up() {
    let mut core: ServiceCore = service(&[r"C:\Games"], &[]);
    let everything: FolderCheck = check(r"C:\Games", &[]);
    core.apply_folder_check(&everything, &found(&[], 1), 100_000);
    assert_eq!(core.next_folder_to_check(100_001), None);
    assert_eq!(core.next_folder_to_check(50_000), Some(everything));
}

/// A folder that takes long to search rests long,
/// so that it uses the promised part of the processor and not more,
/// and the others do not wait for it.
#[test]
fn a_large_folder_rests_long_and_holds_nobody_up() {
    let mut core: ServiceCore = service(&[r"C:\Large", r"C:\Small"], &[]);
    let took: u64 = 20_000;
    core.apply_folder_check(&check(r"C:\Large", &[]), &found(&[], took), 0);
    core.apply_folder_check(&check(r"C:\Small", &[]), &found(&[], 1), 0);
    assert_eq!(
        core.next_full_check(0),
        Some((path(r"C:\Small"), FULL_FOLDER_CHECK_SECONDS))
    );
    let rest: i64 =
        i64::try_from(took / 1000 * REST_FOR_EACH_SECOND_OF_SEARCHING).expect("the rest is short");
    core.apply_folder_check(&check(r"C:\Small", &[]), &found(&[], 1), rest);
    assert_eq!(core.next_full_check(rest), Some((path(r"C:\Large"), rest)));
}

/// A stopped program in a decided folder that nobody has seen there yet is looked at,
/// and a known one,
/// one elsewhere and another kind of file are not.
#[test]
fn a_refusal_shows_a_program_that_was_missed() {
    let mut core: ServiceCore = service(&[r"C:\Games"], &[]);
    core.data.present = vec![present(r"C:\Games\known.exe")];
    for program in [
        r"C:\Games\known.exe",
        r"C:\Other\new.exe",
        r"C:\Games\new.scr",
        "System",
    ] {
        core.note_refused_program(&path(program));
    }
    assert!(core.notice_checks.is_empty());
    core.note_refused_program(&path(r"C:\Games\new.exe"));
    assert_eq!(
        core.next_folder_to_check(0),
        Some(check(r"C:\Games", &[r"C:\Games\new.exe"]))
    );
}

/// Somebody decides on the folder while a look for one program in it runs.
/// The findings know only that program,
/// so they must not replace what the new decision found.
#[test]
fn findings_for_another_decision_are_not_used() {
    let mut core: ServiceCore = service(&[r"C:\Games"], &[r"C:\Games\play.exe"]);
    core.data.present = vec![
        present(r"C:\Games\play.exe"),
        present(r"C:\Games\other.exe"),
    ];
    core.record_folder_checked(&path(r"C:\Games"), 10);
    let mut findings: FolderFindings = found(&[r"C:\Games\play.exe"], 1);
    findings.searched = false;
    core.apply_folder_check(&check(r"C:\Games", &[]), &findings, 20);
    assert_eq!(core.data.present.len(), 2);
    assert_eq!(core.last_folder_check(&path(r"C:\Games")), Some(10));
}

/// A folder watched for one program gets the findings for that program,
/// and its check counts as done.
#[test]
fn findings_for_a_single_program_are_used() {
    let mut core: ServiceCore = service(&[], &[r"C:\Windows\tool.exe"]);
    let mut findings: FolderFindings = found(&[r"C:\Windows\tool.exe"], 1);
    findings.searched = false;
    core.apply_folder_check(&check(r"C:\Windows", &[]), &findings, 20);
    assert_eq!(known(&core), [r"C:\Windows\tool.exe"]);
    assert_eq!(core.last_folder_check(&path(r"C:\Windows")), Some(20));
}
