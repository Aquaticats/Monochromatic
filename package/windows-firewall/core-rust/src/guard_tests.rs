//! Tests for `guard.rs`.

use super::*;
use crate::backend::NewRule;
use crate::model::{
    Action,
    Direction,
    Profiles,
};

fn verdict(p: &str) -> RootVerdict {
    return judge_root(Path::new(p));
}

fn plan_with_adds(n: usize) -> Plan {
    let mut plan = Plan::new();
    for i in 0..n {
        plan.add(
            NewRule {
                name: format!("r{i}"),
                description: String::new(),
                grouping: crate::GROUP.to_string(),
                program: Some(format!(r"C:\app\{i}.exe")),
                service: None,
                direction: Direction::Out,
                action: Action::Block,
                profiles: Profiles::ALL,
                enabled: true,
                detail: Default::default(),
            },
            "",
        );
    }
    return plan;
}

#[test]
fn drive_roots_are_forbidden() {
    for p in [r"C:\", r"D:\", r"c:\", r"C:/"] {
        assert!(
            matches!(verdict(p), RootVerdict::Forbidden(_)),
            "{p} should be forbidden"
        );
    }
}

#[test]
fn the_long_path_prefix_cannot_smuggle_a_forbidden_root_past_the_check() {
    // The important one. `\\?\C:\Windows` and `C:\Windows` are the same
    // directory, and a check that compared them as strings would let the first
    // through. Paths that came from fs::canonicalize carry this prefix.
    assert!(matches!(
        verdict(r"\\?\C:\Windows"),
        RootVerdict::Forbidden(_)
    ));
    assert!(matches!(verdict(r"\\?\C:\"), RootVerdict::Forbidden(_)));
}

#[test]
fn a_trailing_separator_does_not_change_the_verdict() {
    assert!(matches!(verdict(r"C:\Windows\"), RootVerdict::Forbidden(_)));
    assert!(matches!(verdict(r"C:\Windows"), RootVerdict::Forbidden(_)));
}

#[test]
fn path_case_does_not_change_the_verdict_anywhere_in_the_path() {
    // Windows paths are case-insensitive. An early version of judge_root only
    // uppercased the drive letter, so `c:\windows` compared unequal to
    // `C:\Windows` and sailed past the forbidden list.
    for p in [
        r"c:\windows",
        r"C:\WINDOWS",
        r"c:\WiNdOwS",
        r"c:\program files",
    ] {
        assert!(
            !matches!(verdict(p), RootVerdict::Ok),
            "{p} should not be silently accepted"
        );
    }
    assert!(matches!(verdict(r"c:\windows"), RootVerdict::Forbidden(_)));
}

#[test]
fn a_sibling_whose_name_merely_starts_with_a_forbidden_one_is_unaffected() {
    // `Path::starts_with` compares components, so `C:\Windows Defender` is NOT
    // inside `C:\Windows`. Folding these to strings and using str::starts_with
    // would wrongly flag it.
    assert_eq!(verdict(r"C:\Windows Defender"), RootVerdict::Ok);
    assert_eq!(verdict(r"C:\WindowsApps"), RootVerdict::Ok);
    assert_eq!(verdict(r"C:\UsersData"), RootVerdict::Ok);
}

#[test]
fn unc_share_roots_are_forbidden() {
    assert!(matches!(
        verdict(r"\\server\share"),
        RootVerdict::Forbidden(_)
    ));
}

#[test]
fn a_directory_inside_a_unc_share_is_allowed() {
    // Watching an entire share is refused; watching a folder on it is normal.
    assert_eq!(verdict(r"\\server\share\apps"), RootVerdict::Ok);
}

#[test]
fn program_files_is_allowed_but_warns() {
    // This is the case the user's own example depends on. It must NOT be
    // forbidden — allowlisting Program Files is a first-class use case — but it
    // is large enough that the count should be seen first.
    for p in [r"C:\Program Files", r"C:\Program Files (x86)"] {
        match verdict(p) {
            RootVerdict::Warn(msg) => assert!(msg.contains("thousand"), "got {msg}"),
            other => panic!("{p} should warn, got {other:?}"),
        }
    }
}

#[test]
fn a_subdirectory_of_program_files_is_entirely_unremarkable() {
    // The nested-watch case: `C:\Program Files\Adobe` must pass without a warning,
    // because blocklisting it inside an allowlisted parent is the motivating example.
    assert_eq!(verdict(r"C:\Program Files\Adobe"), RootVerdict::Ok);
    assert_eq!(verdict(r"C:\Games\SomeGame"), RootVerdict::Ok);
}

#[test]
fn system_directories_are_forbidden_but_their_subdirectories_only_warn() {
    assert!(matches!(verdict(r"C:\Windows"), RootVerdict::Forbidden(_)));
    // A user may legitimately want one subdirectory of it; the blast radius is
    // still system code, so it warns rather than passing silently.
    assert!(matches!(
        verdict(r"C:\Windows\System32"),
        RootVerdict::Warn(_)
    ));
}

#[test]
fn the_users_directory_is_forbidden_but_a_folder_inside_it_is_unremarkable() {
    // Watching every profile at once is a mistake; watching one folder inside a
    // profile is the most ordinary thing there is. An earlier version warned on
    // the latter, which meant the most common case always printed a scary note
    // about "operating-system binaries" that was not even true of C:\Users.
    assert!(matches!(verdict(r"C:\Users"), RootVerdict::Forbidden(_)));
    assert_eq!(verdict(r"C:\Users\user\Downloads"), RootVerdict::Ok);
    assert_eq!(
        verdict(r"C:\Users\user\AppData\Local\mise\installs\claude"),
        RootVerdict::Ok
    );
}

#[test]
fn the_per_watch_cap_fires_only_above_the_limit() {
    assert!(check_watch_cap(MAX_RULES_PER_WATCH, "w").is_ok());
    assert!(check_watch_cap(MAX_RULES_PER_WATCH + 1, "w").is_err());
}

#[test]
fn the_per_watch_cap_message_names_the_way_out() {
    let err = check_watch_cap(MAX_RULES_PER_WATCH + 1, "games").unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("games"), "should name the watch: {msg}");
    assert!(msg.contains("--exclude"), "should suggest a remedy: {msg}");
}

#[test]
fn the_total_cap_accounts_for_rules_that_already_exist() {
    // The cap is machine-wide, so a plan that is fine on an empty machine can be
    // refused on a full one.
    let plan = plan_with_adds(10);
    assert!(check_total_cap(0, &plan).is_ok());
    assert!(check_total_cap(MAX_RULES_TOTAL - 10, &plan).is_ok());
    assert!(check_total_cap(MAX_RULES_TOTAL - 9, &plan).is_err());
}

#[test]
fn removals_do_not_count_toward_the_total_cap() {
    // A plan that only deletes rules can never breach a cap on rule count.
    let mut plan = Plan::new();
    for i in 0..100 {
        plan.remove(format!("r{i}"), "");
    }
    assert!(check_total_cap(MAX_RULES_TOTAL, &plan).is_ok());
}

#[test]
fn confirmation_is_required_only_above_the_threshold() {
    assert!(!needs_confirmation(&plan_with_adds(CONFIRM_THRESHOLD)));
    assert!(needs_confirmation(&plan_with_adds(CONFIRM_THRESHOLD + 1)));
}
