//! Tests for `own.rs` — nesting precedence.
//!
//! These are the load-bearing tests of the project.
//! The invariant they defend:
//! **exactly one watch owns each executable**.
//! If two watches ever both emit
//! rules for one program,
//! Windows' fixed precedence (block beats allow) silently
//! decides the outcome,
//! and allow-inside-block becomes impossible to express.

use super::*;
use crate::model::{
    Action,
    Direction,
    Profiles,
};

fn watch(
    id: &str,
    root: &str,
    action: Action,
) -> Watch {
    return Watch {
        id: id.to_string(),
        root: root.to_string(),
        label: None,
        directions: vec![Direction::Out],
        action,
        profiles: Profiles::ALL,
        enabled: true,
        recursive: true,
        max_depth: None,
        exclude: Vec::new(),
        ext: vec![".exe".to_string()],
    };
}

fn owner_of<'a>(
    watches: &'a [Watch],
    path: &str,
) -> Option<&'a Watch> {
    // Leaked deliberately: this is a test helper and the Resolver borrows the
    // slice, so binding it to a local would not outlive the call.
    let r = Box::leak(Box::new(
        Resolver::new(watches).expect("test step succeeds"),
    ));
    return r.owner(Path::new(path));
}

/// The motivating example:
/// allowlist Program Files,
/// blocklist Adobe inside it.
fn program_files_and_adobe() -> Vec<Watch> {
    return vec![
        watch("outer", r"C:\Program Files", Action::Allow),
        watch("inner", r"C:\Program Files\Adobe", Action::Block),
    ];
}

#[test]
fn the_deepest_watch_wins() {
    let ws = program_files_and_adobe();
    assert_eq!(
        owner_of(&ws, r"C:\Program Files\Adobe\reader.exe")
            .expect("test step succeeds")
            .id,
        "inner"
    );
    assert_eq!(
        owner_of(&ws, r"C:\Program Files\Other\app.exe")
            .expect("test step succeeds")
            .id,
        "outer"
    );
}

#[test]
fn precedence_does_not_depend_on_the_order_watches_were_added() {
    // The resolver sorts deepest-first, so a config listing the inner watch
    // second must behave identically to one listing it first.
    let mut reversed = program_files_and_adobe();
    reversed.reverse();
    assert_eq!(
        owner_of(&reversed, r"C:\Program Files\Adobe\reader.exe")
            .expect("test step succeeds")
            .id,
        "inner"
    );
}

#[test]
fn allow_inside_block_resolves_the_same_way_as_block_inside_allow() {
    // This is the direction the firewall CANNOT resolve on its own: an outer
    // BLOCK always beats an inner ALLOW, so emitting both rules would make the
    // inner allowlist impossible. Resolving ownership here makes both directions
    // behave identically.
    let ws = vec![
        watch("outer", r"C:\Games", Action::Block),
        watch("inner", r"C:\Games\Trusted", Action::Allow),
    ];
    assert_eq!(
        owner_of(&ws, r"C:\Games\Trusted\good.exe")
            .expect("test step succeeds")
            .id,
        "inner"
    );
    assert_eq!(
        owner_of(&ws, r"C:\Games\other.exe")
            .expect("test step succeeds")
            .id,
        "outer"
    );
}

#[test]
fn three_levels_of_nesting_resolve_to_the_innermost() {
    let ws = vec![
        watch("a", r"C:\A", Action::Allow),
        watch("b", r"C:\A\B", Action::Block),
        watch("c", r"C:\A\B\C", Action::Allow),
    ];
    assert_eq!(
        owner_of(&ws, r"C:\A\x.exe").expect("test step succeeds").id,
        "a"
    );
    assert_eq!(
        owner_of(&ws, r"C:\A\B\x.exe")
            .expect("test step succeeds")
            .id,
        "b"
    );
    assert_eq!(
        owner_of(&ws, r"C:\A\B\C\x.exe")
            .expect("test step succeeds")
            .id,
        "c"
    );
    assert_eq!(
        owner_of(&ws, r"C:\A\B\C\D\x.exe")
            .expect("test step succeeds")
            .id,
        "c"
    );
}

#[test]
fn path_casing_never_changes_ownership() {
    let ws = program_files_and_adobe();
    for p in [
        r"c:\program files\adobe\reader.exe",
        r"C:\PROGRAM FILES\ADOBE\READER.EXE",
        r"C:\Program Files\Adobe\Reader.Exe",
    ] {
        assert_eq!(
            owner_of(&ws, p).map(|w| return w.id.as_str()),
            Some("inner"),
            "{p}"
        );
    }
}

#[test]
fn a_sibling_directory_with_a_shared_name_prefix_is_not_captured() {
    // `Path::starts_with` compares components. A string prefix test would
    // wrongly place `C:\Program Files\AdobeExtras\x.exe` inside the Adobe watch.
    let ws = program_files_and_adobe();
    assert_eq!(
        owner_of(&ws, r"C:\Program Files\AdobeExtras\x.exe")
            .expect("test step succeeds")
            .id,
        "outer"
    );
}

#[test]
fn a_path_outside_every_root_is_unowned() {
    let ws = program_files_and_adobe();
    assert!(owner_of(&ws, r"C:\Other\x.exe").is_none());
    // A near-miss on the drive too.
    assert!(owner_of(&ws, r"D:\Program Files\x.exe").is_none());
}

#[test]
fn excluding_from_the_inner_watch_hands_ownership_back_to_the_outer_one() {
    // The behaviour that makes per-watch excludes useful rather than merely
    // subtractive: excluded files fall through to the enclosing watch's policy.
    let mut ws = program_files_and_adobe();
    ws[1].exclude = vec!["Acrobat/**".to_string()];

    assert_eq!(
        owner_of(&ws, r"C:\Program Files\Adobe\Acrobat\a.exe")
            .expect("test step succeeds")
            .id,
        "outer",
        "excluded from inner, so the outer allow watch should claim it"
    );
    assert_eq!(
        owner_of(&ws, r"C:\Program Files\Adobe\reader.exe")
            .expect("test step succeeds")
            .id,
        "inner"
    );
}

#[test]
fn exclude_patterns_accept_either_slash_style() {
    for pattern in ["Acrobat/**", r"Acrobat\**"] {
        let mut ws = program_files_and_adobe();
        ws[1].exclude = vec![pattern.to_string()];
        assert_eq!(
            owner_of(&ws, r"C:\Program Files\Adobe\Acrobat\a.exe")
                .expect("test step succeeds")
                .id,
            "outer",
            "pattern {pattern} should have excluded"
        );
    }
}

#[test]
fn excluding_from_the_only_watch_leaves_the_file_unowned() {
    let mut ws = vec![watch("only", r"C:\Games", Action::Block)];
    ws[0].exclude = vec!["Trusted/**".to_string()];
    assert!(owner_of(&ws, r"C:\Games\Trusted\a.exe").is_none());
}

#[test]
fn a_non_recursive_watch_claims_only_direct_children() {
    let mut ws = vec![watch("w", r"C:\Games", Action::Block)];
    ws[0].recursive = false;
    assert!(owner_of(&ws, r"C:\Games\a.exe").is_some());
    assert!(owner_of(&ws, r"C:\Games\sub\a.exe").is_none());
}

#[test]
fn max_depth_bounds_how_far_a_watch_reaches() {
    let mut ws = vec![watch("w", r"C:\Games", Action::Block)];
    ws[0].max_depth = Some(1);
    assert!(owner_of(&ws, r"C:\Games\a.exe").is_some());
    assert!(owner_of(&ws, r"C:\Games\sub\a.exe").is_some());
    assert!(owner_of(&ws, r"C:\Games\sub\deeper\a.exe").is_none());
}

#[test]
fn extensions_outside_the_watch_set_are_not_claimed() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    assert!(owner_of(&ws, r"C:\Games\a.exe").is_some());
    assert!(owner_of(&ws, r"C:\Games\a.dll").is_none());
    assert!(owner_of(&ws, r"C:\Games\readme.txt").is_none());
}

#[test]
fn extension_matching_is_case_insensitive() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    for p in [r"C:\Games\a.EXE", r"C:\Games\a.Exe"] {
        assert!(owner_of(&ws, p).is_some(), "{p}");
    }
}

#[test]
fn extra_extensions_can_be_opted_into() {
    let mut ws = vec![watch("w", r"C:\Games", Action::Block)];
    ws[0].ext = vec![".exe".into(), ".com".into(), ".scr".into()];
    assert!(owner_of(&ws, r"C:\Games\a.com").is_some());
    assert!(owner_of(&ws, r"C:\Games\a.scr").is_some());
    assert!(owner_of(&ws, r"C:\Games\a.bat").is_none());
}

#[test]
fn the_watch_root_itself_is_never_claimed_as_a_file() {
    let ws = vec![watch("w", r"C:\Games", Action::Block)];
    assert!(owner_of(&ws, r"C:\Games").is_none());
}

#[test]
fn overlaps_are_reported_as_inner_outer_pairs() {
    let ws = program_files_and_adobe();
    let r = Resolver::new(&ws).expect("test step succeeds");
    let overlaps = r.overlaps();
    assert_eq!(overlaps.len(), 1);
    assert_eq!(overlaps[0].0.id, "inner");
    assert_eq!(overlaps[0].1.id, "outer");
}

#[test]
fn unrelated_watches_are_not_reported_as_overlapping() {
    let ws = vec![
        watch("a", r"C:\Games", Action::Block),
        watch("b", r"C:\Apps", Action::Allow),
    ];
    assert!(
        Resolver::new(&ws)
            .expect("test step succeeds")
            .overlaps()
            .is_empty()
    );
}

#[test]
fn an_invalid_exclude_pattern_is_rejected_with_the_watch_named() {
    let mut ws = vec![watch("w", r"C:\Games", Action::Block)];
    ws[0].label = Some("games".into());
    ws[0].exclude = vec!["[".to_string()];

    // `unwrap_err` would need Resolver: Debug, and there is no reason to derive
    // it on a type holding compiled globs just to satisfy a test.
    let Err(e) = Resolver::new(&ws) else {
        panic!("an invalid glob should not compile");
    };
    let err = e.to_string();
    assert!(err.contains("games"), "should name the watch: {err}");
    assert!(err.contains('['), "should quote the pattern: {err}");
}

#[test]
fn no_watches_means_nothing_is_owned() {
    assert!(owner_of(&[], r"C:\anything.exe").is_none());
}
